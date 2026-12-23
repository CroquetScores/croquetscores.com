//! Each tournament once, with what is true of it whoever asks (`tournaments.feature`): the read
//! model every list of tournaments is joined to, so that a tournament changed is one row changed
//! rather than one in each list.
//!
//! Each competition is held beside them, once, with the tournament it is in, whether it counts
//! towards the world rankings and whether it is archived: what is in it is held by
//! `TournamentContents`, which writes to the row this makes.
//!
//! What a tournament and its competitions are is written from the tournament's own stream, since a
//! competition's events do not say which tournament it is in and its tournament's do. A
//! competition's own events say only when it last changed. They may be projected before its
//! tournament's, which makes its row with no tournament until the tournament's events say which it
//! is in, and the tournament takes the competition's moment then. So no stream has to come before
//! another in a rebuild, but a competition can be in no tournament until its tournament's stream
//! has been handed over.
//!
//! When a tournament was last played is held here too, worked out of the games `CompetitionGames`
//! keeps, by whichever of the two projections heard of something that can change it.
//!
//! The version each tournament's stream and each competition's is at is held as well, which is how
//! many events each has kept, so that the fingerprints the export compares are read from here and
//! not from the events (`TournamentsByWebsite::fingerprints_of`).

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::countries::Countries;

use crate::database::unit_of_work::UnitOfWork;

/// A tournament as the morning email of those added tells of it (`cli/tournaments_added.feature`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentAdded {
    /// The host of the website it was created on.
    pub website: String,
    /// What it is called.
    pub name: String,
    /// Where it is found on its website, such as `2026/ac/spring-open`.
    pub address: String,
    /// The sport's code.
    pub sport: String,
    /// The country's code.
    pub country: String,
    /// The day it starts, written `2026-12-20`.
    pub starts: String,
    /// The day it finishes, written as `starts` is.
    pub finishes: String,
    /// Whether it is national.
    pub national: bool,
    /// Whether it is international.
    pub international: bool,
    /// Whether it is archived now.
    pub archived: bool,
    /// When it was created, in milliseconds.
    pub created_at: i64,
}

type AddedRow = (
    String,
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
);

/// The read model.
pub struct Tournaments {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for Tournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tournaments")
            .finish_non_exhaustive()
    }
}

