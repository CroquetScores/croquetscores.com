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

// The steps of each part of what the world is asked, kept apart so that each can be read alone.
#[path = "held_tournaments/across_websites.rs"]
mod across_websites;
#[path = "held_tournaments/competitions.rs"]
mod competitions;
#[path = "held_tournaments/done_to_it.rs"]
mod done_to_it;
#[path = "held_tournaments/fingerprints.rs"]
mod fingerprints;
#[path = "held_tournaments/held.rs"]
mod held;
#[path = "held_tournaments/migrations.rs"]
mod migrations;
#[path = "held_tournaments/starting.rs"]
mod starting;
#[path = "held_tournaments/to_be.rs"]
mod to_be;
#[path = "held_tournaments/years.rs"]
mod years;

pub use held::{changed_at_held, millis_of};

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
    FilterChosen, TournamentOfWebsite,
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
use cucumber::{World, given};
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
