//! The world of the tournaments the read models hold, and its steps: a tournament's events made as
//! a feature says it is to be, projected into the read model on a database of the scenario's own,
//! each append in a request of its own, as the projecting store makes one; and what the tables hold
//! read back. Its competitions are added and changed the same way, and the read models the scenario
//! keeps are made again from the events it made. Who has a part in each is kept too where a
//! scenario stands that read model up, with its steps in `support/parts_in_tournaments.rs`.
//! Included by the steps of the features about the tournaments read models.
#[path = "../../domain/support/lookup.rs"]
#[allow(dead_code)]
mod lookup;

pub use lookup::Lookup;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::competition_games::GamesKept;
use croquetscores_application::operations::tournaments::competition_standings::StandingsKept;
use croquetscores_application::operations::tournaments::games_to_tell::WhoPlayed;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::tournament_contents::{
    CompetitionOfApps, TournamentForAppsRead,
};
use croquetscores_application::operations::tournaments::tournament_pages::{
    CompetitionInUse, CompetitionOfPage, PeopleOfTournament, PlayerOfPage, TournamentOfPage,
};
use croquetscores_application::operations::tournaments::tournaments_of_account::{
    PartInTournamentOfAccount, TournamentOfAccount,
};
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite, TournamentsByWebsite as _, filter_for,
};
use croquetscores_application::ports::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionPlayerId, GameId};
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentError, TournamentId};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::maintenance::Exit;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages;
use croquetscores_infrastructure::read_models::tournaments::Tournaments;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};

use crate::database::ScenarioDatabase;

/// What the tournaments are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    pub unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<Tournaments>,
    by_website: Arc<TournamentsByWebsite>,
    pub contents: Arc<TournamentContents>,
    pub search: Arc<SearchByWebsite>,
    #[allow(dead_code)]
    pub pages: Arc<TournamentPages>,
    pub games: Arc<CompetitionGames>,
    pub by_account: Arc<TournamentsByAccount>,
    pub by_address: Arc<TournamentsByAddress>,
}

/// Whoever manages, where nothing turns on it.
const MANAGER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

/// Every change is made at the same moment, unless a scenario says when: when is not what most of
/// these scenarios are about.
const AT: &str = "2026-09-26T10:00:00.000Z";

/// The names a step says, each in quotes, in the order it says them.
#[allow(dead_code)]
pub fn quoted(said: &str) -> Vec<&str> {
    said.split('"').skip(1).step_by(2).collect()
}

/// What a tournament is to be, as an update says everything it is.
#[derive(Debug, Clone)]
pub struct ToBe {
    name: String,
    starts: String,
    finishes: String,
    pub format: String,
    sport: String,
    country: String,
    region: Option<String>,
    website: String,
    national: bool,
    international: bool,
    /// Set only by the steps of what the pages show, in `support/of_pages.rs`, as is the one below.
    pub subtitle: Option<String>,
    /// Whether a test level on matches is drawn, which an event leaves out unless it is.
    pub level_tests_drawn: bool,
}

impl ToBe {
    /// The host of the website it is to be on.
    #[allow(dead_code)]
    pub fn website(&self) -> &str {
        &self.website
    }

    /// The address a tournament is found at: the year it starts in, its sport and its name as a
    /// slug.
    ///
    /// # Panics
    ///
    /// Where what it starts on is shorter than the four characters of a year, or its fourth is not
    /// the end of a character.
    pub fn address(&self) -> String {
        format!(
            "{}/{}/{}",
            &self.starts[..4],
            self.sport,
            self.name.to_lowercase().replace(' ', "-")
        )
    }

    /// What an event of either kind says of it.
    ///
    /// # Panics
    ///
    /// As `address` does: where what it starts on is shorter than the four characters of a year, or
    /// its fourth is not the end of a character.
    fn says(&self, at: &str) -> Value {
        let mut said = json!({
            "createdBy": MANAGER,
            "occurredAt": at,
            "name": self.name,
            "starts": self.starts,
            "finishes": self.finishes,
            "format": self.format,
            "sport": self.sport,
            "country": self.country,
            "national": self.national,
            "international": self.international,
            "address": self.address(),
        });
        if let Some(region) = &self.region {
            said["region"] = json!(region);
        }
        if let Some(subtitle) = &self.subtitle {
            said["subtitle"] = json!(subtitle);
        }
        if self.level_tests_drawn {
            said["levelTestsDrawn"] = json!(true);
        }
        said
    }
}

/// A row of the tournaments table, or a tournament as a list of them holds it, so that the steps of
/// what is held ask either.
#[derive(Debug, Clone)]
pub struct HeldRow {
    pub name: String,
    pub website: String,
    pub starts: String,
    pub finishes: String,
    pub address: String,
    pub country: String,
    pub region: Option<String>,
    pub sport: String,
    pub archived: bool,
    pub national: bool,
    pub international: bool,
    /// Nothing where a list held it, since a list says nothing of when a tournament was archived
    /// or last changed.
    pub moments: Option<HeldMoments>,
}

/// When a row of the tournaments table says a tournament was created, archived and last changed,
/// in milliseconds.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_field_names,
    reason = "each is named as the column it is read from"
)]
pub struct HeldMoments {
    created_at: i64,
    archived_at: Option<i64>,
    changed_at: i64,
}

impl HeldRow {
    /// When the row says the tournament was archived and last changed.
    ///
    /// # Panics
    ///
    /// Where it was held by a list, which says no moments of a tournament.
    fn moments(&self) -> &HeldMoments {
        self.moments
            .as_ref()
            .unwrap_or_else(|| panic!("A list says no moments of {}.", self.name))
    }
}

/// A competition the scenario added, by the name it gave it, which a scenario keeps different from
/// every other's.
#[derive(Debug, Clone)]
pub struct CompetitionMade {
    pub name: String,
    pub tournament: String,
    /// What the tournament was called when the competition was added to it, which is what a
    /// scenario goes on calling it by however the tournament is renamed afterwards.
    pub added_to: String,
    pub id: String,
    /// What it is now, as an update says it, where a step of this file added it. Nothing where the
    /// tournament itself did (`support/in_tournaments.rs`), which is asked what it is instead.
    pub now: Value,
}

/// A row of the competitions table, with the name of the tournament it is in.
#[derive(Debug, Clone)]
struct HeldCompetition {
    id: String,
    tournament: String,
    world_rankings: bool,
    archived: bool,
}

/// A team the scenario added, with what it was last said to be, since an update says everything it
/// is again.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TeamMade {
    /// What the scenario goes on calling it, which is the name it was added with.
    pub name: String,
    /// What it is called now.
    pub called: String,
    pub tournament: String,
    pub id: TeamId,
    pub short_name: String,
}

/// A player the scenario added to a team, by the name they were added with.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TeamPlayerMade {
    pub name: String,
    pub team: String,
    pub tournament: String,
    pub team_id: TeamId,
    pub id: TeamPlayerId,
}

/// What the steps of what is in a tournament made and were told, in `support/in_tournaments.rs`:
/// its teams and their players, and what an app and the players' pages last read.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct InTournaments {
    pub teams: Vec<TeamMade>,
    pub team_players: Vec<TeamPlayerMade>,
    /// What the last reading of a tournament for an app answered, where one was read.
    pub read: Lookup<TournamentForAppsRead>,
    /// What the last reading of a competition for an app answered.
    pub competition: Option<CompetitionOfApps>,
    /// What the players' pages were last told, or why they were told nothing.
    pub people: Option<Result<PeopleOfTournament, String>>,
    /// What the last reading back of a team's players found in the table, a row to each.
    pub team_players_held: Vec<Value>,
}

/// What the steps of a competition's games made and were told, in `support/kept_games.rs`. Each
/// thing is found by its name and where it is, written "Sam Someone of Spring Open", "Sam Someone
/// in Block A of Spring Open" and "the first in Block A of Spring Open", so that two competitions
/// can each have one.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct KeptGames {
    /// Whether the games of each competition are kept too, which only the feature about them
    /// stands up.
    pub keeping: bool,
    /// Each competition's own stream, by its id as it is written, with its events.
    pub streams: Vec<(String, Vec<Event>)>,
    pub players: Vec<(String, TournamentPlayerId)>,
    pub entries: Vec<(String, CompetitionPlayerId)>,
    pub games: Vec<(String, GameId)>,
    /// What the last reading back of a competition's games answered.
    pub kept: Option<GamesKept>,
    /// What the last reading back of a competition's standings answered.
    pub standings: Option<StandingsKept>,
    /// Who the games read back are said to be played by, where a scenario says so in place of the
    /// players the competition keeps.
    pub who: Option<HashMap<String, WhoPlayed>>,
}

/// What the steps of who has a part in each tournament made and were told, in
/// `support/parts_in_tournaments.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct OfAccounts {
    /// Whether who has a part in each tournament is kept too, which only the feature about it
    /// stands up.
    pub keeping: bool,
    /// The account for each address the scenario names, made the first time it is named.
    pub accounts: HashMap<String, AccountId>,
    /// What the last list of an account's tournaments answered.
    pub found: Vec<TournamentOfAccount>,
    /// What the last looking for the part of an account in one tournament answered.
    pub part: Lookup<PartInTournamentOfAccount>,
}

/// What the steps of what the pages show were told, in `support/of_pages.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct OfPages {
    /// What the last reading of a tournament's page answered, where one was read.
    pub page: Lookup<TournamentOfPage>,
    /// What the last reading of a tournament's competitions in use answered.
    pub in_use: Option<Vec<CompetitionInUse>>,
    /// What the last reading of a competition for its own page answered.
    pub competition: Lookup<CompetitionOfPage>,
    /// What the last reading of a competition's players for its page answered, or how it failed.
    pub players: Option<Result<Vec<PlayerOfPage>, String>>,
    /// What the last reading of the names of a tournament's players answered.
    pub names: Option<HashMap<String, String>>,
}

/// What the steps of the morning email of the tournaments added said of the world the script runs
/// in, and what the script did in it, in `cli/tournaments_added.steps.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct AddedEmailed {
    /// The moment the script runs at.
    pub now: Option<ReadOnlyDate>,
    pub administrator: String,
    pub unreadable: bool,
    pub email_fails: bool,
    pub emails: Vec<EmailToSend>,
    pub said: Vec<String>,
    pub exit: Option<Exit>,
}

