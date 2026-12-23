//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: what the public
//! pages read of competitions, rankings and team summaries, and players moved.

use std::sync::Arc;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_players::add_players::AddPlayersHandler;
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::ChangePlayerWorldRankingNameHandler;
use croquetscores_application::operations::tournaments::its_teams::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingNameHandler;
use croquetscores_application::operations::tournaments::for_apps::games_for_apps::GamesForAppsHandler;
use croquetscores_application::operations::tournaments::its_competitions::games_of_tournament::GamesOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_competitions::move_competition::MoveCompetitionHandler;
use croquetscores_application::operations::tournaments::its_teams::move_team::MoveTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::move_team_player::MoveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::for_apps::players_for_apps::PlayersForAppsHandler;
use croquetscores_application::operations::tournaments::public_pages::public_group_of_tournament::PublicGroupOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::PublicKnockoutOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::PublicPlayerOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::PublicPlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_rankings_of_tournament::PublicRankingsOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::PublicSwissOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_team_summary_of_tournament::PublicTeamSummaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::PublicTestOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team::RestoreTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team_player::RestoreTeamPlayerHandler;
use croquetscores_application::operations::tournaments::for_apps::standings_for_apps::StandingsForAppsHandler;
use croquetscores_application::operations::tournaments::its_teams::update_team::UpdateTeamHandler;
use croquetscores_infrastructure::read_models::competition_standings::CompetitionStandings;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages;
use croquetscores_infrastructure::read_models::tournament_rankings::TournamentRankings;

use super::TournamentParts;

/// Registers, for the application's tournaments, the public knockouts, games, players, swisses,
/// standings and tests, and groups.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_public_competitions(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(PublicKnockoutOfTournamentHandler::new(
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
        .handle_query(GamesOfTournamentHandler::new(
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
        .handle_query(PublicPlayerOfTournamentHandler::new(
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
        .handle_query(PublicSwissOfTournamentHandler::new(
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
        .handle_query(StandingsForAppsHandler::new(
            Arc::clone(&parts.postgres.kept.tournament_contents) as _,
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::new(CompetitionStandings::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
        ))
        .expect("registered");
    mediator
        .handle_query(GamesForAppsHandler::new(
            Arc::clone(&parts.postgres.kept.tournament_contents) as _,
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.competition_games) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PlayersForAppsHandler::new(
            Arc::clone(&parts.postgres.kept.tournament_contents) as _,
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.competition_games) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicTestOfTournamentHandler::new(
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
        .handle_query(PublicGroupOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.competition_games) as _,
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the public rankings, team summaries and players,
/// and teams, players and competitions restored, moved, updated and renamed for the world rankings.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_public_rankings_and_moves(
    mediator: &mut Mediator,
    parts: &TournamentParts<'_>,
) {
    mediator
        .handle_query(PublicRankingsOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::new(TournamentRankings::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.competition_games) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(PublicTeamSummaryOfTournamentHandler::new(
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
        .handle_query(PublicPlayersOfTournamentHandler::new(
            Arc::clone(&parts.with.addresses),
            Arc::new(TournamentPages::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(parts.headings) as _,
            Arc::clone(parts.listed) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreTeamPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(MoveCompetitionHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(MoveTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(MoveTeamPlayerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(UpdateTeamHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddPlayersHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ChangePlayerWorldRankingNameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(ChangeTeamPlayerWorldRankingNameHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
}
