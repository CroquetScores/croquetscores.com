//! The games of each competition, and the players they are played by, kept as the competition's
//! events say, so that the pages ask nothing of the events.
//!
//! Written event by event from a competition's own stream, which says what its players and games
//! are and not which tournament it is in, so no stream has to come before another when the read
//! models are made again. Each event is written so that writing it twice leaves what writing it
//! once did. A block's and a Swiss's standings are worked out of them and kept besides
//! (`competition_standings.rs`), after the events of a competition that can change them; and when
//! the competition's tournament was last played is held with the tournament (`tournaments.rs`).
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::operations::tournaments::its_competitions::competition_games::{
    Carried, CompetitionGames as Asked, DrawKept, EntryKept, GameKept, GamesKept,
};
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::{Event, Number};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::orders::ORDER_STEP;

use crate::database::unit_of_work::UnitOfWork;
use crate::read_models::competition_standings::{StandingsToMake, stand_competition};
use crate::read_models::tournaments::last_played_worked_out_for_competition;

/// The read model.
pub struct CompetitionGames {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for CompetitionGames {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionGames")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_str(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

// An order as the table keeps it: a whole number, which an event may write as 15000.0. A fraction is
// refused, as the table would refuse it, rather than cut to the order of another.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the order is whole, checked first; one past what the table holds stops at its end"
)]
fn position(order: &Number) -> Result<i64, Failure> {
    order
        .as_i64()
        .or_else(|| {
            order
                .as_f64()
                .filter(|order| order.fract() == 0.0)
                .map(|order| order as i64)
        })
        .ok_or_else(|| format!("{order} is not a whole order.").into())
}

// The two scores as the domain keeps them, and whether nobody won: the winner is not ahead and was
// not marked as the winner.
fn scored(winner: &str, loser: &str, marked: bool) -> Result<(String, String, bool), Failure> {
    let winner = Score::kept(winner, marked).map_err(as_refusal)?;
    let loser = Score::kept(loser, false).map_err(as_refusal)?;
    let drawn = !winner.is_more_than(&loser) && !winner.marked();
    Ok((winner.to_string(), loser.to_string(), drawn))
}

// Every statement below is given the moment of the event as milliseconds, and keeps it no later
// than now, as a read model's moments never are, since an event can say anything.
const ENTRY_MOVED: &str = "update competition_entries
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where entry_id = $1";
const BYE_KEPT: &str = "insert into competition_byes (competition_id, position, changed_at)
  values ($1, $2, least(to_timestamp($3 / 1000.0), now())) on conflict do nothing";
const GAME_ARCHIVED: &str = "update competition_games set archived = $2 where game_id = $1";
const GAME_WITHDRAWN: &str = "update competition_games set withdrawn = $2 where game_id = $1";