#[derive(Default, World)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own, not a state of one thing"
)]
pub struct HeldTournaments {
    pub standing: Option<Standing>,
    /// What each tournament the scenario has named is to be, by the name it is to have first.
    to_be: Vec<(String, ToBe)>,
    /// Each tournament made, by the name the scenario goes on calling it, with its events.
    pub made: Vec<(String, TournamentId, Vec<Event>)>,
    /// What the last reading back found in the tables, or what the last list of an account's
    /// tournaments held.
    pub held: Vec<HeldRow>,
    /// What the last asking of a list of tournaments answered.
    listed: Vec<TournamentOfWebsite>,
    /// What the last asking of a website's years, or of an account's, answered.
    pub years: Vec<i32>,
    /// What the scenario chose to narrow a website's tournaments by.
    filter_chosen: FilterChosen,
    /// Whether it is a list of tournaments, every website's or one website's, that was last looked
    /// for, and not the tables' rows that were last read back.
    pub looked_for_a_list: bool,
    /// The website those played were last looked for on, where a scenario named one.
    played_on: Option<String>,
    /// Whether what is in each tournament is kept too, which only the features about it stand up.
    pub keeping_contents: bool,
    /// Whether the names a search finds are kept too, which only the features about them stand up.
    pub keeping_search: bool,
    /// Whether the addresses each tournament has had, and its years, are kept too, which only the
    /// feature about when every read model's rows changed stands up here: the feature about them
    /// has a world of its own (`support/by_address.rs`).
    pub keeping_addresses: bool,
    /// What each player the scenario names is to be when they are added, as an event says it. Read
    /// only by the steps of what is in a tournament, in `support/kept_contents.rs`, as are the two
    /// below.
    #[allow(dead_code)]
    pub player_to_be: Vec<(String, Value)>,
    /// Each player added, by the name the scenario goes on calling them, with the tournament they
    /// were added to and what they are now, as an event says it.
    #[allow(dead_code)]
    pub players_made: Vec<(String, String, Value)>,
    /// What the last reading back of a tournament's players found in the table, a row to each.
    #[allow(dead_code)]
    pub players_held: Vec<Value>,
    /// What the last reading back of the names a search looks in found, a row to each: whether it
    /// is a tournament's or a competition's, the name as it is kept, and when it last changed.
    #[allow(dead_code)]
    pub search_names_held: Vec<(String, String, i64)>,
    /// A stream that is not a tournament's, where a scenario wrote to one.
    #[allow(dead_code)]
    pub other_stream: Option<String>,
    /// Each competition added, in the order the scenario added them.
    pub competitions_made: Vec<CompetitionMade>,
    /// What the last reading back found in the competitions table.
    competitions_held: Vec<HeldCompetition>,
    /// How the last rebuild went, kept and not thrown so that a scenario can say it did not fail:
    /// one that fails is rolled back and leaves the tables as they were.
    rebuilt: Option<Result<(), String>>,
    #[allow(dead_code)]
    pub in_it: InTournaments,
    #[allow(dead_code)]
    pub games: KeptGames,
    #[allow(dead_code)]
    pub of_pages: OfPages,
    #[allow(dead_code)]
    pub of_accounts: OfAccounts,
    #[allow(dead_code)]
    pub added: AddedEmailed,
    /// The moment a scenario said the next tournament created, or account given a part, happened
    /// at, where it said one.
    #[allow(dead_code)]
    pub now: Option<String>,
    /// Whether a rebuild is to be given every competition's stream before any tournament's.
    competitions_first: bool,
    /// How the last event a scenario let be refused was projected, kept and not thrown so that a
    /// scenario can say it was refused.
    #[allow(dead_code)]
    pub projected: Option<Result<(), String>>,
    /// The fingerprint of each tournament, by its id, as the last asking for them answered.
    fingerprints: Option<HashMap<String, String>>,
    /// The fingerprints as an earlier asking answered them, for the last to be compared with.
    fingerprints_before: Option<HashMap<String, String>>,
}

impl std::fmt::Debug for HeldTournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HeldTournaments")
            .field("held", &self.held)
            .field("listed", &self.listed)
            .field("years", &self.years)
            .finish_non_exhaustive()
    }
}

impl HeldTournaments {
    /// The read models and the scenario's database they are kept in, stood up the first time they
    /// are asked for.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::create` does: where the database cannot be reached, or the template it
    /// is copied from cannot be made.
    pub async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            self.standing = Some(Standing {
                read_model: Arc::new(Tournaments::new(Arc::clone(&unit_of_work))),
                by_website: Arc::new(TournamentsByWebsite::new(Arc::clone(&unit_of_work))),
                contents: Arc::new(TournamentContents::new(Arc::clone(&unit_of_work))),
                search: Arc::new(SearchByWebsite::new(Arc::clone(&unit_of_work))),
                pages: Arc::new(TournamentPages::new(Arc::clone(&unit_of_work))),
                games: Arc::new(CompetitionGames::new(Arc::clone(&unit_of_work))),
                by_account: Arc::new(TournamentsByAccount::new(Arc::clone(&unit_of_work))),
                by_address: Arc::new(TournamentsByAddress::new(Arc::clone(&unit_of_work))),
                unit_of_work,
                database,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    /// What the tournament `name` is to be.
    ///
    /// # Panics
    ///
    /// Where nothing says what a tournament called `name` is to be.
    pub fn the_to_be_of(&mut self, name: &str) -> &mut ToBe {
        &mut self
            .to_be
            .iter_mut()
            .find(|(called, _)| called == name)
            .unwrap_or_else(|| panic!("Nothing says what {name} is to be."))
            .1
    }

    /// Into the tournaments first and then what is in them, as the projecting store has them,
    /// since what is in a tournament is kept with its sport and country as the tournaments hold
    /// them.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, as `standing` says, or a read model the scenario keeps
    /// fails to project the events.
    pub async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        self.try_project(stream, first, events)
            .await
            .expect("projected");
    }

    /// Projects `events`, the stream's from `first`, with every read model the scenario keeps, and
    /// says whether they took them.
    ///
    /// # Errors
    ///
    /// Whatever a read model the scenario keeps fails to project the events with.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, as `standing` says.
    pub async fn try_project(
        &mut self,
        stream: String,
        first: u64,
        events: Vec<Event>,
    ) -> Result<(), Failure> {
        let keeping_contents = self.keeping_contents;
        let keeping_search = self.keeping_search;
        let keeping_games = self.games.keeping;
        let keeping_parts = self.of_accounts.keeping;
        let keeping_addresses = self.keeping_addresses;
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let contents = Arc::clone(&standing.contents);
        let search = Arc::clone(&standing.search);
        let games = Arc::clone(&standing.games);
        let by_account = Arc::clone(&standing.by_account);
        let by_address = Arc::clone(&standing.by_address);
        standing
            .unit_of_work
            .in_transaction(|| async {
                read_model.project(&stream, first, &events).await?;
                if keeping_parts {
                    by_account.project(&stream, first, &events).await?;
                }
                if keeping_addresses {
                    by_address.project(&stream, first, &events).await?;
                }
                if keeping_contents {
                    contents.project(&stream, first, &events).await?;
                }
                if keeping_search {
                    search.project(&stream, first, &events).await?;
                }
                if keeping_games {
                    games.project(&stream, first, &events).await?;
                }
                Ok(())
            })
            .await
    }

    /// The tournament the scenario calls `called`, as its events so far say it is.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or its events cannot be read back as a
    /// tournament. Otherwise never in practice: only where `Tournament::from_stream` does, and it
    /// says why it does not.
    pub fn the_tournament(&self, called: &str) -> Tournament {
        let (_, id, events) = self
            .made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        Tournament::from_stream(id.clone(), events)
            .unwrap_or_else(|failure| panic!("{called} cannot be read: {}", failure.code()))
    }

    /// Whoever manages, where nothing turns on it.
    ///
    /// # Panics
    ///
    /// Never in practice: the manager is written as an account's id.
    #[allow(dead_code)]
    pub fn manager() -> AccountId {
        AccountId::from_str(MANAGER).expect("an account")
    }

    /// The account for `address`, made the first time it is named.
    pub fn account_for(&mut self, address: &str) -> AccountId {
        self.of_accounts
            .accounts
            .entry(address.to_owned())
            .or_insert_with(AccountId::mint)
            .clone()
    }

    /// Whoever created the tournament the scenario calls `called`, who manages it.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the first of its events names no account
    /// as its creator. Otherwise never in practice: only where `Event::data` does, and it says why
    /// it does not.
    pub fn creator_of(&self, called: &str) -> AccountId {
        let (_, _, events) = self
            .made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        AccountId::from_str(
            events[0]
                .data()
                .get("createdBy")
                .and_then(Value::as_str)
                .expect("a creator"),
        )
        .expect("an account")
    }

    /// The moment every change is made at.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment is written as a moment is.
    pub fn moment() -> ReadOnlyDate {
        ReadOnlyDate::from_str(AT).expect("a moment")
    }

    /// `events` appended to the stream of the competition whose id is written `id`, which is its
    /// own and not its tournament's.
    ///
    /// # Panics
    ///
    /// Where the competition's stream holds more events than can be counted, which it never does in
    /// practice, or where `project` does: the database cannot be reached, or a read model fails to
    /// project the events.
    #[allow(dead_code)]
    pub async fn append_to_competition(&mut self, id: &str, events: Vec<Event>) {
        if !self.games.streams.iter().any(|(each, _)| each == id) {
            self.games.streams.push((id.to_owned(), Vec::new()));
        }
        let (_, kept) = self
            .games
            .streams
            .iter_mut()
            .find(|(each, _)| each == id)
            .expect("just made");
        let first = u64::try_from(kept.len()).expect("a count") + 1;
        kept.extend(events.iter().cloned());
        self.project(id.to_owned(), first, events).await;
    }

    /// `change` made to the tournament the scenario calls `called` by the tournament itself, as
    /// whoever created it at the moment every change is made, so that what the read models are
    /// given is what the application would give them: the order a thing is moved to, the number an
    /// archived competition's name is given, the slug a test is found by. Each event it records is
    /// appended.
    ///
    /// # Panics
    ///
    /// As `done_to_at` does: where no tournament called `called` was created, it cannot be read
    /// back, or it refuses `change`; or where the events it records cannot be projected.
    #[allow(dead_code)]
    pub async fn done_to(
        &mut self,
        called: &str,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), TournamentError>,
    ) {
        self.done_to_at(called, Self::moment(), change).await;
    }