impl Tournaments {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its tables, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        self.unit_of_work
            .write("truncate tournaments, competitions", &[])
            .await?;
        Ok(())
    }

    /// Every tournament of every website created at or after `since` and before `until`, both in
    /// milliseconds, the first created first, and those created at the same moment in the order of
    /// their names, so that the order is the same however often it is asked.
    ///
    /// # Errors
    ///
    /// Where there is no transaction to read in, or the database's own failure.
    pub async fn added_between(
        &self,
        since: i64,
        until: i64,
    ) -> Result<Vec<TournamentAdded>, Failure> {
        let rows: Vec<AddedRow> = sqlx::query_as(
            "select website, name, address, sport, country,
                    to_char(starts, 'YYYY-MM-DD'), to_char(finishes, 'YYYY-MM-DD'),
                    national, international, archived,
                    round(extract(epoch from created_at) * 1000)::bigint
               from tournaments
              where created_at >= to_timestamp($1 / 1000.0)
                and created_at < to_timestamp($2 / 1000.0)
              order by created_at, name, tournament_id",
        )
        .bind(since)
        .bind(until)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    website,
                    name,
                    address,
                    sport,
                    country,
                    starts,
                    finishes,
                    national,
                    international,
                    archived,
                    created_at,
                )| TournamentAdded {
                    website,
                    name,
                    address,
                    sport,
                    country,
                    starts,
                    finishes,
                    national,
                    international,
                    archived,
                    created_at,
                },
            )
            .collect())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept, as
    /// projecting them does, in whatever order the streams are handed over.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    ///
    /// # Panics
    ///
    /// Never in practice: an event is made of what JSON can say, as `Event::data` says.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        // A rebuild hands over every event of a stream, from its first.
        self.project_events(stream, 1, events).await
    }

    // Kept as it is first projected, since a competition is added once and its rules are changed
    // by the events that update it. A competition archived before this is projected again stays
    // archived for the same reason. Its own events may have been projected first, which made its
    // row with no tournament: this is what says which it is in.
    async fn competition_added(
        &self,
        tournament: &str,
        competition: &str,
        world_rankings: bool,
        at: i64,
    ) -> Result<(), Failure> {
        self.unit_of_work.write(
"insert into competitions (competition_id, tournament_id, world_rankings, changed_at)
             values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
             on conflict (competition_id) do update
               set tournament_id = excluded.tournament_id,
                   world_rankings = excluded.world_rankings,
                   changed_at = greatest(competitions.changed_at, excluded.changed_at)
             where competitions.tournament_id is null",
&[competition.into(), tournament.into(), world_rankings.into(), at.into()],
).await?;
        Ok(())
    }

    // `sql` written to the competition, with `value` as its second value.
    async fn competition_set(
        &self,
        sql: &'static str,
        competition: &str,
        value: bool,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(sql, &[competition.into(), value.into()])
            .await?;
        Ok(())
    }

    // What projecting and rebuilding both do, since a rebuild hands over the events a projection
    // was handed, and each is written so that writing it twice leaves what writing it once did.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn project_events(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        // The version of the last of them, which is how many events the stream has kept: a stream's
        // versions are counted from one with none left out.
        let version = u64::try_from(events.len())
            .ok()
            .and_then(|count| (first_event + count).checked_sub(1))
            .and_then(|last| i64::try_from(last).ok())
            .ok_or("A stream has kept more events than can be counted.")?;
        // A competition's own events say only when it last changed, since they do not say which
        // tournament it is in, and the latest of them written once leaves what each of them
        // written in turn would. No other stream is held here.
        if stream.starts_with("competition/") {
            let mut latest = None;
            for event in events {
                latest = latest.max(Some(occurred_at(event)?));
            }
            if let Some(at) = latest {
                self.competition_changed(stream, at, version).await?;
            }
            return Ok(());
        }
        if !stream.starts_with("tournament/") {
            return Ok(());
        }
        let mut changed = Changed::default();
        for event in events {
            let at = occurred_at(event)?;
            // A competition added may be one of the tournament's from now on, and what was told of
            // every one of them before it was is not its to hear of.
            if is_added(event) {
                self.every_competition_changed(stream, &mut changed).await?;
            }
            match event {
                // The website and the moment it was created are written only here, since a
                // tournament keeps both however it is updated afterwards. Written so that writing
                // it twice leaves what writing it once did, which is what makes projecting the
                // same events again change nothing.
                Event::TournamentCreated(created) => {
                    self.unit_of_work
                        .write(
                            "insert into tournaments
                           (tournament_id, website, name, starts, finishes, address, country,
                            region, sport, national, international, changed_at, created_at)
                         values ($1, $3, $4, $5::date, $6::date, $7, $8, $9, $10, $11, $12,
                                 least(to_timestamp($2 / 1000.0), now()),
                                 least(to_timestamp($2 / 1000.0), now()))
                         on conflict (tournament_id) do update
                           set name = excluded.name, starts = excluded.starts,
                               finishes = excluded.finishes, address = excluded.address,
                               country = excluded.country, region = excluded.region,
                               sport = excluded.sport, national = excluded.national,
                               international = excluded.international",
                            &[
                                stream.into(),
                                at.into(),
                                (&created.website).into(),
                                (&created.name).into(),
                                (&created.starts).into(),
                                (&created.finishes).into(),
                                (&created.address).into(),
                                (&created.country).into(),
                                (region_now(&created.country, created.region.as_deref())).into(),
                                (&created.sport).into(),
                                created.national.into(),
                                created.international.into(),
                            ],
                        )
                        .await?;
                }
                Event::TournamentUpdated(updated) => {
                    self.unit_of_work
                        .write(
                            "update tournaments
                            set name = $2, starts = $3::date, finishes = $4::date, address = $5,
                                country = $6, region = $7, sport = $8, national = $9,
                                international = $10
                          where tournament_id = $1",
                            &[
                                stream.into(),
                                (&updated.name).into(),
                                (&updated.starts).into(),
                                (&updated.finishes).into(),
                                (&updated.address).into(),
                                (&updated.country).into(),
                                (region_now(&updated.country, updated.region.as_deref())).into(),
                                (&updated.sport).into(),
                                updated.national.into(),
                                updated.international.into(),
                            ],
                        )
                        .await?;
                }
                Event::TournamentArchived(_) | Event::TournamentRestored(_) => {
                    // Archived at the moment of the archiving, which is what the API says of an
                    // archived tournament. Restored, it has none, so that one archived again says
                    // when it was archived last.
                    self.unit_of_work.write(
"update tournaments
                            set archived = $3,
                                archived_at = case when $3 then least(to_timestamp($2 / 1000.0), now()) end
                          where tournament_id = $1",
&[stream.into(), at.into(), (matches!(event, Event::TournamentArchived(_))).into()],
).await?;
                }
                Event::BlockAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::KnockoutAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::SwissAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::TestAdded(added) => {
                    self.competition_added(stream, &added.competition_id, added.world_rankings, at)
                        .await?;
                }
                Event::BlockUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::KnockoutUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::SwissUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::CompetitionMadeBlock(made) => {
                    self.competition_set(WORLD_RANKINGS, &made.competition_id, made.world_rankings)
                        .await?;
                }
                Event::CompetitionMadeKnockout(made) => {
                    self.competition_set(WORLD_RANKINGS, &made.competition_id, made.world_rankings)
                        .await?;
                }
                Event::CompetitionMadeSwiss(made) => {
                    self.competition_set(WORLD_RANKINGS, &made.competition_id, made.world_rankings)
                        .await?;
                }
                Event::TestUpdated(updated) => {
                    self.competition_set(
                        WORLD_RANKINGS,
                        &updated.competition_id,
                        updated.world_rankings,
                    )
                    .await?;
                }
                Event::CompetitionArchived(archived) => {
                    self.competition_set(ARCHIVED, &archived.competition_id, true)
                        .await?;
                }
                Event::CompetitionRestored(restored) => {
                    self.competition_set(ARCHIVED, &restored.competition_id, false)
                        .await?;
                }
                _ => {}
            }
            changed.heard(event, at);
        }
        self.tournament_changed(stream, &mut changed, version)
            .await?;
        // After the row is written above, and so locked, as `last_played_worked_out` says.
        if events.iter().any(changes_which_games_count) {
            last_played_worked_out(&self.unit_of_work, stream).await?;
        }
        Ok(())
    }

    // A tournament has changed when anything was kept of its own events, or of any of its
    // competitions'. A competition, when anything was kept of its own events, or of its
    // tournament's that are about it or that change what is told of every one of them. Each is
    // written with the later of what is there and the latest moment of the events handed over,
    // which is what writing each of their moments in turn would leave, so that writing them twice,
    // or in another order, leaves what writing them once did; and it is written once for all of
    // them, since every write in a rebuild's one transaction leaves a row behind. The moment is no
    // later than now, which is when the row is written, since an event may say it happened after
    // it was written, as imported ones did, and a row given that moment would be told of by every
    // answer of what has changed since.
    //
    // Its version is written with it, the later of what is there and the version of the last event
    // handed over, for the same reason: it is what the fingerprints are made of
    // (`TournamentsByWebsite::fingerprints_of`), and a moment cannot stand in for it, since an
    // event that says it happened before the last leaves the moment as it was.
    async fn tournament_changed(
        &self,
        tournament: &str,
        changed: &mut Changed,
        version: i64,
    ) -> Result<(), Failure> {
        self.every_competition_changed(tournament, changed).await?;
        for (competition, at) in &changed.competitions {
            self.unit_of_work
                .write(
                    "update competitions
                    set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now()))
                  where competition_id = $1",
                    &[competition.into(), (*at).into()],
                )
                .await?;
        }
        if let Some(at) = changed.tournament {
            self.unit_of_work
                .write(
                    "update tournaments
                    set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now())),
                        version = greatest(version, $3)
                  where tournament_id = $1",
                    &[tournament.into(), at.into(), version.into()],
                )
                .await?;
        }
        // What the competition's own events said before it was known to be in this tournament is
        // the tournament's to hear of now.
        for competition in changed.competitions.keys() {
            self.unit_of_work
                .write(
                    "update tournaments t
                    set changed_at = greatest(t.changed_at, c.changed_at)
                   from competitions c
                  where c.competition_id = $2 and t.tournament_id = $1",
                    &[tournament.into(), competition.into()],
                )
                .await?;
        }
        Ok(())
    }

    // Which of its competitions a player is entered in is not held here, so what changes what is
    // told of every competition moves every one of them: never earlier than it truly was. Written
    // before a competition is added, as well as at the end, so that the competitions it moves are
    // those that were the tournament's when it happened.
    async fn every_competition_changed(
        &self,
        tournament: &str,
        changed: &mut Changed,
    ) -> Result<(), Failure> {
        let Some(at) = changed.every_competition.take() else {
            return Ok(());
        };
        self.unit_of_work
            .write(
                "update competitions
                set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now()))
              where tournament_id = $1",
                &[tournament.into(), at.into()],
            )
            .await?;
        Ok(())
    }

    // A competition's own events are heard of whichever order the streams come in, so its row is
    // made here where its tournament's events have not made it, with no tournament until they do.
    // Its version is written as the tournament's is (`Tournaments::tournament_changed`).
    async fn competition_changed(
        &self,
        competition: &str,
        at: i64,
        version: i64,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "insert into competitions (competition_id, changed_at, version)
             values ($1, least(to_timestamp($2 / 1000.0), now()), $3)
             on conflict (competition_id) do update
               set changed_at = greatest(competitions.changed_at, excluded.changed_at),
                   version = greatest(competitions.version, excluded.version)",
                &[competition.into(), at.into(), version.into()],
            )
            .await?;
        self.unit_of_work
            .write(
                "update tournaments
                set changed_at = greatest(changed_at, least(to_timestamp($2 / 1000.0), now()))
              where tournament_id = (select tournament_id from competitions
                                      where competition_id = $1)",
                &[competition.into(), at.into()],
            )
            .await?;
        Ok(())
    }
}

