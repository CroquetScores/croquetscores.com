//! The parts of the application's tournaments, each registered with the mediator in a run of its
//! own, over what they are stood up over.

// Each part registered in a module of its own.
#[path = "tournament_parts/games_and_pages.rs"]
mod games_and_pages;
#[path = "tournament_parts/notes_and_scorers.rs"]
mod notes_and_scorers;
#[path = "tournament_parts/public.rs"]
mod public;
#[path = "tournament_parts/roles_and_lists.rs"]
mod roles_and_lists;
#[path = "tournament_parts/tournament_and_entries.rs"]
mod tournament_and_entries;
#[path = "tournament_parts/validators.rs"]
mod validators;

pub(super) use games_and_pages::{register_competition_pages, register_games};
pub(super) use notes_and_scorers::{
    register_notes_and_commentaries, register_scorers_and_representing,
};
pub(super) use public::{register_public_competitions, register_public_rankings_and_moves};
pub(super) use roles_and_lists::{
    register_roles_and_events, register_tournament_lists, register_website_lists,
};
pub(super) use tournament_and_entries::{register_competition_entries, register_tournament_parts};
pub(super) use validators::{register_competition_validators, register_tournament_validators};

use std::sync::Arc;

use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentsWith;
use croquetscores_application::ports::tournaments::games::Games;
use croquetscores_application::projecting_event_store::ProjectingEventStore;

use crate::kept_accounts::Store;

use super::PostgresAccounts;
use super::wrapped::{HeldAtOnce, NotesHeldAtOnce, WatchedAddress};

/// What the application's tournaments are stood up over, handed to each part of standing them up.
pub(super) struct TournamentParts<'a> {
    pub(super) postgres: &'a PostgresAccounts,
    pub(super) with: &'a TournamentsWith<Arc<ProjectingEventStore<Store>>>,
    pub(super) games: &'a Arc<dyn Games>,
    pub(super) listed: &'a Arc<HeldAtOnce>,
    pub(super) headings: &'a Arc<NotesHeldAtOnce>,
    pub(super) watched: &'a Arc<WatchedAddress>,
}