    /// The same, done at `at`, where when it was done is what a scenario is about.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, it cannot be read back or names no creator,
    /// or it refuses `change`; or where the events it records cannot be projected, as `project`
    /// says. Where `HeldTournaments::creator_of` or `HeldTournaments::the_tournament` does, as each
    /// says.
    #[allow(dead_code)]
    pub async fn done_to_at(
        &mut self,
        called: &str,
        at: ReadOnlyDate,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), TournamentError>,
    ) {
        let mut tournament = self.the_tournament(called);
        let by = Asker::Account(self.creator_of(called));
        change(&mut tournament, &by, at)
            .unwrap_or_else(|failure| panic!("{called} refused it: {}", failure.code()));
        for event in tournament.hand_over() {
            self.append_event_to(called, event).await;
        }
    }

    /// Appends an event of `name`, saying `data`, to the tournament the scenario calls `called`.
    ///
    /// # Panics
    ///
    /// Where an event of `name` cannot be read from `data`, which is a fault in the steps, no
    /// tournament called `called` was created, or the event cannot be projected, as `project` says.
    /// Otherwise never in practice: only where `Event::from_stored` does, and it says why it does
    /// not.
    pub async fn append_to(&mut self, called: &str, name: &str, data: &Value) {
        let event = Event::from_stored(name, data).expect("an event");
        self.append_event_to(called, event).await;
    }

    /// Appends `event` to the tournament the scenario calls `called`, and projects it.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the event cannot be projected, as
    /// `project` says.
    async fn append_event_to(&mut self, called: &str, event: Event) {
        self.try_append_event_to(called, event)
            .await
            .expect("projected");
    }

    /// Appends `event` to the tournament the scenario calls `called`, and projects it, saying
    /// whether the read models took it. An event they refuse is not kept in its stream.
    ///
    /// # Errors
    ///
    /// Whatever a read model the scenario keeps fails to project the event with.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the database cannot be reached, as
    /// `try_project` says.
    pub async fn try_append_event_to(&mut self, called: &str, event: Event) -> Result<(), Failure> {
        let at = self
            .made
            .iter()
            .position(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        let (_, id, events) = &mut self.made[at];
        events.push(event.clone());
        let (stream, first) = (
            id.value().to_owned(),
            u64::try_from(events.len()).expect("a count"),
        );
        let projected = self.try_project(stream, first, vec![event]).await;
        // An event the read models refuse is not kept in the stream either, as the append and the
        // projection are one transaction where the site makes them, so that nothing after it in
        // the scenario replays it.
        if projected.is_err() {
            self.made[at].2.pop();
        }
        projected
    }

    /// The tournament `called` updated to be as `change` leaves what it is to be, at `at`, which is
    /// written to the millisecond, as events keep a moment, whether or not the scenario wrote it
    /// so.
    ///
    /// # Panics
    ///
    /// Where `at` is not a moment, nothing says what `called` is to be, what it is to be has no
    /// year to start in, or the update cannot be appended, as `append_to` says.
    pub async fn updated(&mut self, called: &str, at: &str, change: impl FnOnce(&mut ToBe)) {
        let at = ReadOnlyDate::from_millis(millis_of(at))
            .expect("a moment")
            .to_iso_string();
        let at = at.as_str();
        let mut now = self.the_to_be_of(called).clone();
        change(&mut now);
        // What it is now is what it is to be from here on, under the name it has.
        *self.the_to_be_of(called) = now.clone();
        self.append_to(called, "tournament-updated", &now.says(at))
            .await;
    }

    /// The last added of that name, since a name is free to be given again once the competition
    /// that had it is archived.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to the tournament `tournament`.
    pub fn the_competition_made(&mut self, name: &str, tournament: &str) -> &mut CompetitionMade {
        self.competitions_made
            .iter_mut()
            .rfind(|made| made.name == name && made.tournament == tournament)
            .unwrap_or_else(|| panic!("{tournament} has no {name}."))
    }

    /// A competition of the tournament `called` remembered by `name`, which is what a scenario goes
    /// on calling it whatever it is renamed.
    #[allow(dead_code)]
    pub fn competition_remembered(&mut self, name: &str, called: &str) -> CompetitionId {
        let id = CompetitionId::mint();
        self.competitions_made.push(CompetitionMade {
            name: name.to_owned(),
            tournament: called.to_owned(),
            added_to: called.to_owned(),
            id: id.value().to_owned(),
            now: Value::Null,
        });
        id
    }

    /// The id of the competition `name` last added to the tournament `tournament`.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `tournament`, or its id is not written as
    /// one, which it always is in practice.
    #[allow(dead_code)]
    pub fn the_competition_id(&mut self, name: &str, tournament: &str) -> CompetitionId {
        CompetitionId::from_str(&self.the_competition_made(name, tournament).id).expect("an id")
    }

    /// The order after every competition the scenario gave the tournament `called`, as the
    /// tournament gives one to a competition added or archived.
    ///
    /// # Panics
    ///
    /// Never in practice: a scenario adds nowhere near as many competitions as cannot be counted.
    pub fn next_competition_order(&self, called: &str) -> i64 {
        let before = self
            .competitions_made
            .iter()
            .filter(|made| made.tournament == called)
            .count();
        (i64::try_from(before).expect("a count") + 1) * ORDER_STEP
    }

    /// A block of one round called `name` added to the tournament `called`, after those it has.
    ///
    /// # Panics
    ///
    /// As `competition_added` does: where the scenario already has a competition called `name`, or
    /// the tournament `called` was not created or the event cannot be appended.
    pub async fn block_added(&mut self, called: &str, name: &str, world_rankings: bool) {
        self.competition_added(called, name, "block", world_rankings)
            .await;
    }

    /// A competition of `kind`, a block, a knockout or a Swiss, called `name`, added to the
    /// tournament `called` after those it has: a block of one round, a knockout of two places and a
    /// Swiss, each played the best of 1.
    ///
    /// # Panics
    ///
    /// Where the scenario already has a competition called `name`, `kind` is not a block, a
    /// knockout or a Swiss, no tournament called `called` was created, or the event cannot be
    /// appended, as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_added(
        &mut self,
        called: &str,
        name: &str,
        kind: &str,
        world_rankings: bool,
    ) {
        // What is held of a competition is found by its name alone.
        assert!(
            self.competitions_made.iter().all(|made| made.name != name),
            "The scenario already has a competition called {name}."
        );
        let id = CompetitionId::mint().value().to_owned();
        let order = self.next_competition_order(called);
        let mut now = json!({
            "competitionId": id,
            "name": name,
            "handicap": false,
            "drawsAllowed": false,
            "worldRankings": world_rankings,
        });
        match kind {
            "block" => {
                now["bestOf"] = json!(1);
                now["rounds"] = json!(1);
                now["tieBreak"] = json!("net-games-net-hoops-who-beat-who");
            }
            "knockout" => {
                now["places"] = json!(2);
                now["rounds"] = json!([1]);
            }
            "swiss" => now["bestOf"] = json!(1),
            other => panic!("{other} is no kind of competition a search keeps."),
        }
        let mut said = now.clone();
        said["createdBy"] = json!(self.creator_of(called).value());
        said["occurredAt"] = json!(AT);
        said["slug"] = json!(name.to_lowercase().replace(' ', "-"));
        said["order"] = json!(order);
        self.competitions_made.push(CompetitionMade {
            name: name.to_owned(),
            tournament: called.to_owned(),
            added_to: called.to_owned(),
            id,
            now,
        });
        self.append_to(called, &format!("tournament-{kind}-added"), &said)
            .await;
    }

    /// The block `name` of the tournament `called` said again as `change` leaves it, as an update
    /// says the whole of what it is.
    ///
    /// # Panics
    ///
    /// As `competition_updated` does: where no block called `name` was added to `called` by a step
    /// of this file, or the update cannot be appended.
    pub async fn block_updated(
        &mut self,
        called: &str,
        name: &str,
        change: impl FnOnce(&mut Value),
    ) {
        self.competition_updated(called, name, AT, change).await;
    }

    /// The competition `name` of the tournament `called` said again at `at` as `change` leaves it,
    /// by the update of its own kind, which is told by what it says it is: only a knockout has
    /// places, and only a block a tie break.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, it was added by the tournament
    /// itself rather than by a step of this file, or the update cannot be appended, as `append_to`
    /// says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_updated(
        &mut self,
        called: &str,
        name: &str,
        at: &str,
        change: impl FnOnce(&mut Value),
    ) {
        let made = self.the_competition_made(name, called);
        assert!(
            !made.now.is_null(),
            "{name} was added by the tournament itself, and is changed by it."
        );
        change(&mut made.now);
        let kind = if made.now.get("places").is_some() {
            "knockout"
        } else if made.now.get("tieBreak").is_some() {
            "block"
        } else {
            "swiss"
        };
        let mut said = made.now.clone();
        said["createdBy"] = json!(self.creator_of(called).value());
        said["occurredAt"] = json!(at);
        self.append_to(called, &format!("tournament-{kind}-updated"), &said)
            .await;
    }

    /// The competition `name` as it was added to the tournament then called `tournament`.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to a tournament then called `tournament`.
    pub fn the_competition_added(&self, name: &str, tournament: &str) -> &CompetitionMade {
        self.competitions_made
            .iter()
            .rfind(|made| made.name == name && made.added_to == tournament)
            .unwrap_or_else(|| panic!("No {name} was added to {tournament}."))
    }

    /// The competition `name` as the competitions were last read back.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added, or it is not among those read back.
    fn held_competition(&self, name: &str) -> &HeldCompetition {
        let made = self
            .competitions_made
            .iter()
            .find(|made| made.name == name)
            .unwrap_or_else(|| panic!("No competition called {name} was added."));
        self.competitions_held
            .iter()
            .find(|held| held.id == made.id)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.competitions_held))
    }

    /// The tournament `name` as the tournaments were last read back.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` is among those read back.
    pub fn held(&self, name: &str) -> &HeldRow {
        self.held
            .iter()
            .find(|held| held.name == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.held))
    }
}