// The latest moment of the events of a tournament handed over that each row has heard of, written
// once they all have been (`Tournaments::tournament_changed`).
#[derive(Default)]
struct Changed {
    tournament: Option<i64>,
    // By id, so that each is written once, and in the same order however the events came.
    competitions: BTreeMap<String, i64>,
    // Not written yet: what is written is taken.
    every_competition: Option<i64>,
}

impl Changed {
    fn heard(&mut self, event: &Event, at: i64) {
        self.tournament = self.tournament.max(Some(at));
        if let Some(competition) = competition_of(event) {
            let latest = self.competitions.entry(competition).or_insert(at);
            *latest = (*latest).max(at);
        } else if changes_what_is_told_of_competitions(event) {
            self.every_competition = self.every_competition.max(Some(at));
        }
    }
}

// Adding a competition changes which are the tournament's, which is what moving every one of them
// goes by (`Tournaments::every_competition_changed`).
fn is_added(event: &Event) -> bool {
    matches!(
        event,
        Event::BlockAdded(_) | Event::KnockoutAdded(_) | Event::SwissAdded(_) | Event::TestAdded(_)
    )
}

// Which competitions a tournament has in use says which games count towards when it was last played.
fn changes_which_games_count(event: &Event) -> bool {
    is_added(event)
        || matches!(
            event,
            Event::CompetitionArchived(_) | Event::CompetitionRestored(_)
        )
}

