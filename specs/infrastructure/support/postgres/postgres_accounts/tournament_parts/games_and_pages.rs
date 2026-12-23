//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: the games of
//! a test and of a competition, and a tournament's competitions and players as pages.

use std::sync::Arc;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::add_game::AddGameHandler;
use croquetscores_application::operations::competitions::archive_game::ArchiveGameHandler;
use croquetscores_application::operations::competitions::correct_game::CorrectGameHandler;
use croquetscores_application::operations::competitions::move_game::MoveGameHandler;
use croquetscores_application::operations::competitions::players_of_test::PlayersOfTestHandler;
use croquetscores_application::operations::competitions::restore_game::RestoreGameHandler;
use croquetscores_application::operations::competitions::reverse_game_withdrawal::ReverseGameWithdrawalHandler;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGameHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::AddLosersKnockoutHandler;
use croquetscores_application::operations::tournaments::public_pages::competition_page::CompetitionPageHandler;
use croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::CompetitionsOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_teams::players_of_team::PlayersOfTeamHandler;
use croquetscores_application::operations::tournaments::its_players::players_of_tournament::PlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::PublicBlockOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentaries_of_tournament::PublicCommentariesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::PublicCommentaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_note_of_tournament::PublicManagerNoteOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_notes_of_tournament::PublicManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::team_page::TeamPageHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::UpdateKnockoutHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_test::UpdateTestHandler;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages;
use super::super::PostgresAccounts;

use super::TournamentParts;

/// Registers, for the application's tournaments, the players of a test, the games of a competition,
/// and knockouts and tests changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_games(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(PlayersOfTestHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(CorrectGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(WithdrawGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(ReverseGameWithdrawalHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(MoveGameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(AddLosersKnockoutHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateKnockoutHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateTestHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_query(CompetitionsOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, a tournament's competitions and players as pages,
/// and the public commentaries and manager notes.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_competition_pages(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(CompetitionPageHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_query(PlayersOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_query(PlayersOfTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_query(TeamPageHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(PublicBlockOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.competition_games) as _,
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicCommentariesOfTournamentHandler::new(
            Arc::clone(&parts.postgres.kept.names) as _,
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicCommentaryOfTournamentHandler::new(
            Arc::clone(&parts.postgres.kept.names) as _,
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicManagerNoteOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicManagerNotesOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
}