/// Stands up the read models of the tournaments, on a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `HeldTournaments::standing` says.
#[given(expr = "the tournaments read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.standing().await;
}

/// Said again whole, with its new name, by the update of its own kind.
///
/// # Panics
///
/// Where no competition called `name` was added to `called` by a step of this file, where `at` is
/// not a moment, or where the update cannot be appended, as `HeldTournaments::competition_updated`
/// says.
#[given(expr = "the competition {string} of {string} is renamed {string} at {string}")]
async fn competition_renamed_at(
    world: &mut HeldTournaments,
    name: String,
    called: String,
    renamed: String,
    at: String,
) {
    world
        .competition_updated(&called, &name, &at, |now| now["name"] = json!(renamed))
        .await;
}

// What a tournament is to be -------------------------------------------------------------------

/// A tournament of one day on Croquet Scores unless the scenario says otherwise, played in the
/// region "vic" of the country "au".
///
/// # Panics
///
/// Where the scenario has already said what a tournament called `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a tournament {string} to start on {string}")]
fn a_tournament_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    // A second would be one nothing asks, since what a tournament is to be is found by its name,
    // and a scenario saying it twice would pass on whichever came first.
    assert!(
        world.to_be.iter().all(|(called, _)| *called != name),
        "{name} is already to be."
    );
    let starts = format!("{day}T00:00:00.000Z");
    world.to_be.push((
        name.clone(),
        ToBe {
            name,
            finishes: starts.clone(),
            starts,
            format: "Standard".to_owned(),
            sport: "ac".to_owned(),
            country: "au".to_owned(),
            region: Some("vic".to_owned()),
            website: "croquetscores.com".to_owned(),
            national: false,
            international: false,
            subtitle: None,
            level_tests_drawn: false,
        },
    ));
}

/// Says the tournament `name` is to finish on `day`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to finish on {string}")]
fn to_finish_on(world: &mut HeldTournaments, name: String, day: String) {
    world.the_to_be_of(&name).finishes = format!("{day}T00:00:00.000Z");
}

/// In the first sport the website offers, since a tournament on Gateball Scores is a game of
/// gateball whatever else it is.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be on the website {string}")]
fn to_be_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    let to_be = world.the_to_be_of(&name);
    let sport = if website == "gateballscores.com" {
        "gb"
    } else {
        "ac"
    };
    sport.clone_into(&mut to_be.sport);
    to_be.website = website;
}

/// Says the tournament `name` is to be for the sport `sport`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be for the sport {string}")]
fn to_be_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    world.the_to_be_of(&name).sport = sport;
}

/// Says the tournament `name` is to be played in the country `country`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    world.the_to_be_of(&name).country = country;
}

/// Says the tournament `name` is to be played in the region `region`.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    world.the_to_be_of(&name).region = Some(region);
}

/// Says the tournament `name` is to be played in no region.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be played in no region")]
fn to_be_played_in_no_region(world: &mut HeldTournaments, name: String) {
    world.the_to_be_of(&name).region = None;
}

/// Says the tournament `name` is to be national, and not international.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be national")]
fn to_be_national(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (true, false);
}

/// Says the tournament `name` is to be international, and not national.
///
/// # Panics
///
/// Where nothing says what `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} to be international")]
fn to_be_international(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    (to_be.national, to_be.international) = (false, true);
}

// What is done to it ---------------------------------------------------------------------------

// A step that is defined as a When as well as a Given is the same step, read as either, since what
// one scenario sets up is what another does.

/// By the account for the address named, so that whoever a scenario says created a tournament
/// manages it; at the moment the scenario said, where it said one.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where what it is to start on does not begin with a
/// year, where the moment the scenario said is not one an event can say, or where the scenario's
/// database cannot be made or the read models do not take the event, as `HeldTournaments::project`
/// says. Otherwise never in practice: only where `Event::from_stored` does, and it says why it does
/// not.
#[given(expr = "{string} is created by the account for {string}")]
#[when(expr = "{string} is created by the account for {string}")]
async fn is_created(world: &mut HeldTournaments, name: String, address: String) {
    let at = world.now.clone().unwrap_or_else(|| AT.to_owned());
    let mut said = world.the_to_be_of(&name).says(&at);
    said["website"] = json!(world.the_to_be_of(&name).website);
    said["createdBy"] = json!(world.account_for(&address).value());
    let event = Event::from_stored("tournament-created", &said).expect("an event");
    let id = TournamentId::mint();
    world.made.push((name, id.clone(), vec![event.clone()]));
    world.project(id.value().to_owned(), 1, vec![event]).await;
}

/// By the account for the address named, at `at`, so that when it was created is what the scenario
/// says whatever else it said.
///
/// # Panics
///
/// As creating it at the moment the scenario said does: where nothing says what `name` is to be, or
/// where `at` is not a moment an event can say.
#[given(expr = "{string} is created by the account for {string} at {string}")]
async fn is_created_at(world: &mut HeldTournaments, name: String, address: String, at: String) {
    let written = if at.contains('.') {
        at
    } else {
        at.replace('Z', ".000Z")
    };
    let said = world.now.replace(written);
    is_created(world, name, address).await;
    world.now = said;
}

/// Renames the tournament `name` to `renamed`, at the moment every change is made at unless a
/// scenario says when.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where no tournament called `name` was created, or where
/// the update cannot be appended, as `renamed_at` says.
#[given(expr = "{string} is renamed {string}")]
#[when(expr = "{string} is renamed {string}")]
async fn is_renamed(world: &mut HeldTournaments, name: String, renamed: String) {
    renamed_at(world, &name, &renamed, AT).await;
}

/// Renames the tournament `name` to `renamed` at `at`.
///
/// # Panics
///
/// Where `at` is not a moment, where nothing says what `name` is to be, where no tournament called
/// `name` was created, or where the update cannot be appended, as `renamed_at` says.
#[given(expr = "{string} is renamed {string} at {string}")]
async fn is_renamed_at(world: &mut HeldTournaments, name: String, renamed: String, at: String) {
    renamed_at(world, &name, &renamed, &at).await;
}

/// The tournament `name` renamed `renamed` at `at`, and called by its new name from here on.
///
/// # Panics
///
/// Where `HeldTournaments::updated` does: `at` is not a moment, nothing says what `name` is to be,
/// or the update cannot be appended; or where no tournament called `name` was created.
async fn renamed_at(world: &mut HeldTournaments, name: &str, renamed: &str, at: &str) {
    world
        .updated(name, at, |to_be| renamed.clone_into(&mut to_be.name))
        .await;
    // Called by its new name from here on.
    let at = world
        .made
        .iter()
        .position(|(each, _, _)| *each == name)
        .expect("made");
    renamed.clone_into(&mut world.made[at].0);
    let to_be = world
        .to_be
        .iter_mut()
        .find(|(called, _)| *called == name)
        .expect("to be");
    renamed.clone_into(&mut to_be.0);
    // Its competitions are the renamed tournament's from here on too.
    for made in &mut world.competitions_made {
        if made.tournament == name {
            renamed.clone_into(&mut made.tournament);
        }
    }
}

/// Its finish moved along with it where the new start is after it, since a tournament cannot finish
/// before it starts, and what finish it has is not what these scenarios are about.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where `day` does not begin with a year, or where the
/// update cannot be appended, as `updated_to_start_on` says.
#[given(expr = "{string} is updated to start on {string}")]
#[when(expr = "{string} is updated to start on {string}")]
async fn is_updated_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    updated_to_start_on(world, &name, &day, AT).await;
}

/// Updates the tournament `name` at `at` to start on `day`, and to finish then too where it
/// finished before.
///
/// # Panics
///
/// Where `at` is not a moment, where nothing says what `name` is to be, where `day` does not begin
/// with a year, or where the update cannot be appended, as `updated_to_start_on` says.
#[given(expr = "{string} is updated to start on {string} at {string}")]
async fn is_updated_to_start_on_at(
    world: &mut HeldTournaments,
    name: String,
    day: String,
    at: String,
) {
    updated_to_start_on(world, &name, &day, &at).await;
}

/// The tournament `name` updated at `at` to start on `day`, and to finish then too where it
/// finished before.
///
/// # Panics
///
/// As `HeldTournaments::updated` does: where `at` is not a moment, nothing says what `name` is to
/// be, `day` does not begin with a year, or the update cannot be appended.
async fn updated_to_start_on(world: &mut HeldTournaments, name: &str, day: &str, at: &str) {
    let starts = format!("{day}T00:00:00.000Z");
    world
        .updated(name, at, |to_be| {
            if to_be.finishes < starts {
                to_be.finishes.clone_from(&starts);
            }
            to_be.starts = starts;
        })
        .await;
}

/// Updates the tournament `name` to be played in the country `country`.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be played in the country {string}")]
async fn is_updated_to_be_played_in(world: &mut HeldTournaments, name: String, country: String) {
    world
        .updated(&name, AT, |to_be| to_be.country = country)
        .await;
}

/// Updates the tournament `name` to be for the sport `sport`.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be for the sport {string}")]
async fn is_updated_to_be_for(world: &mut HeldTournaments, name: String, sport: String) {
    world.updated(&name, AT, |to_be| to_be.sport = sport).await;
}

/// Updates the tournament `name` to be national, and not international.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be national")]
#[when(expr = "{string} is updated to be national")]
async fn is_updated_to_be_national(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (true, false);
        })
        .await;
}

/// Updates the tournament `name` to be international, and not national.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be international")]
#[when(expr = "{string} is updated to be international")]
async fn is_updated_to_be_international(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (false, true);
        })
        .await;
}

/// Everything it is to be but its website, which a tournament keeps as it was created, said again
/// as an update says it: what the scenario said it is to be since it was made.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be as it is to be")]
#[when(expr = "{string} is updated to be as it is to be")]
async fn is_updated_to_be_as_it_is_to_be(world: &mut HeldTournaments, name: String) {
    world.updated(&name, AT, |_| {}).await;
}

/// Updates the tournament `name` to be played by teams.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is played by teams")]
async fn is_played_by_teams(world: &mut HeldTournaments, name: String) {
    world.played_by_teams(&name).await;
}

impl HeldTournaments {
    /// The tournament `name` updated to be played by teams, which is where it can have a test.
    ///
    /// # Panics
    ///
    /// As `updated` does: where nothing says what `name` is to be, or the update cannot be
    /// appended.
    pub async fn played_by_teams(&mut self, name: &str) {
        self.updated(name, AT, |to_be| "Teams".clone_into(&mut to_be.format))
            .await;
    }
}

