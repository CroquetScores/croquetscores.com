//! The parts of the application's tournaments, each registered with the mediator in a run of its
//! own, over what they are stood up over.
use std::sync::Arc;

use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::commentaries::add_comment::{
    AddCommentHandler, AddCommentValidator,
};
use croquetscores_application::operations::commentaries::delete_comment::DeleteCommentHandler;
use croquetscores_application::operations::commentaries::edit_comment::{
    EditCommentHandler, EditCommentValidator,
};
use croquetscores_application::operations::competitions::add_game::{
    AddGameHandler, AddGameValidator,
};
use croquetscores_application::operations::competitions::archive_game::ArchiveGameHandler;
use croquetscores_application::operations::competitions::change_carry_forward::{
    ChangeCarryForwardHandler, ChangeCarryForwardValidator,
};
use croquetscores_application::operations::competitions::correct_game::{
    CorrectGameHandler, CorrectGameValidator,
};
use croquetscores_application::operations::competitions::enter_player::EnterPlayerHandler;
use croquetscores_application::operations::competitions::enter_players::{
    EnterPlayersHandler, EnterPlayersValidator,
};
use croquetscores_application::operations::competitions::games_of_competition::GamesOfCompetitionHandler;
use croquetscores_application::operations::competitions::move_competition_player::{
    MoveCompetitionPlayerHandler, MoveCompetitionPlayerValidator,
};
use croquetscores_application::operations::competitions::move_game::{
    MoveGameHandler, MoveGameValidator,
};
use croquetscores_application::operations::competitions::players_of_competition::PlayersOfCompetitionHandler;
use croquetscores_application::operations::competitions::players_of_test::PlayersOfTestHandler;
use croquetscores_application::operations::competitions::remove_player::RemovePlayerHandler;
use croquetscores_application::operations::competitions::restore_game::RestoreGameHandler;
use croquetscores_application::operations::competitions::reverse_game_withdrawal::ReverseGameWithdrawalHandler;
use croquetscores_application::operations::competitions::reverse_withdrawal::ReverseWithdrawalHandler;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGameHandler;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayerHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_block::{
    AddBlockHandler, AddBlockValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::{
    AddKnockoutHandler, AddKnockoutValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::{
    AddLosersKnockoutHandler, AddLosersKnockoutValidator,
};
use croquetscores_application::operations::tournaments::its_people::add_manager::{
    AddManagerHandler, AddManagerValidator,
};
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::{
    AddManagerNoteHandler, AddManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_pair::{
    AddPairHandler, AddPairValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_player::{
    AddPlayerHandler, AddPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_players::{
    AddPlayersHandler, AddPlayersValidator,
};
use croquetscores_application::operations::tournaments::its_people::add_scorer::{
    AddScorerHandler, AddScorerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::{
    AddSwissHandler, AddSwissValidator,
};
use croquetscores_application::operations::tournaments::its_teams::add_team::{
    AddTeamHandler, AddTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::add_team_player::{
    AddTeamPlayerHandler, AddTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_test::{
    AddTestHandler, AddTestValidator,
};
use croquetscores_application::operations::tournaments::websites::addresses_of_website::AddressesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::{
    AnonymisePlayersHandler, AnonymisePlayersValidator,
};
use croquetscores_application::operations::tournaments::anonymising::anonymisings_done::AnonymisingsDoneHandler;
use croquetscores_application::operations::tournaments::its_competitions::archive_competition::ArchiveCompetitionHandler;
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team::ArchiveTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team_player::ArchiveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournamentHandler;
use croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::{
    ChangeCommentaryTitleHandler, ChangeCommentaryTitleValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::{
    ChangeCompetitionKindHandler, ChangeCompetitionKindValidator,
};
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::{
    ChangePlayerWorldRankingNameHandler, ChangePlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::its_teams::change_team_player_world_ranking_name::{
    ChangeTeamPlayerWorldRankingNameHandler, ChangeTeamPlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::websites::competition_names_of_website::CompetitionNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::CompetitionOfTournamentForAppsHandler;
use croquetscores_application::operations::tournaments::public_pages::competition_page::CompetitionPageHandler;
use croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::CompetitionsOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::create_tournament::{
    CreateTournamentHandler, CreateTournamentValidator,
};
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNoteHandler;
use croquetscores_application::operations::tournaments::itself::delete_tournament::DeleteTournamentHandler;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::{
    EditManagerNoteHandler, EditManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::itself::events_of_tournament::EventsOfTournamentHandler;
use croquetscores_application::operations::tournaments::for_apps::games_for_apps::GamesForAppsHandler;
use croquetscores_application::operations::tournaments::its_competitions::games_of_tournament::GamesOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteToEditHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_notes_of_tournament::ManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::managers_of_tournament::ManagersOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_competitions::move_competition::{
    MoveCompetitionHandler, MoveCompetitionValidator,
};
use croquetscores_application::operations::tournaments::its_players::move_player::{
    MovePlayerHandler, MovePlayerValidator,
};
use croquetscores_application::operations::tournaments::its_teams::move_team::{
    MoveTeamHandler, MoveTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::move_team_player::{
    MoveTeamPlayerHandler, MoveTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::websites::player_of_website::PlayerOfWebsiteHandler;
use croquetscores_application::operations::tournaments::for_apps::players_for_apps::PlayersForAppsHandler;
use croquetscores_application::operations::tournaments::its_teams::players_of_team::PlayersOfTeamHandler;
use croquetscores_application::operations::tournaments::its_players::players_of_tournament::PlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::PlayersToAnonymiseHandler;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::PublicBlockOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentaries_of_tournament::PublicCommentariesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::PublicCommentaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_group_of_tournament::PublicGroupOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::PublicKnockoutOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_note_of_tournament::PublicManagerNoteOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_notes_of_tournament::PublicManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::PublicPlayerOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::PublicPlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_rankings_of_tournament::PublicRankingsOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::PublicSwissOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_team_summary_of_tournament::PublicTeamSummaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::PublicTestOfTournamentHandler;
use croquetscores_application::operations::tournaments::websites::recent_results::RecentResultsHandler;
use croquetscores_application::operations::tournaments::its_people::remove_manager::RemoveManagerHandler;
use croquetscores_application::operations::tournaments::itself::remove_notable_status::RemoveNotableStatusHandler;
use croquetscores_application::operations::tournaments::its_people::remove_scorer::RemoveScorerHandler;
use croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingMatchingHandler;
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetitionHandler;
use croquetscores_application::operations::tournaments::its_players::restore_player::RestorePlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team::RestoreTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team_player::RestoreTeamPlayerHandler;
use croquetscores_application::operations::tournaments::itself::restore_tournament::RestoreTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::scorers_of_tournament::ScorersOfTournamentHandler;
use croquetscores_application::operations::tournaments::websites::search::SearchHandler;
use croquetscores_application::operations::tournaments::websites::search_players_of_website::SearchPlayersOfWebsiteHandler;
use croquetscores_application::operations::tournaments::for_apps::standings_for_apps::StandingsForAppsHandler;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::{
    StartCommentaryHandler, StartCommentaryValidator,
};
use croquetscores_application::operations::tournaments::public_pages::team_page::TeamPageHandler;
use croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::TeamsOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::operations::tournaments::for_apps::tournament_for_apps::TournamentForAppsHandler;
use croquetscores_application::operations::tournaments::websites::tournament_names_of_website::TournamentNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::public_pages::tournament_page::TournamentPageHandler;
use croquetscores_application::operations::tournaments::itself::tournament_to_change::{
    TournamentToChangeByIdHandler, TournamentToChangeHandler,
};
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYearsHandler;
use croquetscores_application::operations::tournaments::itself::tournament_years_of_account::TournamentYearsOfAccountHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_archived::TournamentsArchivedHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddressesHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_changed_year::TournamentsChangedYearHandler;
use croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_days::TournamentsInDaysHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYearHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentsNamedHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::TournamentsOfAccountHandler;
use croquetscores_application::operations::tournaments::websites::upcoming_tournaments::UpcomingTournamentsHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_block::{
    UpdateBlockHandler, UpdateBlockValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::{
    UpdateKnockoutHandler, UpdateKnockoutValidator,
};
use croquetscores_application::operations::tournaments::its_players::update_player::{
    UpdatePlayerHandler, UpdatePlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_swiss::{
    UpdateSwissHandler, UpdateSwissValidator,
};
use croquetscores_application::operations::tournaments::its_teams::update_team::{
    UpdateTeamHandler, UpdateTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::update_team_player::{
    UpdateTeamPlayerHandler, UpdateTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_test::{
    UpdateTestHandler, UpdateTestValidator,
};
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournamentValidator;
use croquetscores_application::ports::games::Games;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_infrastructure::events::player_event_anonymising::WritingAnonymising;
use croquetscores_infrastructure::postgres::anonymisings::PostgresAnonymisings;
use croquetscores_infrastructure::postgres::tournament_events::PostgresTournamentEvents;
use croquetscores_infrastructure::read_models::archived_tournaments::ArchivedTournaments;
use croquetscores_infrastructure::read_models::competition_standings::CompetitionStandings;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages;
use croquetscores_infrastructure::read_models::tournament_rankings::TournamentRankings;
use croquetscores_infrastructure::read_models::tournament_year_changes::TournamentYearChanges;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;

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

/// Registers, for the application's tournaments, the tournament itself, its players and teams, and
/// the blocks and swisses that are changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_tournament_parts(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
pub(super) fn register_competition_entries(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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

/// Registers, for the application's tournaments, the players of a test, the games of a competition,
/// and knockouts and tests changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_games(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
pub(super) fn register_competition_pages(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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

/// Registers, for the application's tournaments, the public knockouts, games, players, swisses,
/// standings and tests, and groups.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_public_competitions(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
pub(super) fn register_public_rankings_and_moves(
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

/// Registers, for the application's tournaments, blocks, swisses and knockouts added, managers and
/// scorers given and taken off, tournaments archived, deleted and restored, and a tournament's
/// events.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_roles_and_events(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_command(AddBlockHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddSwissHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddKnockoutHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddManagerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.watched) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(AddScorerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.watched) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(DeleteTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.with.queue),
        ))
        .expect("registered");
    mediator
        .handle_command(AnonymisePlayersHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::anonymisings(parts.postgres.projecting()),
            Arc::new(WritingAnonymising::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveNotableStatusHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.queue),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveManagerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveScorerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(EventsOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
            Arc::new(PostgresTournamentEvents::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, a tournament's managers and page, and the lists of
/// tournaments by year, account, day, name, address and website, and the search.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_tournament_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(ManagersOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentPageHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentFingerprintsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentYearsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentYearsOfAccountHandler::new(
            Arc::clone(&parts.postgres.kept.tournaments_by_account) as _,
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentsOfAccountHandler::new(
            Arc::clone(&parts.postgres.kept.tournaments_by_account) as _,
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentsInDaysHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsNamedHandler::new(Arc::clone(
            &parts.with.tournaments,
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsAtAddressesHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(CompetitionOfTournamentForAppsHandler::new(Arc::clone(
            &parts.postgres.kept.tournament_contents,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(AddressesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentNamesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentForAppsHandler::new(Arc::clone(
            &parts.postgres.kept.tournament_contents,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(RecentResultsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(PlayerOfWebsiteHandler::new(
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(SearchPlayersOfWebsiteHandler::new(Arc::clone(
            &parts.postgres.kept.search_by_website,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(PlayersToAnonymiseHandler::new(
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
    register_anonymisings_done(mediator, parts);
    mediator
        .handle_query(SearchHandler::new(
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the anonymisings done before, read back from the
/// events kept of them, with the names of the administrators who did them.
///
/// # Panics
///
/// Where the mediator already has a handler for it.
fn register_anonymisings_done(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(AnonymisingsDoneHandler::new(
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::anonymisings(parts.postgres.projecting()),
            Arc::new(PostgresAnonymisings::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.names) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the competitions named on a website, and the
/// tournaments upcoming, in a year, for apps, archived, and whose year changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_website_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(CompetitionNamesOfWebsiteHandler::new(Arc::clone(
            &parts.postgres.kept.search_by_website,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(UpcomingTournamentsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsInYearHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsForAppsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsArchivedHandler::new(Arc::new(
            ArchivedTournaments::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsChangedYearHandler::new(Arc::new(
            TournamentYearChanges::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
}

/// Registers, for the application's tournaments, manager notes and commentaries added, edited and
/// deleted, and what is read to change a tournament, a note or a team.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(super) fn register_notes_and_commentaries(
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
pub(super) fn register_scorers_and_representing(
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

/// Registers, for the application's tournaments, the first half of the validators, in the order the
/// site registers them: of the tournament, its managers, players, pairs, teams and team players, of
/// moving competitions, of entering players and carrying forward, of games added and corrected, and
/// of moving competitions' players, games and teams.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
pub(super) fn register_tournament_validators(validating: &ValidationBehaviour) {
    validating
        .register_command(CreateTournamentValidator)
        .expect("registered");
    validating
        .register_command(UpdateTournamentValidator)
        .expect("registered");
    validating
        .register_command(AddManagerValidator)
        .expect("registered");
    validating
        .register_command(AddPlayerValidator)
        .expect("registered");
    validating
        .register_command(AddPairValidator)
        .expect("registered");
    validating
        .register_command(AnonymisePlayersValidator)
        .expect("registered");
    validating
        .register_command(MovePlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdatePlayerValidator)
        .expect("registered");
    validating
        .register_command(AddTeamValidator)
        .expect("registered");
    validating
        .register_command(AddTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdateTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdateTeamValidator)
        .expect("registered");
    validating
        .register_command(MoveCompetitionValidator)
        .expect("registered");
    validating
        .register_command(EnterPlayersValidator)
        .expect("registered");
    validating
        .register_command(ChangeCarryForwardValidator)
        .expect("registered");
    validating
        .register_command(AddGameValidator)
        .expect("registered");
    validating
        .register_command(CorrectGameValidator)
        .expect("registered");
    validating
        .register_command(MoveCompetitionPlayerValidator)
        .expect("registered");
    validating
        .register_command(MoveGameValidator)
        .expect("registered");
    validating
        .register_command(MoveTeamValidator)
        .expect("registered");
}

/// Registers, for the application's tournaments, the second half of the validators, after the first:
/// of moving team players, of adding players, of world ranking names, of blocks, swisses, knockouts
/// and tests, of scorers, and of manager notes and commentaries.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
pub(super) fn register_competition_validators(validating: &ValidationBehaviour) {
    validating
        .register_command(MoveTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(AddPlayersValidator)
        .expect("registered");
    validating
        .register_command(ChangePlayerWorldRankingNameValidator)
        .expect("registered");
    validating
        .register_command(ChangeTeamPlayerWorldRankingNameValidator)
        .expect("registered");
    validating
        .register_command(AddBlockValidator)
        .expect("registered");
    validating
        .register_command(UpdateBlockValidator)
        .expect("registered");
    validating
        .register_command(AddSwissValidator)
        .expect("registered");
    validating
        .register_command(UpdateSwissValidator)
        .expect("registered");
    validating
        .register_command(ChangeCompetitionKindValidator)
        .expect("registered");
    validating
        .register_command(AddKnockoutValidator)
        .expect("registered");
    validating
        .register_command(UpdateKnockoutValidator)
        .expect("registered");
    validating
        .register_command(AddLosersKnockoutValidator)
        .expect("registered");
    validating
        .register_command(AddTestValidator)
        .expect("registered");
    validating
        .register_command(UpdateTestValidator)
        .expect("registered");
    validating
        .register_command(AddScorerValidator)
        .expect("registered");
    validating
        .register_command(AddManagerNoteValidator)
        .expect("registered");
    validating
        .register_command(EditManagerNoteValidator)
        .expect("registered");
    validating
        .register_command(StartCommentaryValidator)
        .expect("registered");
    validating
        .register_command(AddCommentValidator)
        .expect("registered");
    validating
        .register_command(EditCommentValidator)
        .expect("registered");
    validating
        .register_command(ChangeCommentaryTitleValidator)
        .expect("registered");
}