// Holds when `tournament` was last played: when a game in use in it, in a competition in use, last
// changed, and nothing where there is none.
//
// Worked out from its games each time rather than moved on by each event, since archiving a game or
// a competition moves it back to a game only the games say. A row that would be left as it is is
// not written, since every write in a rebuild's one transaction leaves a row behind.
//
// Asked only once the tournament's row has been written in the same transaction, which
// `Tournaments` does for every event of a tournament and of its competitions. That holds back
// anybody else adding a game to the tournament until this is kept, and they then count this one:
// without it, two games added at once would each be counted without the other.
async fn last_played_worked_out(
    unit_of_work: &UnitOfWork,
    tournament: &str,
) -> Result<(), Failure> {
    unit_of_work
        .write(&last_played_of("$1"), &[tournament.into()])
        .await?;
    Ok(())
}

/// As `last_played_worked_out`, for the tournament `competition` is in. Where its tournament's
/// events have not been handed over yet it is in none, and nothing is written: they work it out
/// when they are.
///
/// # Errors
///
/// The database's own failure.
pub(crate) async fn last_played_worked_out_for_competition(
    unit_of_work: &UnitOfWork,
    competition: &str,
) -> Result<(), Failure> {
    let its_tournament = "(select tournament_id from competitions where competition_id = $1)";
    unit_of_work
        .write(&last_played_of(its_tournament), &[competition.into()])
        .await?;
    Ok(())
}