/// Archives the tournament `name`, as whoever created it.
///
/// # Panics
///
/// Where no tournament called `name` was created, where its first event names no account as its
/// creator, or where the event cannot be appended, as `HeldTournaments::append_to` says. Where
/// `HeldTournaments::creator_of` does, as it says.
#[given(expr = "{string} is archived")]
#[when(expr = "{string} is archived")]
async fn is_archived(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": world.creator_of(&name).value(), "occurredAt": AT});
    world.append_to(&name, "tournament-archived", &data).await;
}

/// Restores the tournament `name`, as whoever created it.
///
/// # Panics
///
/// Where no tournament called `name` was created, where its first event names no account as its
/// creator, or where the event cannot be appended, as `HeldTournaments::append_to` says. Where
/// `HeldTournaments::creator_of` does, as it says.
#[given(expr = "{string} is restored")]
#[when(expr = "{string} is restored")]
async fn is_restored(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": world.creator_of(&name).value(), "occurredAt": AT});
    world.append_to(&name, "tournament-restored", &data).await;
}

/// Every event of the one tournament the scenario made, from its first, as rebuilding would give
/// them.
///
/// # Panics
///
/// Where no tournament was made, or where the scenario's database cannot be made or the read models
/// do not take the events, as `HeldTournaments::project` says.
#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut HeldTournaments) {
    let (_, id, events) = world
        .made
        .first()
        .cloned()
        .expect("No tournament was made.");
    world.project(id.value().to_owned(), 1, events).await;
}

/// A row no event of the scenario's made, as one left by a fault or by an event since refused would
/// be, which is what a rebuild is run to be rid of.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the row.
#[given(expr = "a tournament is held that no event says")]
async fn held_that_no_event_says(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournaments
           (tournament_id, website, name, starts, finishes, address, country, sport, changed_at,
            created_at)
         values ($1, 'croquetscores.com', 'Said By Nothing', '2026-10-03', '2026-10-03',
                 '2026/ac/said-by-nothing', 'au', 'ac', now(), now())",
    )
    .bind(TournamentId::mint().value())
    .execute(&standing.database.pool())
    .await
    .expect("held");
}

/// Every tournament's stream handed over again to each read model the scenario keeps, after its
/// tables are emptied, in one transaction as a rebuild runs: the tournaments first, since what is
/// in a tournament and what a search finds are written against them. The streams are the events the
/// scenario made and nothing else, which is what is meant by the events alone, with a stream for
/// each competition handed over before them where the scenario says the competitions' come first,
/// and after them otherwise where the scenario wrote to one.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `HeldTournaments::standing` says. How the
/// rebuild went is kept rather than panicked on. Otherwise never in practice: only where
/// `competitions_streams` or `TournamentContents::rebuild_from_stream` does, and each says why it
/// does not.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut HeldTournaments) {
    let mut made: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .map(|(_, id, events)| (id.value().to_owned(), events.clone()))
        .collect();
    if world.competitions_first {
        let entered = competitions_streams(world);
        made.splice(0..0, entered);
    } else {
        made.extend(world.games.streams.iter().cloned());
    }
    let (keeping_contents, keeping_search) = (world.keeping_contents, world.keeping_search);
    let keeping_games = world.games.keeping;
    let keeping_parts = world.of_accounts.keeping;
    let keeping_addresses = world.keeping_addresses;
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let contents = Arc::clone(&standing.contents);
    let search = Arc::clone(&standing.search);
    let games = Arc::clone(&standing.games);
    let by_account = Arc::clone(&standing.by_account);
    let by_address = Arc::clone(&standing.by_address);
    let outcome = standing
        .unit_of_work
        .in_transaction(|| {
            // Its writes kept back and sent together, as a rebuild of the read models keeps
            // them (`read_models/rebuild.feature`).
            standing.unit_of_work.batching_writes(|| async {
                read_model.clear().await?;
                // Emptied before any stream is handed to anything, as a rebuild empties every read
                // model first: emptying the games forgets the standings noted to be made, which the
                // contents note as well.
                if keeping_games {
                    games.clear().await?;
                }
                for (stream, events) in &made {
                    read_model.rebuild_from_stream(stream, events).await?;
                }
                if keeping_contents {
                    contents.clear().await?;
                    for (stream, events) in &made {
                        contents.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_search {
                    search.clear().await?;
                    for (stream, events) in &made {
                        search.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_games {
                    for (stream, events) in &made {
                        games.rebuild_from_stream(stream, events).await?;
                    }
                }
                // What is left once every stream is handed over: the standings the contents and the
                // games each noted, made once by whichever is finished first.
                if keeping_contents {
                    contents.finish_rebuild().await?;
                }
                if keeping_games {
                    games.finish_rebuild().await?;
                }
                if keeping_parts {
                    by_account.clear().await?;
                    for (stream, events) in &made {
                        by_account.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_addresses {
                    by_address.clear().await?;
                    for (stream, events) in &made {
                        by_address.rebuild_from_stream(stream, events).await?;
                    }
                }
                Ok(())
            })
        })
        .await;
    world.rebuilt = Some(outcome.map_err(|failure| failure.to_string()));
}

#[given(expr = "the competitions' streams are to be rebuilt before the tournament's")]
fn competitions_first(world: &mut HeldTournaments) {
    world.competitions_first = true;
}

/// A stream of its own for each competition the scenario added, which is what a rebuild is handed
/// besides the tournaments' streams: the one the scenario wrote to, or one made here as a
/// competition has once a player is entered in it.
///
/// # Panics
///
/// Never in practice: the player entered is made of ids and a moment written as an event says them.
/// Nor where `Event::from_stored` does, and it says why it does not.
fn competitions_streams(world: &HeldTournaments) -> Vec<(String, Vec<Event>)> {
    world
        .competitions_made
        .iter()
        .map(|made| {
            if let Some(written) = world.games.streams.iter().find(|(id, _)| *id == made.id) {
                return written.clone();
            }
            let entered = json!({
                "createdBy": MANAGER,
                "occurredAt": AT,
                "playerId": format!("competition-player/{}", uuid::Uuid::new_v4()),
                "tournamentPlayerId": format!("tournament-player/{}", uuid::Uuid::new_v4()),
                "order": ORDER_STEP,
            });
            let event =
                Event::from_stored("competition-player-entered", &entered).expect("an event");
            (made.id.clone(), vec![event])
        })
        .collect()
}

/// Checks the last rebuild did not fail.
///
/// # Panics
///
/// Where nothing has been rebuilt, or where the rebuild failed.
#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut HeldTournaments) {
    assert_eq!(world.rebuilt, Some(Ok(())));
}

// Its competitions --------------------------------------------------------------------------------

/// Adds the block `name`, counting towards no world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "the block {string} is added to {string}")]
async fn the_block_is_added(world: &mut HeldTournaments, name: String, called: String) {
    world.block_added(&called, &name, false).await;
}

/// Adds the block `name`, counting towards the world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "{string} has a competition {string} that counts towards the world rankings")]
async fn has_a_competition_that_counts(world: &mut HeldTournaments, called: String, name: String) {
    world.block_added(&called, &name, true).await;
}

/// Adds the block `name`, counting towards no world rankings, to the tournament `called`.
///
/// # Panics
///
/// Where the scenario already has a competition called `name`, where no tournament called `called`
/// was created, or where the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(
    expr = "{string} has a competition {string} that does not count towards the world rankings"
)]
async fn has_a_competition_that_does_not_count(
    world: &mut HeldTournaments,
    called: String,
    name: String,
) {
    world.block_added(&called, &name, false).await;
}

/// Updates the block `name` of the tournament `called` to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `name` was added to `called` by a step of this file, or where the update
/// cannot be appended, as `HeldTournaments::block_updated` says.
#[given(
    expr = "the competition {string} of {string} is changed to count towards the world rankings"
)]
async fn changed_to_count(world: &mut HeldTournaments, name: String, called: String) {
    world
        .block_updated(&called, &name, |now| now["worldRankings"] = json!(true))
        .await;
}

/// Updates the block `name` of the tournament `called` not to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `name` was added to `called` by a step of this file, or where the update
/// cannot be appended, as `HeldTournaments::block_updated` says.
#[given(
    expr = "the competition {string} of {string} is changed not to count towards the world rankings"
)]
async fn changed_not_to_count(world: &mut HeldTournaments, name: String, called: String) {
    world
        .block_updated(&called, &name, |now| now["worldRankings"] = json!(false))
        .await;
}

impl HeldTournaments {
    /// Archived, a competition goes after the rest, as the tournament puts it, and is renamed
    /// `renamed` where it is given, as the tournament renames one whose name is to be used again.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, or the event cannot be appended,
    /// as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_archived(&mut self, called: &str, name: &str, renamed: Option<&str>) {
        let id = self.the_competition_made(name, called).id.clone();
        let order = self.next_competition_order(called);
        let mut data = json!({
            "createdBy": self.creator_of(called).value(),
            "occurredAt": AT,
            "competitionId": id,
            "order": order,
        });
        if let Some(renamed) = renamed {
            data["name"] = json!(renamed);
        }
        self.append_to(called, "tournament-competition-archived", &data)
            .await;
    }
}

/// Archives the competition `name` of the tournament `called`.
///
/// # Panics
///
/// Where no competition called `name` was added to `called`, where its creator cannot be found, or
/// where the event cannot be appended, as `HeldTournaments::competition_archived` says.
#[given(expr = "{string} has its competition {string} archived")]
async fn has_its_competition_archived(world: &mut HeldTournaments, called: String, name: String) {
    world.competition_archived(&called, &name, None).await;
}

impl HeldTournaments {
    /// The competition `name` of the tournament `called` restored, as the tournament restores one.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, or the event cannot be appended,
    /// as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_restored(&mut self, called: &str, name: &str) {
        let id = self.the_competition_made(name, called).id.clone();
        let data = json!({
            "createdBy": self.creator_of(called).value(),
            "occurredAt": AT,
            "competitionId": id,
        });
        self.append_to(called, "tournament-competition-restored", &data)
            .await;
    }
}

