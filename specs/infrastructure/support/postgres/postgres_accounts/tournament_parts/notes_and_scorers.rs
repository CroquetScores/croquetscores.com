//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: manager notes
//! and commentaries, scorers, and what players represent.

use super::super::PostgresAccounts;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::commentaries::add_comment::AddCommentHandler;
use croquetscores_application::operations::commentaries::delete_comment::DeleteCommentHandler;
use croquetscores_application::operations::commentaries::edit_comment::EditCommentHandler;
use croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::ChangeCommentaryTitleHandler;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentaryHandler;
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNoteHandler;
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNoteHandler;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::EditManagerNoteHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteToEditHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_notes_of_tournament::ManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::scorers_of_tournament::ScorersOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingMatchingHandler;
use croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::TeamsOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::tournament_to_change::{
    TournamentToChangeByIdHandler, TournamentToChangeHandler,
};
use std::sync::Arc;

use super::TournamentParts;

/// Registers, for the application's tournaments, manager notes and commentaries added, edited and
/// deleted, and what is read to change a tournament, a note or a team.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_notes_and_commentaries(
    mediator: &mut Mediator,
    parts: &TournamentParts<'_>,
) {
    mediator
        .handle_command(AddManagerNoteHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::manager_notes(parts.postgres.projecting()),
            Arc::clone(parts.headings) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(DeleteManagerNoteHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::manager_notes(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(EditManagerNoteHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::manager_notes(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(StartCommentaryHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::commentaries(parts.postgres.projecting()),
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(AddCommentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::commentaries(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(DeleteCommentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::commentaries(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(EditCommentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::commentaries(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(ChangeCommentaryTitleHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::commentaries(parts.postgres.projecting()),
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentToChangeHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentToChangeByIdHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(ManagerNoteToEditHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::manager_notes(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_query(ManagerNotesOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.headings) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(TeamsOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, a tournament's scorers, and what players
/// represent.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_scorers_and_representing(
    mediator: &mut Mediator,
    parts: &TournamentParts<'_>,
) {
    mediator
        .handle_query(ScorersOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    // What players represent is found among every tournament's players, as the search keeps them.
    mediator
        .handle_query(RepresentingMatchingHandler::new(Arc::clone(
            &parts.postgres.kept.search_by_website,
        ) as _))
        .expect("registered");
}
