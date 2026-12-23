//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: the
//! tournament itself, its players and teams, and the entries of its competitions.

use super::super::PostgresAccounts;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForwardHandler;
use croquetscores_application::operations::competitions::enter_player::EnterPlayerHandler;
use croquetscores_application::operations::competitions::enter_players::EnterPlayersHandler;
use croquetscores_application::operations::competitions::games_of_competition::GamesOfCompetitionHandler;
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayerHandler;
use croquetscores_application::operations::competitions::players_of_competition::PlayersOfCompetitionHandler;
use croquetscores_application::operations::competitions::remove_player::RemovePlayerHandler;
use croquetscores_application::operations::competitions::reverse_withdrawal::ReverseWithdrawalHandler;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayerHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_test::AddTestHandler;
use croquetscores_application::operations::tournaments::its_competitions::archive_competition::ArchiveCompetitionHandler;
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::ChangeCompetitionKindHandler;
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetitionHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_block::UpdateBlockHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_swiss::UpdateSwissHandler;
use croquetscores_application::operations::tournaments::its_players::add_pair::AddPairHandler;
use croquetscores_application::operations::tournaments::its_players::add_player::AddPlayerHandler;
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayerHandler;
use croquetscores_application::operations::tournaments::its_players::move_player::MovePlayerHandler;
use croquetscores_application::operations::tournaments::its_players::restore_player::RestorePlayerHandler;
use croquetscores_application::operations::tournaments::its_players::update_player::UpdatePlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::add_team::AddTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::add_team_player::AddTeamPlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team::ArchiveTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team_player::ArchiveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::update_team_player::UpdateTeamPlayerHandler;
use croquetscores_application::operations::tournaments::itself::create_tournament::CreateTournamentHandler;
use std::sync::Arc;

use super::TournamentParts;

/// Registers, for the application's tournaments, the tournament itself, its players and teams, and
/// the blocks and swisses that are changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_tournament_parts(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_command(CreateTournamentHandler::new(parts.with.clone()))
        .expect("registered");
    mediator
        .handle_command(AddPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddTeamPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateTeamPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveTeamPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(AddPairHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(MovePlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdatePlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RestorePlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ArchivePlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateBlockHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateSwissHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(ChangeCompetitionKindHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
            Arc::clone(parts.games),
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, tests, competitions archived and restored, and the
/// players entered in, moved within, withdrawn from and removed from them.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_competition_entries(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_command(AddTestHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveCompetitionHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.games),
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreCompetitionHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(EnterPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(EnterPlayersHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(MoveCompetitionPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(WithdrawPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(ReverseWithdrawalHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(RemovePlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_command(ChangeCarryForwardHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_query(PlayersOfCompetitionHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
    mediator
        .handle_query(GamesOfCompetitionHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::competitions(parts.postgres.projecting()),
        ))
        .expect("registered");
}