/// Restores the competition `name` of the tournament `called`.
///
/// # Panics
///
/// Where no competition called `name` was added to `called`, where its creator cannot be found, or
/// where the event cannot be appended, as `HeldTournaments::competition_restored` says.
#[given(expr = "{string} has its competition {string} restored")]
async fn has_its_competition_restored(world: &mut HeldTournaments, called: String, name: String) {
    world.competition_restored(&called, &name).await;
}

/// Each with the name of the tournament it is in, so a competition in none is not read back.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not answer the query.
#[when(expr = "the competitions are read back")]
async fn competitions_read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<(String, String, bool, bool)> = sqlx::query_as(
        "select c.competition_id, t.name, c.world_rankings, c.archived
           from competitions c
           join tournaments t using (tournament_id)
          order by c.competition_id",
    )
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    world.competitions_held = rows
        .into_iter()
        .map(
            |(id, tournament, world_rankings, archived)| HeldCompetition {
                id,
                tournament,
                world_rankings,
                archived,
            },
        )
        .collect();
}

/// Checks `count` competitions were read back.
///
/// # Panics
///
/// Where another number was read back.
#[then(regex = r"^(\d+) competitions? (?:is|are) found$")]
fn so_many_competitions_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(
        world.competitions_held.len(),
        count,
        "{:?}",
        world.competitions_held
    );
}

/// Checks the row of the competition `name` of `tournament` was last changed at `moment`.
///
/// # Panics
///
/// Where no competition called `name` was added to a tournament then called `tournament`, where
/// `moment` is not a moment, where the scenario's database cannot be made or reached or holds no
/// row of it, or where the row was last changed at another moment.
#[then(expr = "the competition {string} of {string} is held as last changed at {string}")]
async fn competition_held_last_changed_at(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    moment: String,
) {
    let id = world.the_competition_added(&name, &tournament).id.clone();
    let held = changed_at_held(world, "competitions", "competition_id", &id).await;
    assert_eq!(held, millis_of(&moment));
}

/// Checks the competition `name` is held as in the tournament `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as in another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as in {string}")]
fn competition_held_as_in(world: &mut HeldTournaments, name: String, tournament: String) {
    assert_eq!(world.held_competition(&name).tournament, tournament);
}

/// Checks the competition `name` is held as archived.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as archived")]
fn competition_held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.held_competition(&name).archived);
}

/// Checks the competition `name` is held as not archived.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as not archived")]
fn competition_held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.held_competition(&name).archived);
}

/// Checks the competition `name` is held as counting towards the world rankings.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as not counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as counting towards the world rankings")]
fn competition_held_as_counting(world: &mut HeldTournaments, name: String) {
    assert!(world.held_competition(&name).world_rankings);
}

/// Checks the competition `name` is held as not counting towards the world rankings.
///
/// # Panics
///
/// Where no competition called `name` was added, or it is not among those read back, or where it is
/// held as counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is held as not counting towards the world rankings")]
fn competition_held_as_not_counting(world: &mut HeldTournaments, name: String) {
    assert!(!world.held_competition(&name).world_rankings);
}

// What is held ------------------------------------------------------------------------------------

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    bool,
    Option<i64>,
    bool,
    bool,
    i64,
    i64,
);

/// The days as text, since a day is what is kept, and the moments in milliseconds.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not answer the query.
#[when(expr = "the tournaments are read back")]
async fn read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<Row> = sqlx::query_as(
        "select name, website, to_char(starts, 'YYYY-MM-DD'), to_char(finishes, 'YYYY-MM-DD'),
                address, country, region, sport, archived,
                round(extract(epoch from archived_at) * 1000)::bigint,
                national, international,
                round(extract(epoch from changed_at) * 1000)::bigint,
                round(extract(epoch from created_at) * 1000)::bigint
           from tournaments
          order by name",
    )
    .fetch_all(&mut standing.database.connect().await)
    .await
    .expect("a read");
    world.looked_for_a_list = false;
    world.held = rows
        .into_iter()
        .map(
            |(
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                archived_at,
                national,
                international,
                changed_at,
                created_at,
            )| HeldRow {
                name,
                website,
                starts,
                finishes,
                address,
                country,
                region,
                sport,
                archived,
                national,
                international,
                moments: Some(HeldMoments {
                    created_at,
                    archived_at,
                    changed_at,
                }),
            },
        )
        .collect();
}

/// Checks `count` tournaments were found, in the list last looked for or in the tables last read
/// back, whichever the scenario last did.
///
/// # Panics
///
/// Where another number was found.
#[then(regex = r"^(\d+) tournaments? (?:is|are) found$")]
fn so_many_are_found(world: &mut HeldTournaments, count: usize) {
    if world.looked_for_a_list {
        assert_eq!(world.listed.len(), count, "{:?}", world.listed);
    } else {
        assert_eq!(world.held.len(), count, "{:?}", world.held);
    }
}

/// Checks the tournament `name` was found, in the list last looked for or in the tables last read
/// back, whichever the scenario last did.
///
/// # Panics
///
/// Where it was not found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found")]
fn is_found(world: &mut HeldTournaments, name: String) {
    if world.looked_for_a_list {
        listed(world, &name);
    } else {
        world.held(&name);
    }
}

/// Checks the tournament `name` is neither among those last read back nor among those last found.
///
/// # Panics
///
/// Where it is among them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not found")]
fn is_not_found(world: &mut HeldTournaments, name: String) {
    let among = world.held.iter().map(|held| &held.name);
    let among_listed = world.listed.iter().map(|listed| &listed.name);
    assert!(
        among.chain(among_listed).all(|found| *found != name),
        "{name} is found: {:?} {:?}",
        world.held,
        world.listed
    );
}

/// Checks the tournament `name` is held as starting on `day`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as starting on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as starting on {string}")]
fn held_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).starts, day);
}

/// Checks the tournament `name` is held as finishing on `day`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as finishing on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as finishing on {string}")]
fn held_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(world.held(&name).finishes, day);
}

/// Checks the tournament `name` is held at `address`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held at another
/// address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held at the address {string}")]
fn held_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.held(&name).address, address);
}

/// Checks the tournament `name` is held as played in the country `country`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in
/// another country.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in the country {string}")]
fn held_in_the_country(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(world.held(&name).country, country);
}

/// Checks the tournament `name` is held as played in the region `region`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in
/// another region or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in the region {string}")]
fn held_in_the_region(world: &mut HeldTournaments, name: String, region: String) {
    assert_eq!(world.held(&name).region.as_deref(), Some(region.as_str()));
}

/// Holds the tournament `name` as played in the region `region`, written straight to the read
/// model, as the projection held a tournament before what its region's code is read as changed.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(expr = "{string} is held as played in the region {string}, as it was before the migration")]
async fn held_in_the_region_before_the_migration(
    world: &mut HeldTournaments,
    name: String,
    region: String,
) {
    let id = world
        .made
        .iter()
        .find(|(made, _, _)| *made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        );
    let standing = world.standing().await;
    sqlx::query("update tournaments set region = $2 where tournament_id = $1")
        .bind(id)
        .bind(region)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that moves Spain's provinces to their communities, as `migration_applied`
/// says.
///
/// # Panics
///
/// As `migration_applied` does.
#[when("the migration moving Spain's provinces to their communities is applied")]
async fn the_spanish_migration_is_applied(world: &mut HeldTournaments) {
    migration_applied(world, "-spanish-regions-as-communities.sql").await;
}

/// Applies the migration whose name ends with `ending`, alone, to the scenario's database. Its
/// database was made from every migration already, so this applies it again to what the scenario has
/// held since; it is found by the end of its name, so that it is still found when it is numbered
/// again to follow a migration that landed first.
///
/// # Panics
///
/// Where the migration cannot be found or read, or the database cannot be reached or does not take
/// it.
async fn migration_applied(world: &mut HeldTournaments, ending: &str) {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/crates/infrastructure/migrations");
    let file = std::fs::read_dir(&directory)
        .expect("the migrations")
        .map(|entry| entry.expect("a migration").path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(ending))
        })
        .unwrap_or_else(|| panic!("No migration's name ends with {ending}."));
    let sql = std::fs::read_to_string(&file).expect("the migration");
    let standing = world.standing().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&standing.database.pool())
        .await
        .expect("applied");
}