// The one statement both write with, so that which games count is said once, with `tournament` the
// SQL that names the tournament.
fn last_played_of(tournament: &str) -> String {
    format!(
        "update tournaments t
            set last_played_at = played.at
           from (select max(g.changed_at) as at
                   from competitions c
                   join competition_games g
                     on g.competition_id = c.competition_id and not g.archived
                  where c.tournament_id = {tournament} and not c.archived) played
          where t.tournament_id = {tournament} and t.last_played_at is distinct from played.at"
    )
}

// The competition a tournament's event is about, where it is about one.
fn competition_of(event: &Event) -> Option<String> {
    event
        .data()
        .get("competitionId")
        .and_then(|id| id.as_str().map(str::to_owned))
}

// What a competition's answers say that is not in its own events: the tournament's days and
// address, and the names of the players and teams. Archiving or restoring one may change what is
// shown, since which players are in use is told, so those are here. Adding or moving a player or a
// team changes none of them: none is in a competition until it is entered, and that is the
// competition's own event.
fn changes_what_is_told_of_competitions(event: &Event) -> bool {
    matches!(
        event,
        Event::TournamentUpdated(_)
            | Event::TournamentPlayerUpdated(_)
            | Event::TournamentPlayerUpdatedV2(_)
            | Event::TournamentPlayerArchived(_)
            | Event::TournamentPlayerRestored(_)
            | Event::TournamentPlayerAnonymised(_)
            | Event::TeamUpdated(_)
            | Event::TeamArchived(_)
            | Event::TeamRestored(_)
            | Event::TeamPlayerUpdated(_)
            | Event::TeamPlayerUpdatedV2(_)
            | Event::TeamPlayerArchived(_)
            | Event::TeamPlayerRestored(_)
            | Event::TeamPlayerAnonymised(_)
    )
}

const WORLD_RANKINGS: &str =
    "update competitions set world_rankings = $2 where competition_id = $1";
const ARCHIVED: &str = "update competitions set archived = $2 where competition_id = $1";

// The code of the region `region` of `country` is now. An event keeps the code it was recorded
// with, and a region can have been written down again since, as Spain's provinces became its
// communities: what is held is the region it is part of now, so that a list narrowed to that
// region finds it, and the event is left as it was. A code the country cannot find is held as it
// was recorded, since the tournament's own events read it, and holding it is no claim about it.
fn region_now(country: &str, region: Option<&str>) -> Option<String> {
    let region = region?;
    Some(
        Countries::there_are()
            .find(country)
            .and_then(|found| found.find_region(region))
            .map_or_else(|| region.to_owned(), |found| found.code().to_owned()),
    )
}

// When an event happened, which every event says.
fn occurred_at(event: &Event) -> Result<i64, Failure> {
    let written = event
        .data()
        .get("occurredAt")
        .and_then(|moment| moment.as_str().map(str::to_owned))
        .ok_or("An event says no moment.")?;
    Ok(ReadOnlyDate::from_str(&written)
        .map_err(as_refusal)?
        .to_millis())
}

#[async_trait]
impl Projection<Event> for Tournaments {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: an event is made of what JSON can say, as `Event::data` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, first_event, events).await
    }
}
