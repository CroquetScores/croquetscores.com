//! The games of each competition, and the players they are played by, kept as the competition's
//! events say, so that the pages ask nothing of the events.
//!
//! Written event by event from a competition's own stream, which says what its players and games
//! are and not which tournament it is in, so no stream has to come before another when the read
//! models are made again. Each event is written so that writing it twice leaves what writing it
//! once did. A block's and a Swiss's standings are worked out of them and kept besides
//! (`competition_standings.rs`), after the events of a competition that can change them.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::competition_games::{
    Carried, CompetitionGames as Asked, DrawKept, EntryKept, GameKept, GamesKept,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::{Event, Number};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::orders::ORDER_STEP;

use crate::competition_standings::{StandingsToMake, stand_competition};
use crate::unit_of_work::UnitOfWork;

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
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

// An order as the table keeps it: a whole number, which an event may write as 15000.0. A fraction is
// refused, as the table would refuse it, rather than cut to the order of another.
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
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub async fn clear(&self) -> Result<(), Failure> {
        StandingsToMake::forget(&self.unit_of_work).await?;
        sqlx::query(
            "truncate competition_entries, competition_byes, competition_games,
                      competition_standings, competition_standings_kept",
        )
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    /// Makes the standings every stream said were to be made, once they are all handed over
    /// (`StandingsToMake`).
    ///
    /// # Errors
    ///
    /// The database's own failure, or a competition that cannot be stood.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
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
    /// Never in practice: a request being served holds its transaction until it is over; an event
    /// is made of what JSON can say, as `Event::data` says; and the bye's id is an id, as
    /// `CompetitionPlayerId::bye` says.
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
        for (version, event) in (first_event..).zip(events) {
            self.write(stream, event, version).await?;
            if let Some(game) = game_of(event) {
                // Every event about a game, whatever it did, is the game's last change.
                sqlx::query(
                    "update competition_games
                        set changed_at = greatest(changed_at,
                                                  least(to_timestamp($2 / 1000.0), now()))
                      where game_id = $1",
                )
                .bind(game)
                .bind(millis_of(&occurred_at(event))?)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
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

    #[allow(clippy::too_many_lines)]
    async fn write(&self, stream: &str, event: &Event, version: u64) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let bye = CompetitionPlayerId::bye();
        match event {
            // Its players and byes ------------------------------------------------------------
            Event::CompetitionPlayerEntered(entered) if entered.player_id == bye.value() => {
                sqlx::query(BYE_KEPT)
                    .bind(stream)
                    .bind(position(&entered.order)?)
                    .bind(millis_of(&entered.occurred_at)?)
                    .execute(connection.get())
                    .await?;
            }
            Event::CompetitionPlayerEntered(entered) => {
                sqlx::query(
                    "insert into competition_entries
                       (entry_id, competition_id, tournament_player_id, position, changed_at)
                     values ($1, $2, $3, $4, least(to_timestamp($5 / 1000.0), now()))
                     on conflict (entry_id) do update
                       set tournament_player_id = excluded.tournament_player_id,
                           position = excluded.position,
                           changed_at = excluded.changed_at",
                )
                .bind(&entered.player_id)
                .bind(stream)
                .bind(&entered.tournament_player_id)
                .bind(position(&entered.order)?)
                .bind(millis_of(&entered.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            Event::CompetitionPlayerMoved(moved) => {
                sqlx::query(ENTRY_MOVED)
                    .bind(&moved.player_id)
                    .bind(position(&moved.order)?)
                    .bind(millis_of(&moved.occurred_at)?)
                    .execute(connection.get())
                    .await?;
            }
            Event::CompetitionByeMoved(moved) => {
                sqlx::query(
                    "update competition_byes
                        set position = $3, changed_at = least(to_timestamp($4 / 1000.0), now())
                      where competition_id = $1 and position = $2",
                )
                .bind(stream)
                .bind(position(&moved.from_order)?)
                .bind(position(&moved.order)?)
                .bind(millis_of(&moved.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            Event::CompetitionByeRemoved(removed) => {
                sqlx::query(
                    "delete from competition_byes where competition_id = $1 and position = $2",
                )
                .bind(stream)
                .bind(position(&removed.order)?)
                .execute(connection.get())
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
                        sqlx::query(ENTRY_MOVED)
                            .bind(id)
                            .bind(order)
                            .bind(at)
                            .execute(connection.get())
                            .await?;
                    }
                }
                sqlx::query("delete from competition_byes where competition_id = $1")
                    .bind(stream)
                    .execute(connection.get())
                    .await?;
                for order in byes {
                    sqlx::query(BYE_KEPT)
                        .bind(stream)
                        .bind(order)
                        .bind(at)
                        .execute(connection.get())
                        .await?;
                }
            }
            // The event's number in its stream, which puts the withdrawals in the order they were
            // made: a knockout's order does not, since a player who withdraws keeps their place.
            // Counting the withdrawals kept was tried, and projecting the stream again counted on
            // from where it had got to.
            Event::CompetitionPlayerWithdrawn(withdrawn) => {
                sqlx::query(
                    "update competition_entries
                        set withdrawn = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now()),
                            withdrawal = $4
                      where entry_id = $1",
                )
                .bind(&withdrawn.player_id)
                .bind(position(&withdrawn.order)?)
                .bind(millis_of(&withdrawn.occurred_at)?)
                .bind(i32::try_from(version)?)
                .execute(connection.get())
                .await?;
            }
            Event::CompetitionPlayerWithdrawalReversed(reversed) => {
                sqlx::query(
                    "update competition_entries
                        set withdrawn = false, withdrawal = null,
                            changed_at = least(to_timestamp($2 / 1000.0), now())
                      where entry_id = $1",
                )
                .bind(&reversed.player_id)
                .bind(millis_of(&reversed.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            // Every count the event says, and nothing where it says none, since it is what is
            // carried in place of whatever was.
            Event::CompetitionPlayerCarryForwardChanged(changed) => {
                let count = |number: Option<&Number>| number.map(position).transpose();
                sqlx::query(
                    "update competition_entries
                        set carry_match_wins = $2, carry_match_losses = $3,
                            carry_game_wins = $4, carry_game_losses = $5,
                            carry_hoops_for = $6, carry_hoops_against = $7,
                            changed_at = least(to_timestamp($8 / 1000.0), now())
                      where entry_id = $1",
                )
                .bind(&changed.player_id)
                .bind(count(changed.match_wins.as_ref())?)
                .bind(count(changed.match_losses.as_ref())?)
                .bind(count(changed.game_wins.as_ref())?)
                .bind(count(changed.game_losses.as_ref())?)
                .bind(count(changed.hoops_for.as_ref())?)
                .bind(count(changed.hoops_against.as_ref())?)
                .bind(millis_of(&changed.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            // Only archived games are left of a player who is removed, and they go with them.
            Event::CompetitionPlayerRemoved(removed) => {
                sqlx::query("delete from competition_entries where entry_id = $1")
                    .bind(&removed.player_id)
                    .execute(connection.get())
                    .await?;
                sqlx::query(
                    "delete from competition_games
                      where competition_id = $1 and (winner_id = $2 or loser_id = $2)",
                )
                .bind(stream)
                .bind(&removed.player_id)
                .execute(connection.get())
                .await?;
            }
            // Its games -----------------------------------------------------------------------
            Event::CompetitionGameAdded(added) => {
                let (winner, loser, drawn) =
                    scored(&added.winner_score, &added.loser_score, added.winner_marked)?;
                // Adding it again must not undo a correction made since.
                sqlx::query(
                    "insert into competition_games
                       (game_id, competition_id, position, winner_id, winner_score,
                        loser_id, loser_score, drawn, changed_at, added_at)
                     values ($1, $2,
                             (select coalesce(max(position), 0) + 1
                                from competition_games where competition_id = $2),
                             $3, $4, $5, $6, $7,
                             least(to_timestamp($8 / 1000.0), now()),
                             least(to_timestamp($8 / 1000.0), now()))
                     on conflict (game_id) do update
                       set changed_at = greatest(competition_games.changed_at,
                                                 excluded.changed_at),
                           added_at = excluded.added_at",
                )
                .bind(&added.game_id)
                .bind(stream)
                .bind(&added.winner_id)
                .bind(winner)
                .bind(&added.loser_id)
                .bind(loser)
                .bind(drawn)
                .bind(millis_of(&added.occurred_at)?)
                .execute(connection.get())
                .await?;
            }
            // One that says no players keeps its own.
            Event::CompetitionGameCorrected(corrected) => {
                let (winner, loser, drawn) = scored(
                    &corrected.winner_score,
                    &corrected.loser_score,
                    corrected.winner_marked,
                )?;
                sqlx::query(
                    "update competition_games
                        set winner_score = $2, loser_score = $3, drawn = $4,
                            winner_id = coalesce($5, winner_id),
                            loser_id = coalesce($6, loser_id)
                      where game_id = $1",
                )
                .bind(&corrected.game_id)
                .bind(winner)
                .bind(loser)
                .bind(drawn)
                .bind(&corrected.winner_id)
                .bind(&corrected.loser_id)
                .execute(connection.get())
                .await?;
            }
            Event::CompetitionGameArchived(archived) => {
                sqlx::query(GAME_ARCHIVED)
                    .bind(&archived.game_id)
                    .bind(true)
                    .execute(connection.get())
                    .await?;
            }
            Event::CompetitionGameRestored(restored) => {
                sqlx::query(GAME_ARCHIVED)
                    .bind(&restored.game_id)
                    .bind(false)
                    .execute(connection.get())
                    .await?;
            }
            Event::CompetitionGameWithdrawn(withdrawn) => {
                sqlx::query(GAME_WITHDRAWN)
                    .bind(&withdrawn.game_id)
                    .bind(true)
                    .execute(connection.get())
                    .await?;
            }
            Event::CompetitionGameWithdrawalReversed(reversed) => {
                sqlx::query(GAME_WITHDRAWN)
                    .bind(&reversed.game_id)
                    .bind(false)
                    .execute(connection.get())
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
                .fetch_all(connection.get())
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
                sqlx::query(
                    "update competition_games
                        set position = case game_id when $1 then $4 else $3 end
                      where game_id in ($1, $2)",
                )
                .bind(&moved.game_id)
                .bind(other)
                .bind(counting[at].1)
                .bind(other_position)
                .execute(connection.get())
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
    /// Never in practice: a request being served holds its transaction until it is over; an event
    /// is made of what JSON can say, as `Event::data` says; and the bye's id is an id, as
    /// `CompetitionPlayerId::bye` says.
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

// An entry, then what it carries forward: match wins and losses, game wins and losses, and hoops
// for and against.
type EntryRow = (String, String, i32, bool, i32, i32, i32, i32, i32, i32);

type GameRow = (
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

#[async_trait]
impl Asked for CompetitionGames {
    /// What is kept of the games of the competition `competition`, as its id is written.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn games_kept(&self, competition: &str) -> Result<GamesKept, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let games: Vec<GameRow> = sqlx::query_as(
            "select game_id, winner_id, winner_score, loser_id, loser_score, drawn, archived,
                    withdrawn, round(extract(epoch from changed_at) * 1000)::bigint,
                    round(extract(epoch from added_at) * 1000)::bigint
               from competition_games
              where competition_id = $1
              order by position",
        )
        .bind(competition)
        .fetch_all(connection.get())
        .await?;
        let entries: Vec<EntryRow> = sqlx::query_as(
            "select entry_id, tournament_player_id, position, withdrawn,
                    coalesce(carry_match_wins, 0), coalesce(carry_match_losses, 0),
                    coalesce(carry_game_wins, 0), coalesce(carry_game_losses, 0),
                    coalesce(carry_hoops_for, 0), coalesce(carry_hoops_against, 0)
               from competition_entries where competition_id = $1
              order by position",
        )
        .bind(competition)
        .fetch_all(connection.get())
        .await?;
        let withdrawals: Vec<(String,)> = sqlx::query_as(
            "select entry_id from competition_entries
              where competition_id = $1 and withdrawn
              order by withdrawal",
        )
        .bind(competition)
        .fetch_all(connection.get())
        .await?;
        let byes: Vec<(i32,)> = sqlx::query_as(
            "select position from competition_byes where competition_id = $1 order by position",
        )
        .bind(competition)
        .fetch_all(connection.get())
        .await?;
        let shape: Option<(Option<i32>, Option<Vec<i32>>, Option<bool>)> = sqlx::query_as(
            "select draw_places, draw_rounds, placed_by_order
               from competitions where competition_id = $1",
        )
        .bind(competition)
        .fetch_optional(connection.get())
        .await?;
        // A count kept is a whole number no smaller than nothing, which the draw is made of.
        let whole =
            |count: i32| u32::try_from(count).map_err(|failure| -> Failure { failure.into() });
        let draw = match shape {
            Some((Some(places), Some(rounds), placed_by_order)) => Some(DrawKept {
                places: whole(places)?,
                rounds: rounds.into_iter().map(whole).collect::<Result<_, _>>()?,
                placed_by_order: placed_by_order == Some(true),
            }),
            _ => None,
        };
        let moment = |millis: i64| -> Result<ReadOnlyDate, Failure> {
            Ok(ReadOnlyDate::from_millis(millis).map_err(as_refusal)?)
        };
        Ok(GamesKept {
            games: games
                .into_iter()
                .map(
                    |(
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
                    )| {
                        Ok(GameKept {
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
                        })
                    },
                )
                .collect::<Result<_, Failure>>()?,
            entries: entries
                .into_iter()
                .map(
                    |(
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
                    )| EntryKept {
                        id,
                        tournament_player_id,
                        order: i64::from(order),
                        withdrawn,
                        carried: Carried {
                            match_wins: i64::from(match_wins),
                            match_losses: i64::from(match_losses),
                            game_wins: i64::from(game_wins),
                            game_losses: i64::from(game_losses),
                            hoops_for: i64::from(hoops_for),
                            hoops_against: i64::from(hoops_against),
                        },
                    },
                )
                .collect(),
            withdrawals: withdrawals.into_iter().map(|(id,)| id).collect(),
            byes: byes.into_iter().map(|(order,)| i64::from(order)).collect(),
            draw,
        })
    }
}