/// Holds nothing of when the tournament `name` was last played, written straight to the read model,
/// as a tournament was held before there was anywhere to keep it.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(expr = "nothing is held of when {string} was last played, as it was before the migration")]
async fn last_played_not_held_before_the_migration(world: &mut HeldTournaments, name: String) {
    let id = world
        .made
        .iter()
        .find(|(made, _, _)| *made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        );
    let standing = world.standing().await;
    sqlx::query("update tournaments set last_played_at = null where tournament_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that holds when each tournament was last played, as `migration_applied`
/// says.
///
/// # Panics
///
/// As `migration_applied` does.
#[when("the migration holding when each tournament was last played is applied")]
async fn the_last_played_migration_is_applied(world: &mut HeldTournaments) {
    migration_applied(world, "-tournaments-last-played-at.sql").await;
}

/// The id of the tournament the scenario calls `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
fn the_id_of(world: &HeldTournaments, name: &str) -> String {
    world
        .made
        .iter()
        .find(|(made, _, _)| made == name)
        .map_or_else(
            || panic!("No tournament called {name} was made."),
            |(_, id, _)| id.value().to_owned(),
        )
}

/// Keeps the events of the tournament `name`, and of each of its competitions, in the events
/// table, each at the version it was handed to the read models with. The read models here are
/// handed events without a store, and the migration counts what the store has kept.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the events.
#[given(expr = "the events of {string} are in the event store")]
async fn events_in_the_store(world: &mut HeldTournaments, name: String) {
    let id = the_id_of(world, &name);
    let mut streams: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .filter(|(made, _, _)| *made == name)
        .map(|(_, id, events)| (id.value().to_owned(), events.clone()))
        .collect();
    streams.extend(
        world
            .games
            .streams
            .iter()
            .filter(|(competition, _)| {
                world
                    .competitions_made
                    .iter()
                    .any(|made| made.id == *competition && made.tournament == name)
            })
            .cloned(),
    );
    assert!(
        streams.iter().any(|(stream, _)| *stream == id),
        "{name} has no stream."
    );
    let standing = world.standing().await;
    for (stream, events) in streams {
        for (version, event) in (1..).zip(&events) {
            sqlx::query(
                "insert into events (stream_id, version, name, data) values ($1, $2, $3, $4)",
            )
            .bind(&stream)
            .bind::<i32>(version)
            .bind(event.name())
            .bind(event.data())
            .execute(&standing.database.pool())
            .await
            .expect("kept");
        }
    }
}

/// Holds nothing of how many events were kept of the tournament `name` or of any of its
/// competitions, written straight to the read model, as they were held before there was anywhere
/// to keep it.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the database cannot be reached or does not
/// take the change.
#[given(
    expr = "nothing is held of how many events were kept of {string}, as it was before the migration"
)]
async fn versions_not_held_before_the_migration(world: &mut HeldTournaments, name: String) {
    let id = the_id_of(world, &name);
    let standing = world.standing().await;
    sqlx::query("update tournaments set version = 0 where tournament_id = $1")
        .bind(&id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
    sqlx::query("update competitions set version = 0 where tournament_id = $1")
        .bind(&id)
        .execute(&standing.database.pool())
        .await
        .expect("held");
}

/// Applies the migration that holds how many events were kept of each tournament and competition,
/// as `migration_applied` says.
///
/// # Panics
///
/// As `migration_applied` does.
#[when("the migration holding how many events were kept of each tournament is applied")]
async fn the_version_migration_is_applied(world: &mut HeldTournaments) {
    migration_applied(world, "-tournaments-version.sql").await;
}

// The fingerprint of each tournament on croquetscores.com, by its id.
async fn fingerprints(world: &mut HeldTournaments) -> HashMap<String, String> {
    let website = Website::from_str("croquetscores.com").expect("a website");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    standing
        .unit_of_work
        .in_transaction(|| async { by_website.fingerprints_of(website).await })
        .await
        .expect("asked")
        .into_iter()
        .map(|each| (each.id, each.fingerprint))
        .collect()
}

/// Asks for the fingerprints, and keeps them for those asked for next to be compared with.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or asking for them fails.
#[given(expr = "the fingerprints of the tournaments have been asked for")]
async fn fingerprints_have_been_asked_for(world: &mut HeldTournaments) {
    world.fingerprints_before = Some(fingerprints(world).await);
}

/// Asks for the fingerprints.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or asking for them fails.
#[when(expr = "the fingerprints of the tournaments are asked for")]
async fn fingerprints_are_asked_for(world: &mut HeldTournaments) {
    world.fingerprints = Some(fingerprints(world).await);
}

// The fingerprint of the tournament `name` as it was first asked for, and as it was last.
fn before_and_now(world: &HeldTournaments, name: &str) -> (String, String) {
    let id = the_id_of(world, name);
    let of = |answered: &Option<HashMap<String, String>>, when: &str| {
        answered
            .as_ref()
            .unwrap_or_else(|| panic!("The fingerprints were not asked for {when}."))
            .get(&id)
            .unwrap_or_else(|| panic!("{name} was given no fingerprint {when}."))
            .clone()
    };
    (
        of(&world.fingerprints_before, "before"),
        of(&world.fingerprints, "last"),
    )
}

/// Checks the tournament `name` was given the same fingerprint last as it was before.
///
/// # Panics
///
/// Where the fingerprints were not asked for both times, `name` was not given one either time, or
/// the two differ.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} is as it was")]
fn fingerprint_as_it_was(world: &mut HeldTournaments, name: String) {
    let (before, now) = before_and_now(world, &name);
    assert_eq!(before, now, "The fingerprint of {name} has changed.");
}

/// Checks the tournament `name` was given a different fingerprint last from the one it was given
/// before.
///
/// # Panics
///
/// Where the fingerprints were not asked for both times, `name` was not given one either time, or
/// the two are the same.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} has changed")]
fn fingerprint_changed(world: &mut HeldTournaments, name: String) {
    let (before, now) = before_and_now(world, &name);
    assert_ne!(before, now, "The fingerprint of {name} is as it was.");
}

/// Checks the tournament `name` is held as played in no region.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as played in a
/// region.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as played in no region")]
fn held_in_no_region(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).region, None);
}

/// Checks the tournament `name` is held as for the sport `sport`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as for another
/// sport.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as for the sport {string}")]
fn held_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(world.held(&name).sport, sport);
}

/// Checks the tournament `name` is held as on the website `website`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no website, or where it is held as on another website.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as on the website {string}")]
fn held_on_the_website(world: &mut HeldTournaments, name: String, website: String) {
    let held = world.held(&name);
    // A list says nothing of a tournament's website, only the one it was asked of.
    assert!(held.moments.is_some(), "A list says no website of {name}.");
    assert_eq!(held.website, website);
}

/// What is held of a tournament, as the tables were last read back, or as the list last looked for
/// found it, whichever the scenario last did.
///
/// # Panics
///
/// Where the tournament `name` is not among those last read back or last found, as
/// `HeldTournaments::held` and `listed` say.
fn held_or_listed<T>(
    world: &HeldTournaments,
    name: &str,
    of_row: impl Fn(&HeldRow) -> T,
    of_found: impl Fn(&TournamentOfWebsite) -> T,
) -> T {
    if world.looked_for_a_list {
        of_found(listed(world, name))
    } else {
        of_row(world.held(name))
    }
}

/// Checks the tournament `name` is held as national.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// not national.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as national")]
fn held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(held_or_listed(
        world,
        &name,
        |row| row.national,
        |found| found.national
    ));
}

/// Checks the tournament `name` is held as not national.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// national.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not held as national")]
fn not_held_as_national(world: &mut HeldTournaments, name: String) {
    assert!(!held_or_listed(
        world,
        &name,
        |row| row.national,
        |found| found.national
    ));
}

/// Checks the tournament `name` is held as international.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// not international.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as international")]
fn held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(held_or_listed(
        world,
        &name,
        |row| row.international,
        |found| found.international
    ));
}

/// Checks the tournament `name` is held as not international.
///
/// # Panics
///
/// Where `name` is not among the tournaments last read back or last found, or where it is held as
/// international.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not held as international")]
fn not_held_as_international(world: &mut HeldTournaments, name: String) {
    assert!(!held_or_listed(
        world,
        &name,
        |row| row.international,
        |found| found.international
    ));
}

/// Checks the tournament `name` is held as archived.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived")]
fn held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.held(&name).archived);
}

/// Checks the tournament `name` is held as not archived.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, or where it is held as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as not archived")]
fn held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.held(&name).archived);
}

/// Checks the tournament `name` is held as archived at `moment`.
///
/// # Panics
///
/// Where `moment` is not a moment, where no tournament called `name` is among those read back,
/// where it was held by a list, which says no moments, or where it is held as archived at another
/// moment or at none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived at {string}")]
fn held_archived_at(world: &mut HeldTournaments, name: String, moment: String) {
    let at = ReadOnlyDate::from_str(&moment.replace('Z', ".000Z")).expect("a moment");
    assert_eq!(
        world.held(&name).moments().archived_at,
        Some(at.to_millis())
    );
}

/// Checks the tournament `name` is held as created at `moment`.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, or where it is held as created at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as created at {string}")]
fn held_created_at(world: &mut HeldTournaments, name: String, moment: String) {
    assert_eq!(world.held(&name).moments().created_at, millis_of(&moment));
}

/// Checks the tournament `name` is held as created no later than the database's now.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, where the scenario's database cannot be reached, or where it is held as created
/// later than now.
#[then(expr = "the tournament {string} is held as created no later than now")]
async fn held_created_by_now(world: &mut HeldTournaments, name: String) {
    let at = world.held(&name).moments().created_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at <= now, "{at}");
}

/// Checks the tournament `name` is held as archived at no moment.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, or where it is held as archived at a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is held as archived at no moment")]
fn held_archived_at_no_moment(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held(&name).moments().archived_at, None);
}

/// Read from the table, since the read models of a website's tournaments answer no question about
/// when a row changed, and a competition's and a game's are read the same way.
///
/// # Panics
///
/// Where no tournament called `name` was created, where `moment` is not a moment, where the
/// scenario's database cannot be made or reached or holds no row of it, or where the row was last
/// changed at another moment.
#[then(expr = "the tournament {string} is held as last changed at {string}")]
async fn held_last_changed_at(world: &mut HeldTournaments, name: String, moment: String) {
    let (_, id, _) = world
        .made
        .iter()
        .find(|(each, _, _)| *each == name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    let id = id.value().to_owned();
    let held = changed_at_held(world, "tournaments", "tournament_id", &id).await;
    assert_eq!(held, millis_of(&moment));
}

/// A moment as a scenario writes it, to the second or to the millisecond, in milliseconds.
///
/// # Panics
///
/// Where `moment` is not a moment.
pub fn millis_of(moment: &str) -> i64 {
    let written = if moment.contains('.') {
        moment.to_owned()
    } else {
        moment.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_str(&written)
        .expect("a moment")
        .to_millis()
}

/// When the row of `table` whose `column` is `id` last changed, in milliseconds.
///
/// # Panics
///
/// Where the database cannot be reached, or `table` holds no row whose `column` is `id`.
pub async fn changed_at_held(
    world: &mut HeldTournaments,
    table: &str,
    column: &str,
    id: &str,
) -> i64 {
    let standing = world.standing().await;
    let held: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select round(extract(epoch from changed_at) * 1000)::bigint
           from {table} where {column} = $1"
    )))
    .bind(id)
    .fetch_optional(&mut standing.database.connect().await)
    .await
    .expect("a read");
    held.unwrap_or_else(|| panic!("Nothing of {id} is held in {table}."))
}

/// Checks the tournament `name` is held as last changed no later than the database's now.
///
/// # Panics
///
/// Where no tournament called `name` is among those read back, where it was held by a list, which
/// says no moments, where the scenario's database cannot be made or reached, or where it was last
/// changed later than now.
#[then(expr = "the tournament {string} is held as last changed no later than now")]
async fn held_last_changed_by_now(world: &mut HeldTournaments, name: String) {
    let at = world.held(&name).moments().changed_at;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at <= now, "{at}");
}

// What is asked across the websites ---------------------------------------------------------------

/// Looks for the tournaments of every website, with their sports.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or where looking for them fails.
#[when(expr = "the tournaments of every website are looked for")]
async fn every_website_looked_for(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async { by_website.with_sports().await })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// The tournament `name` as the list last looked for found it.
///
/// # Panics
///
/// Where `name` is not among what was found.
fn listed<'a>(world: &'a HeldTournaments, name: &str) -> &'a TournamentOfWebsite {
    world
        .listed
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} is not found: {:?}", world.listed))
}

