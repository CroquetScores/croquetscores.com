//! The steps of what the public pages of a tournament are told of it, over the world of the
//! tournaments the read models hold, in `support/read_models/held_tournaments.rs`: the tournament
//! as every page shows it, the teams its pages name, the names of its players as a standing names
//! them, its competitions in use, and a competition and its players as its own page asks for them,
//! each asked as a page asks it.
//! Included by the steps of the feature about what the pages show.

// The steps, a module for each part of a tournament the pages show.
#[path = "of_pages/a_competition.rs"]
mod a_competition;
#[path = "of_pages/competition_players.rs"]
mod competition_players;
#[path = "of_pages/in_use.rs"]
mod in_use;
#[path = "of_pages/its_people.rs"]
mod its_people;
#[path = "of_pages/the_tournament.rs"]
mod the_tournament;

use std::sync::Arc;

use croquetscores_application::operations::tournaments::public_pages::tournament_pages::{
    CompetitionInUse, TeamOfTournamentPage, TournamentOfPage, TournamentPages as _,
};
use cucumber::given;

use crate::held_tournaments::HeldTournaments;

impl HeldTournaments {
    /// Reads back the page of the tournament whose id is written `id`, for the steps after to
    /// look at.
    ///
    /// # Panics
    ///
    /// Where the page cannot be read, or where the database cannot be made, as
    /// `HeldTournaments::standing` says.
    async fn page_read_back(&mut self, id: &str) {
        let standing = self.standing().await;
        let pages = Arc::clone(&standing.pages);
        let page = standing
            .unit_of_work
            .in_transaction(|| async { pages.tournament(id).await })
            .await
            .expect("read back");
        self.of_pages.page = page.into();
    }

    /// The page that was read back.
    ///
    /// # Panics
    ///
    /// Where no page was asked for, or none was read.
    fn the_page(&self) -> &TournamentOfPage {
        self.of_pages
            .page
            .expect_found("No page was asked for.", "No page was read.")
    }

    /// The team called `name`, as the pages read it.
    ///
    /// # Panics
    ///
    /// Where no team called `name` was read, or as `HeldTournaments::people_read` does: nobody was
    /// asked for, or reading them failed.
    fn team_of_the_pages(&self, name: &str) -> &TeamOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The competitions found in use.
    ///
    /// # Panics
    ///
    /// Where no competitions in use were asked for.
    fn in_use(&self) -> &[CompetitionInUse] {
        self.of_pages
            .in_use
            .as_deref()
            .expect("No competitions in use were asked for.")
    }

    /// What the scenario calls the competition whose id is written `id`.
    fn competition_called(&self, id: &str) -> String {
        self.competitions_made
            .iter()
            .find(|made| made.id == id)
            .map_or_else(|| id.to_owned(), |made| made.name.clone())
    }

    /// The competition the scenario calls `name`, among those found in use.
    ///
    /// # Panics
    ///
    /// Where no competitions in use were asked for, or `name` is not among them.
    fn the_competition_in_use(&self, name: &str) -> CompetitionInUse {
        self.in_use()
            .iter()
            .find(|each| self.competition_called(&each.id) == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name} is not in use."))
    }
}

// What is in the tournament, and the games of its competitions, are kept too, since the pages ask
// them together.
/// Keeps the tournament pages read model, standing it up with the others.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `HeldTournaments::standing` says.
#[given(expr = "the tournament pages read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.games.keeping = true;
    world.standing().await;
}

// What a tournament is to be, and what is done to it ----------------------------------------------

// The tournament as every page shows it
// ------------------------------------------------------------

// Its people, as the pages name them
// ----------------------------------------------------------------

// The names of its players ----------------------------------------------------------------------

// Its competitions in use
// ---------------------------------------------------------------------------

// A competition as its own page asks for it
// ---------------------------------------------------------

// The players of a competition, as its page names them
// ----------------------------------------------
