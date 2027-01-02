//! The world of the tournaments the read models hold, and its steps: a tournament's events made as
//! a feature says it is to be, projected into the read model on a database of the scenario's own,
//! each append in a request of its own, as the projecting store makes one; and what the tables hold
//! read back. Its competitions are added and changed the same way, and the read models the scenario
//! keeps are made again from the events it made. Who has a part in each is kept too where a
//! scenario stands that read model up, with its steps in
//! `support/read_models/parts_in_tournaments.rs`. Included by the steps of the features about the
//! tournaments read models.
#[path = "../../../domain/support/lookup.rs"]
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

// What the world keeps and how it gives the read models their events, each kept apart from the
// world itself so that it can be read alone.
#[path = "held_tournaments/appending.rs"]
mod appending;
#[path = "held_tournaments/competitions_made.rs"]
mod competitions_made;
#[path = "held_tournaments/kept_by_others.rs"]
mod kept_by_others;
#[path = "held_tournaments/made_and_held.rs"]
mod made_and_held;

pub use kept_by_others::{
    AddedEmailed, Changing, InTournaments, KeptGames, KeptPeople, OfAccounts, OfPages, PersonKept,
    TableRead, TeamMade, TeamPlayerMade,
};
use made_and_held::HeldCompetition;
pub use made_and_held::{CompetitionMade, HeldMoments, HeldRow, ToBe};

use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages;
use croquetscores_infrastructure::read_models::tournaments::Tournaments;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use cucumber::{World, given};
use serde_json::Value;

use crate::database::ScenarioDatabase;

/// What the tournaments are asked of, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    pub unit_of_work: Arc<UnitOfWork>,
    pub read_model: Arc<Tournaments>,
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
    /// has a world of its own (`support/read_models/by_address.rs`).
    pub keeping_addresses: bool,
    /// What each player the scenario names is to be when they are added, as an event says it. Read
    /// only by the steps of what is in a tournament, in `support/read_models/kept_contents.rs`, as
    /// are the two below.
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
    pub people: KeptPeople,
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
}
impl HeldTournaments {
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