/// Checks the tournament `name` was found for the sport `sport`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found for another sport.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found for the sport {string}")]
fn found_for_the_sport(world: &mut HeldTournaments, name: String, sport: String) {
    assert_eq!(listed(world, &name).sport, sport);
}

/// Checks the list last looked for found nothing.
///
/// # Panics
///
/// Where it found a tournament.
#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut HeldTournaments) {
    assert!(world.listed.is_empty(), "{:?}", world.listed);
}

/// In the order it was found in, whichever was last looked for: a list of tournaments, or the rows
/// an account's list held.
///
/// # Panics
///
/// Where there is no tournament found in that place, or where it is another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) tournament found is "(.*)"$"#)]
fn the_place_found_is(world: &mut HeldTournaments, place: String, name: String) {
    let at = usize::from(place == "second");
    let found: Vec<&str> = if world.looked_for_a_list {
        world
            .listed
            .iter()
            .map(|found| found.name.as_str())
            .collect()
    } else {
        world.held.iter().map(|held| held.name.as_str()).collect()
    };
    assert_eq!(found.get(at), Some(&name.as_str()), "{found:?}");
}

// A website's tournaments starting -----------------------------------------------------------------

#[given(expr = "a filter of the country {string}")]
fn a_filter_of_the_country(world: &mut HeldTournaments, country: String) {
    world.filter_chosen.country = Some(country);
}

#[given(expr = "a filter of the region {string}")]
fn a_filter_of_the_region(world: &mut HeldTournaments, region: String) {
    world.filter_chosen.region = Some(region);
}

#[given(expr = "a filter of the sport {string}")]
fn a_filter_of_the_sport(world: &mut HeldTournaments, sport: String) {
    world.filter_chosen.sport = Some(sport);
}

/// Those of `website` starting from `first` to `last`, narrowed by the filter the scenario chose,
/// made as the application makes it.
///
/// # Panics
///
/// Where `website` is not a website, the filter the scenario chose is refused, the database cannot
/// be reached, or the read model fails to look.
async fn starting_looked_for(world: &mut HeldTournaments, website: &str, first: &str, last: &str) {
    let website = Website::from_str(website).expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async {
            by_website
                .starting_between(website, first, last, &filter)
                .await
        })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Looks for the tournaments of croquetscores.com starting from `first` to `last`, narrowed by the
/// filter the scenario chose.
///
/// # Panics
///
/// Where the filter the scenario chose is refused, where the scenario's database cannot be made, or
/// where looking for them fails, as `starting_looked_for` says.
#[when(expr = "the tournaments starting from {string} to {string} are looked for")]
async fn starting_from_looked_for(world: &mut HeldTournaments, first: String, last: String) {
    starting_looked_for(world, "croquetscores.com", &first, &last).await;
}

/// Looks for the tournaments of `website` starting from `first` to `last`, narrowed by the filter
/// the scenario chose.
///
/// # Panics
///
/// Where `website` is not a website, where the filter the scenario chose is refused, where the
/// scenario's database cannot be made, or where looking for them fails, as `starting_looked_for`
/// says.
#[when(expr = "the tournaments starting on {string} from {string} to {string} are looked for")]
async fn starting_on_looked_for(
    world: &mut HeldTournaments,
    website: String,
    first: String,
    last: String,
) {
    starting_looked_for(world, &website, &first, &last).await;
}

/// Looks for the tournaments of croquetscores.com under way or starting from `first` to `last`,
/// started from `started_from`, narrowed by the filter the scenario chose.
///
/// # Panics
///
/// Where the filter the scenario chose is refused, where the scenario's database cannot be made, or
/// where looking for them fails.
#[when(
    expr = "the tournaments under way or starting from {string} to {string}, started from {string}, are looked for"
)]
async fn underway_or_starting_looked_for(
    world: &mut HeldTournaments,
    first: String,
    last: String,
    started_from: String,
) {
    let website = Website::from_str("croquetscores.com").expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let listed = standing
        .unit_of_work
        .in_transaction(|| async {
            by_website
                .underway_or_starting_between(website, &first, &last, &started_from, &filter)
                .await
        })
        .await
        .expect("looked for");
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Those with a game changed at `since` or after, narrowed by the filter the scenario chose, made
/// as the application makes it: of the website the scenario last named, and of croquetscores.com
/// where it has named none.
///
/// # Panics
///
/// Where the website named is not a website, the filter the scenario chose is refused, `since` is
/// not a moment, the database cannot be reached, or the read model fails to look.
async fn played_since(world: &mut HeldTournaments, since: i64) -> Vec<TournamentOfWebsite> {
    let website = world.played_on.as_deref().unwrap_or("croquetscores.com");
    let website = Website::from_str(website).expect("a website");
    let filter = filter_for(website, &world.filter_chosen, "NoSuchCountry").expect("a filter");
    let since = ReadOnlyDate::from_millis(since).expect("a moment");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    standing
        .unit_of_work
        .in_transaction(|| async { by_website.played_since(website, since, &filter).await })
        .await
        .expect("looked for")
}

/// Looks for the tournaments with a game changed at `since` or after.
///
/// # Panics
///
/// Where `since` is not a moment, where the website last named is not a website, where the filter
/// the scenario chose is refused, where the scenario's database cannot be made, or where looking
/// for them fails, as `played_since` says.
#[when(expr = "the tournaments played since {string} are looked for")]
async fn played_since_looked_for(world: &mut HeldTournaments, since: String) {
    let listed = played_since(world, millis_of(&since)).await;
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Looks for the tournaments of `website` with a game changed at `since` or after.
///
/// # Panics
///
/// Where `since` is not a moment, where `website` is not a website, where the filter the scenario
/// chose is refused, where the scenario's database cannot be made, or where looking for them fails,
/// as `played_since` says.
#[when(expr = "the tournaments played on {string} since {string} are looked for")]
async fn played_on_since_looked_for(world: &mut HeldTournaments, website: String, since: String) {
    world.played_on = Some(website);
    let listed = played_since(world, millis_of(&since)).await;
    world.looked_for_a_list = true;
    world.listed = listed;
}

/// Found among those played since the moment, and not among those played since a millisecond after
/// it, which is what being last played then is: the list answers which were played since a moment,
/// and says nothing of when each was.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, where `moment` is not a moment, where
/// looking for those played since then fails as `played_since` says, or where the tournament was
/// not played since `moment` or was played after it.
#[then(expr = "{string} is held as last played at {string}")]
async fn held_as_last_played_at(world: &mut HeldTournaments, name: String, moment: String) {
    listed(world, &name);
    let at = millis_of(&moment);
    let since_then = played_since(world, at).await;
    assert!(
        since_then.iter().any(|found| found.name == name),
        "{name} was not played since {moment}: {since_then:?}"
    );
    let since_after = played_since(world, at + 1).await;
    assert!(
        since_after.iter().all(|found| found.name != name),
        "{name} was played after {moment}: {since_after:?}"
    );
}

/// Checks the tournament `name` was found as starting on `day`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as starting on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as starting on {string}")]
fn found_as_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).starts, day);
}

/// Checks the tournament `name` was found as finishing on `day`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as finishing on
/// another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as finishing on {string}")]
fn found_as_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    assert_eq!(listed(world, &name).finishes, day);
}

/// Checks the tournament `name` was found as played in the country `country`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found as played in another
/// country.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found as played in the country {string}")]
fn found_as_played_in(world: &mut HeldTournaments, name: String, country: String) {
    assert_eq!(listed(world, &name).country, country);
}

/// Checks the tournament `name` was found at `address`.
///
/// # Panics
///
/// Where `name` is not among the tournaments last found, or where it was found at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is found at the address {string}")]
fn found_at_the_address(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(listed(world, &name).address, address);
}

// A website's years ------------------------------------------------------------------------------

/// The years of a website, of one sport where the scenario says, asked as the application asks.
///
/// # Panics
///
/// Where `website` is not a website, `sport` is not a sport, the database cannot be reached, or the
/// read model fails to look.
async fn years_looked_for(world: &mut HeldTournaments, website: &str, sport: Option<&str>) {
    let website = Website::from_str(website).expect("a website");
    let sport = sport.map(|code| Sport::from_str(code).expect("a sport"));
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    let years = standing
        .unit_of_work
        .in_transaction(|| async { by_website.years_of(website, sport).await })
        .await
        .expect("looked for");
    world.years = years;
}

/// Looks for the years of the website `website`.
///
/// # Panics
///
/// Where `website` is not a website, where the scenario's database cannot be made, or where looking
/// for them fails, as `years_looked_for` says.
#[when(expr = "the years of {string} are looked for")]
async fn years_of_looked_for(world: &mut HeldTournaments, website: String) {
    years_looked_for(world, &website, None).await;
}

/// Looks for the years of the website `website` for the sport `sport`.
///
/// # Panics
///
/// Where `website` is not a website, where `sport` is not a sport, where the scenario's database
/// cannot be made, or where looking for them fails, as `years_looked_for` says.
#[when(expr = "the years of {string} for the sport {string} are looked for")]
async fn years_of_the_sport_looked_for(
    world: &mut HeldTournaments,
    website: String,
    sport: String,
) {
    years_looked_for(world, &website, Some(&sport)).await;
}

/// Checks the year found in the first or second place is `year`.
///
/// # Panics
///
/// Where there is no year found in that place, or where it is another year.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the (first|second) year is (\d+)$")]
fn the_place_year_is(world: &mut HeldTournaments, place: String, year: i32) {
    let at = usize::from(place == "second");
    assert_eq!(world.years.get(at), Some(&year), "{:?}", world.years);
}

/// Checks `count` years were found.
///
/// # Panics
///
/// Where another number was found.
#[then(regex = r"^(\d+) years? (?:is|are) found$")]
fn so_many_years_found(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.years.len(), count, "{:?}", world.years);
}

/// Checks no year was found.
///
/// # Panics
///
/// Where a year was found.
#[then(expr = "no year is found")]
fn no_year_is_found(world: &mut HeldTournaments) {
    assert!(world.years.is_empty(), "{:?}", world.years);
}