impl CompetitionGames {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its tables, the standings worked out of them among them, so that every stream can be
    /// handed to it again.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        StandingsToMake::forget(&self.unit_of_work).await?;
        self.unit_of_work
            .write(
                "truncate competition_entries, competition_byes, competition_games,
                      competition_standings, competition_standings_kept",
                &[],
            )
            .await?;
        Ok(())
    }

    /// Makes the standings every stream said were to be made, once they are all handed over
    /// (`StandingsToMake`).
    ///
    /// # Errors
    ///
    /// The database's own failure, or a competition that cannot be stood.
    pub async fn finish_rebuild(&self) -> Result<(), Failure> {
        StandingsToMake::make_all(&self.unit_of_work).await
    }

    /// Writes what the events of `stream` say, where it is a competition's, as a rebuild hands
    /// them over: a whole stream at a time, in any order. Its standings are noted, to be made by
    /// `finish_rebuild`.
    ///
    /// # Errors
    ///
    /// The database's own failure, or an event that cannot be kept, and where it was not emptied
    /// first in this transaction.
    ///
    /// # Panics
    ///
    /// Never in practice: an event is made of what JSON can say, as `Event::data` says; and the
    /// bye's id is an id, as `CompetitionPlayerId::bye` says.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        // A rebuild hands over every event of a stream, from its first.
        self.project_events(stream, 1, events, true).await
    }

    // What the events of a competition say, and then its standings, once for all of them rather
    // than after each, since working them out reads every game and every player. Left alone where
    // none of the events can change them.
    async fn project_events(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
        rebuilding: bool,
    ) -> Result<(), Failure> {
        if !stream.starts_with("competition/") {
            return Ok(());
        }
        let later = later_moments(events);
        let mut added = HashSet::new();
        for ((version, event), later) in (first_event..).zip(events).zip(later) {
            self.write(stream, event, version, later).await?;
            let Some(game) = game_of(event) else {
                continue;
            };
            // Every event about a game, whatever it did, is the game's last change. One added
            // among these events was added with the latest moment of them about it, so nothing
            // is left to write of it: a game added and then moved for each event wrote
            // its row again for each, and every write in a rebuild's one transaction leaves a
            // row behind. The moment is read all the same, so that one that is no moment fails as
            // it did.
            let at = millis_of(&occurred_at(event))?;
            if matches!(event, Event::CompetitionGameAdded(_)) {
                added.insert(game);
            } else if !added.contains(game) {
                self.unit_of_work
                    .write(
                        "update competition_games
                        set changed_at = greatest(changed_at,
                                                  least(to_timestamp($2 / 1000.0), now()))
                      where game_id = $1",
                        &[game.into(), at.into()],
                    )
                    .await?;
            }
        }
        // Once for all of them, since it reads every game of the tournament.
        if events.iter().any(|event| game_of(event).is_some()) {
            last_played_worked_out_for_competition(&self.unit_of_work, stream).await?;
        }
        let Some(last) = events.iter().rfind(|event| changes_standings(event)) else {
            return Ok(());
        };
        let at = millis_of(&occurred_at(last))?;
        if rebuilding {
            StandingsToMake::note(&self.unit_of_work, stream, at).await
        } else {
            stand_competition(&self.unit_of_work, stream, at).await
        }
    }

    // A game added is given `later`, the latest moment of the events after it about it, where
    // there are any, so that it is written once with the moment it ends up with rather than
    // written again for each of them.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn write(
        &self,
        stream: &str,
        event: &Event,
        version: u64,
        later: Option<i64>,
    ) -> Result<(), Failure> {
        let bye = CompetitionPlayerId::bye();
        match event {
            // Its players and byes ------------------------------------------------------------
            Event::CompetitionPlayerEntered(entered) if entered.player_id == bye.value() => {
                self.unit_of_work
                    .write(
                        BYE_KEPT,
                        &[
                            stream.into(),
                            position(&entered.order)?.into(),
                            millis_of(&entered.occurred_at)?.into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionPlayerEntered(entered) => {
                self.unit_of_work
                    .write(
                        "insert into competition_entries
                       (entry_id, competition_id, tournament_player_id, position, changed_at)
                     values ($1, $2, $3, $4, least(to_timestamp($5 / 1000.0), now()))
                     on conflict (entry_id) do update
                       set tournament_player_id = excluded.tournament_player_id,
                           position = excluded.position,
                           changed_at = excluded.changed_at",
                        &[
                            (&entered.player_id).into(),
                            stream.into(),
                            (&entered.tournament_player_id).into(),
                            position(&entered.order)?.into(),
                            millis_of(&entered.occurred_at)?.into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionPlayerMoved(moved) => {
                self.unit_of_work
                    .write(
                        ENTRY_MOVED,
                        &[
                            (&moved.player_id).into(),
                            position(&moved.order)?.into(),
                            millis_of(&moved.occurred_at)?.into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionByeMoved(moved) => {
                self.unit_of_work
                    .write(
                        "update competition_byes
                        set position = $3, changed_at = least(to_timestamp($4 / 1000.0), now())
                      where competition_id = $1 and position = $2",
                        &[
                            stream.into(),
                            position(&moved.from_order)?.into(),
                            position(&moved.order)?.into(),
                            millis_of(&moved.occurred_at)?.into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionByeRemoved(removed) => {
                self.unit_of_work
                    .write(
                        "delete from competition_byes where competition_id = $1 and position = $2",
                        &[stream.into(), position(&removed.order)?.into()],
                    )
                    .await?;
            }
            // By place rather than by id, since every bye has the same id: the players are said
            // in the order they are in, byes among them.
            Event::CompetitionPlayersSpacedOut(spaced) => {
                let at = millis_of(&spaced.occurred_at)?;
                let mut byes = Vec::new();
                for (place, id) in (1..).zip(&spaced.player_ids) {
                    let order = place * ORDER_STEP;
                    if *id == bye.value() {
                        byes.push(order);
                    } else {
                        self.unit_of_work
                            .write(ENTRY_MOVED, &[id.into(), order.into(), at.into()])
                            .await?;
                    }
                }
                self.unit_of_work
                    .write(
                        "delete from competition_byes where competition_id = $1",
                        &[stream.into()],
                    )
                    .await?;
                for order in byes {
                    self.unit_of_work
                        .write(BYE_KEPT, &[stream.into(), order.into(), at.into()])
                        .await?;
                }
            }
            // The event's number in its stream, which puts the withdrawals in the order they were
            // made: a knockout's order does not, since a player who withdraws keeps their place.
            // Counting the withdrawals kept was tried, and projecting the stream again counted on
            // from where it had got to.
            Event::CompetitionPlayerWithdrawn(withdrawn) => {
                self.unit_of_work
                    .write(
                        "update competition_entries
                        set withdrawn = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now()),
                            withdrawal = $4
                      where entry_id = $1",
                        &[
                            (&withdrawn.player_id).into(),
                            position(&withdrawn.order)?.into(),
                            millis_of(&withdrawn.occurred_at)?.into(),
                            i32::try_from(version)?.into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionPlayerWithdrawalReversed(reversed) => {
                self.unit_of_work
                    .write(
                        "update competition_entries
                        set withdrawn = false, withdrawal = null,
                            changed_at = least(to_timestamp($2 / 1000.0), now())
                      where entry_id = $1",
                        &[
                            (&reversed.player_id).into(),
                            millis_of(&reversed.occurred_at)?.into(),
                        ],
                    )
                    .await?;
            }
            // Every count the event says, and nothing where it says none, since it is what is
            // carried in place of whatever was.
            Event::CompetitionPlayerCarryForwardChanged(changed) => {
                let count = |number: Option<&Number>| number.map(position).transpose();
                self.unit_of_work
                    .write(
                        "update competition_entries
                        set carry_match_wins = $2, carry_match_losses = $3,
                            carry_game_wins = $4, carry_game_losses = $5,
                            carry_hoops_for = $6, carry_hoops_against = $7, carry_net_sf = $9,
                            changed_at = least(to_timestamp($8 / 1000.0), now())
                      where entry_id = $1",
                        &[
                            (&changed.player_id).into(),
                            count(changed.match_wins.as_ref())?.into(),
                            count(changed.match_losses.as_ref())?.into(),
                            count(changed.game_wins.as_ref())?.into(),
                            count(changed.game_losses.as_ref())?.into(),
                            count(changed.hoops_for.as_ref())?.into(),
                            count(changed.hoops_against.as_ref())?.into(),
                            millis_of(&changed.occurred_at)?.into(),
                            count(changed.net_sf.as_ref())?.into(),
                        ],
                    )
                    .await?;
            }
            // Only archived games are left of a player who is removed, and they go with them.
            Event::CompetitionPlayerRemoved(removed) => {
                self.unit_of_work
                    .write(
                        "delete from competition_entries where entry_id = $1",
                        &[(&removed.player_id).into()],
                    )
                    .await?;
                self.unit_of_work
                    .write(
                        "delete from competition_games
                      where competition_id = $1 and (winner_id = $2 or loser_id = $2)",
                        &[stream.into(), (&removed.player_id).into()],
                    )
                    .await?;
            }
            // Its games -----------------------------------------------------------------------
            Event::CompetitionGameAdded(added) => {
                let (winner, loser, drawn) =
                    scored(&added.winner_score, &added.loser_score, added.winner_marked)?;
                let at = millis_of(&added.occurred_at)?;
                // Adding it again must not undo a correction made since.
                self.unit_of_work
                    .write(
                        "insert into competition_games
                       (game_id, competition_id, position, winner_id, winner_score,
                        loser_id, loser_score, drawn, changed_at, added_at)
                     values ($1, $2,
                             (select coalesce(max(position), 0) + 1
                                from competition_games where competition_id = $2),
                             $3, $4, $5, $6, $7,
                             least(to_timestamp($9 / 1000.0), now()),
                             least(to_timestamp($8 / 1000.0), now()))
                     on conflict (game_id) do update
                       set changed_at = greatest(competition_games.changed_at,
                                                 excluded.changed_at),
                           added_at = excluded.added_at",
                        &[
                            (&added.game_id).into(),
                            stream.into(),
                            (&added.winner_id).into(),
                            winner.into(),
                            (&added.loser_id).into(),
                            loser.into(),
                            drawn.into(),
                            at.into(),
                            later.map_or(at, |later| later.max(at)).into(),
                        ],
                    )
                    .await?;
            }
            // One that says no players keeps its own.
            Event::CompetitionGameCorrected(corrected) => {
                let (winner, loser, drawn) = scored(
                    &corrected.winner_score,
                    &corrected.loser_score,
                    corrected.winner_marked,
                )?;
                self.unit_of_work
                    .write(
                        "update competition_games
                        set winner_score = $2, loser_score = $3, drawn = $4,
                            winner_id = coalesce($5, winner_id),
                            loser_id = coalesce($6, loser_id)
                      where game_id = $1",
                        &[
                            (&corrected.game_id).into(),
                            winner.into(),
                            loser.into(),
                            drawn.into(),
                            (&corrected.winner_id).into(),
                            (&corrected.loser_id).into(),
                        ],
                    )
                    .await?;
            }
            Event::CompetitionGameArchived(archived) => {
                self.unit_of_work
                    .write(GAME_ARCHIVED, &[(&archived.game_id).into(), true.into()])
                    .await?;
            }
            Event::CompetitionGameRestored(restored) => {
                self.unit_of_work
                    .write(GAME_ARCHIVED, &[(&restored.game_id).into(), false.into()])
                    .await?;
            }
            Event::CompetitionGameWithdrawn(withdrawn) => {
                self.unit_of_work
                    .write(GAME_WITHDRAWN, &[(&withdrawn.game_id).into(), true.into()])
                    .await?;
            }
            Event::CompetitionGameWithdrawalReversed(reversed) => {
                self.unit_of_work
                    .write(GAME_WITHDRAWN, &[(&reversed.game_id).into(), false.into()])
                    .await?;
            }
            // A game moved is put in the place of the one beside it among those that count, which
            // is the one it is swapped with; none at the end of the list.
            Event::CompetitionGameMoved(moved) => {
                let counting: Vec<(String, i32)> = sqlx::query_as(
                    "select game_id, position from competition_games
                      where competition_id = $1 and not archived and not withdrawn
                      order by position",
                )
                .bind(stream)
                .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
                .await?;
                let Some(at) = counting.iter().position(|(id, _)| *id == moved.game_id) else {
                    return Ok(());
                };
                let other = if moved.direction == "up" {
                    at.checked_sub(1)
                } else {
                    Some(at + 1)
                };
                let Some((other, other_position)) = other.and_then(|other| counting.get(other))
                else {
                    return Ok(());
                };
                // Each place said as a whole number, since a value takes the type its place asks
                // for, and the places of a case ask for none, which would make them text.
                self.unit_of_work
                    .write(
                        "update competition_games
                        set position = case game_id when $1 then $4::integer else $3::integer end
                      where game_id in ($1, $2)",
                        &[
                            (&moved.game_id).into(),
                            other.into(),
                            (counting[at].1).into(),
                            (*other_position).into(),
                        ],
                    )
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }
}

// The game an event is about, where it is about one.
fn game_of(event: &Event) -> Option<&str> {
    match event {
        Event::CompetitionGameAdded(game) => Some(&game.game_id),
        Event::CompetitionGameArchived(game) => Some(&game.game_id),
        Event::CompetitionGameCorrected(game) => Some(&game.game_id),
        Event::CompetitionGameMoved(game) => Some(&game.game_id),
        Event::CompetitionGameRestored(game) => Some(&game.game_id),
        Event::CompetitionGameWithdrawalReversed(game) => Some(&game.game_id),
        Event::CompetitionGameWithdrawn(game) => Some(&game.game_id),
        _ => None,
    }
}

// For each of `events`, the latest moment of those after it about the game it adds, where it adds
// one; nothing for every other. A moment that is no moment is left out, and is refused where its
// own event is written.
fn later_moments(events: &[Event]) -> Vec<Option<i64>> {
    let mut latest: HashMap<&str, i64> = HashMap::new();
    let mut later = vec![None; events.len()];
    for (index, event) in events.iter().enumerate().rev() {
        let Some(game) = game_of(event) else {
            continue;
        };
        if matches!(event, Event::CompetitionGameAdded(_)) {
            later[index] = latest.get(game).copied();
        }
        if let Ok(at) = millis_of(&occurred_at(event)) {
            let kept = latest.entry(game).or_insert(at);
            *kept = (*kept).max(at);
        }
    }
    later
}

// Whether an event of a competition can change its standings: a bye is not a player and has no
// games, so entering, moving and removing one cannot.
fn changes_standings(event: &Event) -> bool {
    match event {
        Event::CompetitionByeMoved(_) | Event::CompetitionByeRemoved(_) => false,
        Event::CompetitionPlayerEntered(entered) => {
            entered.player_id != CompetitionPlayerId::bye().value()
        }
        _ => true,
    }
}

// When an event happened, which every event says.
fn occurred_at(event: &Event) -> String {
    event
        .data()
        .get("occurredAt")
        .and_then(|moment| moment.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[async_trait]
impl Projection<Event> for CompetitionGames {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: an event is made of what JSON can say, as `Event::data` says; and the
    /// bye's id is an id, as `CompetitionPlayerId::bye` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, first_event, events, false)
            .await
    }
}

// The competition it is in, an entry, then what it carries forward: match wins and losses, game wins
// and losses, hoops for and against, and net SF%, each null where it was never carried.
type EntryRow = (
    String,
    String,
    String,
    i32,
    bool,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<i32>,
    Option<i32>,
);

// The competition it is in, then the game.
type GameRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    bool,
    bool,
    i64,
    Option<i64>,
);

// A knockout, its places, what each round is the best of, and whether it is placed by order.
type DrawRow = (String, i32, Vec<i32>, Option<bool>);

// A moment kept in milliseconds that is no moment fails the reading, rather than being told as
// another.
fn game_kept(
    (
        competition,
        id,
        winner,
        winner_score,
        loser,
        loser_score,
        drawn,
        archived,
        withdrawn,
        changed_at,
        added_at,
    ): GameRow,
) -> Result<(String, GameKept), Failure> {
    let moment = |millis: i64| -> Result<ReadOnlyDate, Failure> {
        Ok(ReadOnlyDate::from_millis(millis).map_err(as_refusal)?)
    };
    let game = GameKept {
        id,
        winner,
        winner_score,
        loser,
        loser_score,
        drawn,
        archived,
        withdrawn,
        changed_at: moment(changed_at)?,
        added_at: added_at.map(moment).transpose()?,
    };
    Ok((competition, game))
}

// The counts carried forward are kept as small numbers and told as the domain counts them, a
// count never carried as nothing rather than 0, which the domain keeps apart.
fn entry_kept(
    (
        competition,
        id,
        tournament_player_id,
        order,
        withdrawn,
        match_wins,
        match_losses,
        game_wins,
        game_losses,
        hoops_for,
        hoops_against,
        net_sf,
    ): EntryRow,
) -> (String, EntryKept) {
    let entry = EntryKept {
        id,
        tournament_player_id,
        order: i64::from(order),
        withdrawn,
        carried: Carried {
            match_wins: match_wins.map(i64::from),
            match_losses: match_losses.map(i64::from),
            game_wins: game_wins.map(i64::from),
            game_losses: game_losses.map(i64::from),
            hoops_for: hoops_for.map(i64::from),
            hoops_against: hoops_against.map(i64::from),
            net_sf: net_sf.map(i64::from),
        },
    };
    (competition, entry)
}

#[async_trait]
impl Asked for CompetitionGames {
    // Each question is asked once of all the competitions, and what it answers is given to the
    // competition each row is of, which keeps the order the rows came in.
    /// What is kept of the games of each of `competitions`, by its id as it is written.
    async fn games_kept_of_each(
        &self,
        competitions: &[&str],
    ) -> Result<HashMap<String, GamesKept>, Failure> {
        let mut kept: HashMap<String, GamesKept> = competitions
            .iter()
            .map(|id| ((*id).to_owned(), GamesKept::default()))
            .collect();
        if kept.is_empty() {
            return Ok(kept);
        }
        let mut connection = self.unit_of_work.connection()?;
        let games: Vec<GameRow> = sqlx::query_as(
            "select competition_id, game_id, winner_id, winner_score, loser_id, loser_score, drawn,
                    archived, withdrawn, round(extract(epoch from changed_at) * 1000)::bigint,
                    round(extract(epoch from added_at) * 1000)::bigint
               from competition_games
              where competition_id = any($1)
              order by competition_id, position",
        )
        .bind(competitions)
        .fetch_all(connection.get())
        .await?;
        for row in games {
            let (competition, game) = game_kept(row)?;
            kept.entry(competition).or_default().games.push(game);
        }
        let entries: Vec<EntryRow> = sqlx::query_as(
            "select competition_id, entry_id, tournament_player_id, position, withdrawn,
                    carry_match_wins, carry_match_losses, carry_game_wins, carry_game_losses,
                    carry_hoops_for, carry_hoops_against, carry_net_sf
               from competition_entries where competition_id = any($1)
              order by competition_id, position",
        )
        .bind(competitions)
        .fetch_all(connection.get())
        .await?;
        for row in entries {
            let (competition, entry) = entry_kept(row);
            kept.entry(competition).or_default().entries.push(entry);
        }
        let withdrawals: Vec<(String, String)> = sqlx::query_as(
            "select competition_id, entry_id from competition_entries
              where competition_id = any($1) and withdrawn
              order by competition_id, withdrawal",
        )
        .bind(competitions)
        .fetch_all(connection.get())
        .await?;
        for (competition, id) in withdrawals {
            kept.entry(competition).or_default().withdrawals.push(id);
        }
        let byes: Vec<(String, i32)> = sqlx::query_as(
            "select competition_id, position from competition_byes
              where competition_id = any($1)
              order by competition_id, position",
        )
        .bind(competitions)
        .fetch_all(connection.get())
        .await?;
        for (competition, order) in byes {
            let of = kept.entry(competition).or_default();
            of.byes.push(i64::from(order));
        }
        let draws: Vec<DrawRow> = sqlx::query_as(
            "select competition_id, draw_places, draw_rounds, placed_by_order
               from competitions
              where competition_id = any($1)
                and draw_places is not null and draw_rounds is not null",
        )
        .bind(competitions)
        .fetch_all(connection.get())
        .await?;
        // A count kept is a whole number no smaller than nothing, which the draw is made of.
        let whole =
            |count: i32| u32::try_from(count).map_err(|failure| -> Failure { failure.into() });
        for (competition, places, rounds, placed_by_order) in draws {
            kept.entry(competition).or_default().draw = Some(DrawKept {
                places: whole(places)?,
                rounds: rounds.into_iter().map(whole).collect::<Result<_, _>>()?,
                placed_by_order: placed_by_order == Some(true),
            });
        }
        Ok(kept)
    }
}
