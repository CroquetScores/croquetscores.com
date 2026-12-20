//! The composition root (server.feature): where the application is put together, once, and the
//! only file outside the infrastructure that names a concrete implementation (SETUP.md section
//! 7.8).
//!
//! A route knows nothing of the application but the mediator. So the mediator's behaviours, the
//! transactions and the event store are chosen here and nowhere else, and a route is handed the
//! mediator through the router it is put on.
//!
//! What is not here yet is left out until the item that brings it, rather than stood in for: a
//! handler registered with nothing to send it is wiring no scenario holds, so a route brings its
//! handler here with it ([`give_the_api_its_operations`]). The parts every request goes through are
//! applied to the router in turn, the way the security headers are ([`router`]). The test control
//! is laid over the router that way too, on a site given a token and on no other. It makes accounts
//! by the commands the pages of accounts send, which are registered on every site
//! ([`give_the_accounts_their_operations`]), and registers only what nothing but the control sends
//! ([`give_the_control_accounts`]). It makes tournaments, with their commentaries and their
//! comments and their teams, by the commands the site's own pages and dialogs send, so it registers
//! none of those itself ([`give_the_control_tournaments`]): starting a commentary, changing its
//! title and adding, editing and deleting a comment are registered on every site, since a
//! tournament's public pages send them ([`give_the_notes_and_commentaries_their_operations`]).
//!
//! What judges whoever is registering, and says whether a password has been breached, is chosen
//! here too: the services themselves on a site given no token, and the test control's stand-in on a
//! site given one (`test_control_reader_check.rs`), so that a site with the control never asks
//! Google or Have I Been Pwned. The register page asks the first.
//!
//! The errors are applied (errors.rs), and with them what an error page is drawn from: the website
//! a request is for, the language it is spoken to in, its theme and its reader. Who the reader is
//! is handed in by whatever serves the site ([`Serving`]), which tells it by the sessions
//! (session.rs). So is what tells the administrator of a failure, as [`ErrorMapping`] takes it,
//! since what sends email is chosen with the rest of what the site is served with: the error
//! report, made here from the settings ([`report_failures`]), and the database outage, made here
//! from them too ([`tell_of_outages`]). Each tells the administrator the settings name, from that
//! address, in an email written by the site's email writer and handed straight to whatever sends
//! email, without the queue.
//!
//! The switch for maintenance (maintenance.rs) is laid here, beneath the placing of a request, its
//! language and its theme, and over what knows the reader, where whatever serves the site hands it
//! in ([`Serving`]). The switch it reads is made here, kept where it always has been
//! (`file_database_access.rs`) or where the settings say, and handed to the test control, which
//! turns it off and on.
//!
//! The assets (assets.rs) are not applied here: they count the reader by the address of the
//! connection, which a router has only when it is served from a socket with
//! `into_make_service_with_connect_info::<SocketAddr>()`. The site as a command (src/bin/site.rs)
//! applies them, among the routes this is handed, and serves it that way.
//!
//! The limit on pages (`page_limit.rs`) counts by the address of the connection too, so it is laid
//! here only where whatever serves the site says how many pages an address is allowed
//! ([`Serving::page_requests_a_minute`]), as the site as a command does; a router sent requests in
//! process has no address to count by. It is laid over the routes and their fallback, so that an
//! address nothing answers is counted as a page is, and beneath what knows the reader, since a
//! reader who is signed in is not counted, with the proxies the settings believe and the
//! application's clock.
//!
//! The sending of the email queue (`email_queue_sending.rs`) is not started here: it is started
//! once the site is listening, and stopped as it stops, which only whatever serves the site knows.
//! What it sends is made here ([`the_email_queue_to_send`]), the Postgres queue answering what the
//! sending asks of it, and the site as a command starts it.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use axum::Router;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::breached_passwords::BreachedPasswords;
use croquetscores_application::database_access::DatabaseAccess;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::email_writer::EmailWriter;
use croquetscores_application::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::error_log::ErrorLog;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::games::{Games, GamesKeptByCompetitions};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::account_profile::AccountProfileHandler;
use croquetscores_application::operations::accounts::accounts_by_address::FindsConfirmedAccountByAddress;
use croquetscores_application::operations::accounts::accounts_with_role::AccountsWithRoleHandler;
use croquetscores_application::operations::accounts::add_role::{AddRoleHandler, AddRoleValidator};
use croquetscores_application::operations::accounts::api_keys_of_account::ApiKeysOfAccountHandler;
use croquetscores_application::operations::accounts::api_keys_of_every_account::ApiKeysOfEveryAccountHandler;
use croquetscores_application::operations::accounts::ask_to_change_email_address::{
    AskToChangeEmailAddressHandler, AskToChangeEmailAddressValidator, AskingToMoveWith,
};
use croquetscores_application::operations::accounts::ask_to_forget_account::AskToForgetAccountHandler;
use croquetscores_application::operations::accounts::ask_to_set_password::{
    AskToSetPasswordHandler, AskingToSetPasswordWith,
};
use croquetscores_application::operations::accounts::change_api_key_limits::{
    ChangeApiKeyLimitsHandler, ChangeApiKeyLimitsValidator,
};
use croquetscores_application::operations::accounts::change_email_address::{
    ChangeEmailAddressHandler, MovingWith,
};
use croquetscores_application::operations::accounts::change_name::{
    ChangeNameHandler, ChangeNameValidator,
};
use croquetscores_application::operations::accounts::change_password::{
    ChangePasswordHandler, ChangePasswordValidator, ChangingWith,
};
use croquetscores_application::operations::accounts::confirm_email_address::{
    ConfirmEmailAddressHandler, ConfirmEmailAddressValidator, ConfirmingWith,
};
use croquetscores_application::operations::accounts::create_api_key::{
    CreateApiKeyHandler, CreateApiKeyValidator,
};
use croquetscores_application::operations::accounts::forget_account::ForgetAccountHandler;
use croquetscores_application::operations::accounts::identify_api_key::IdentifyApiKeyHandler;
use croquetscores_application::operations::accounts::register_account::{
    RegisterAccountHandler, RegisterAccountValidator, RegisteringWith,
};
use croquetscores_application::operations::accounts::remove_role::RemoveRoleHandler;
use croquetscores_application::operations::accounts::report_unreachable_service::ReportUnreachableServiceHandler;
use croquetscores_application::operations::accounts::reset_password::{
    ResetPasswordHandler, ResetPasswordValidator, ResettingWith,
};
use croquetscores_application::operations::accounts::revoke_api_key::{
    RevokeApiKeyHandler, RevokeApiKeyValidator,
};
use croquetscores_application::operations::accounts::send_confirmation_link_again::{
    SendConfirmationLinkAgainHandler, SendingAgainWith,
};
use croquetscores_application::operations::accounts::set_new_password::{
    SetNewPasswordHandler, SetNewPasswordValidator, SettingWith,
};
use croquetscores_application::operations::accounts::sign_in::SignInHandler;
use croquetscores_application::operations::accounts::sign_in_with_google::{
    SignInWithGoogleHandler, SigningInWithGoogleWith,
};
use croquetscores_application::operations::accounts::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_forgetting_link_is_worth::WhatAForgettingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_moving_link_is_worth::WhatAMovingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorthHandler;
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
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccessHandler;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgainHandler;
use croquetscores_application::operations::help::make_help_search_index::make_help_search_index;
use croquetscores_application::operations::help::search_help::SearchHelpHandler;
use croquetscores_application::operations::logs::log_entries::LogEntriesHandler;
use croquetscores_application::operations::logs::prune_log::PruneLogHandler;
use croquetscores_application::operations::tournaments::add_block::{
    AddBlockHandler, AddBlockValidator,
};
use croquetscores_application::operations::tournaments::add_knockout::{
    AddKnockoutHandler, AddKnockoutValidator,
};
use croquetscores_application::operations::tournaments::add_losers_knockout::AddLosersKnockoutHandler;
use croquetscores_application::operations::tournaments::add_manager::{
    AddManagerHandler, AddManagerValidator,
};
use croquetscores_application::operations::tournaments::add_manager_note::{
    AddManagerNoteHandler, AddManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::add_pair::{
    AddPairHandler, AddPairValidator,
};
use croquetscores_application::operations::tournaments::add_player::{
    AddPlayerHandler, AddPlayerValidator,
};
use croquetscores_application::operations::tournaments::add_players::{
    AddPlayersHandler, AddPlayersValidator,
};
use croquetscores_application::operations::tournaments::add_scorer::{
    AddScorerHandler, AddScorerValidator,
};
use croquetscores_application::operations::tournaments::add_swiss::{
    AddSwissHandler, AddSwissValidator,
};
use croquetscores_application::operations::tournaments::add_team::{
    AddTeamHandler, AddTeamValidator,
};
use croquetscores_application::operations::tournaments::add_team_player::{
    AddTeamPlayerHandler, AddTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::add_test::{
    AddTestHandler, AddTestValidator,
};
use croquetscores_application::operations::tournaments::addresses_of_website::AddressesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::anonymise_players::{
    AnonymisePlayersHandler, AnonymisePlayersValidator,
};
use croquetscores_application::operations::tournaments::anonymisings_done::AnonymisingsDoneHandler;
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetitionHandler;
use croquetscores_application::operations::tournaments::archive_player::ArchivePlayerHandler;
use croquetscores_application::operations::tournaments::archive_team::ArchiveTeamHandler;
use croquetscores_application::operations::tournaments::archive_team_player::ArchiveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournamentHandler;
use croquetscores_application::operations::tournaments::change_commentary_title::{
    ChangeCommentaryTitleHandler, ChangeCommentaryTitleValidator,
};
use croquetscores_application::operations::tournaments::change_competition_kind::{
    ChangeCompetitionKindHandler, ChangeCompetitionKindValidator,
};
use croquetscores_application::operations::tournaments::change_player_world_ranking_name::{
    ChangePlayerWorldRankingNameHandler, ChangePlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::change_team_player_world_ranking_name::{
    ChangeTeamPlayerWorldRankingNameHandler, ChangeTeamPlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::competition_names_of_website::CompetitionNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::competition_of_tournament_for_apps::CompetitionOfTournamentForAppsHandler;
use croquetscores_application::operations::tournaments::competition_page::CompetitionPageHandler;
use croquetscores_application::operations::tournaments::competitions_of_tournament::CompetitionsOfTournamentHandler;
use croquetscores_application::operations::tournaments::create_tournament::{
    CreateTournamentHandler, CreateTournamentValidator,
};
use croquetscores_application::operations::tournaments::delete_manager_note::DeleteManagerNoteHandler;
use croquetscores_application::operations::tournaments::delete_tournament::DeleteTournamentHandler;
use croquetscores_application::operations::tournaments::edit_manager_note::{
    EditManagerNoteHandler, EditManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::events_of_tournament::EventsOfTournamentHandler;
use croquetscores_application::operations::tournaments::games_for_apps::GamesForAppsHandler;
use croquetscores_application::operations::tournaments::games_of_tournament::GamesOfTournamentHandler;
use croquetscores_application::operations::tournaments::manager_note_operations::TournamentManagerNotes;
use croquetscores_application::operations::tournaments::manager_note_to_edit::ManagerNoteToEditHandler;
use croquetscores_application::operations::tournaments::manager_notes_of_tournament::ManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::managers_of_tournament::ManagersOfTournamentHandler;
use croquetscores_application::operations::tournaments::move_competition::{
    MoveCompetitionHandler, MoveCompetitionValidator,
};
use croquetscores_application::operations::tournaments::move_player::{
    MovePlayerHandler, MovePlayerValidator,
};
use croquetscores_application::operations::tournaments::move_team::{
    MoveTeamHandler, MoveTeamValidator,
};
use croquetscores_application::operations::tournaments::move_team_player::{
    MoveTeamPlayerHandler, MoveTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::player_of_website::PlayerOfWebsiteHandler;
use croquetscores_application::operations::tournaments::players_for_apps::PlayersForAppsHandler;
use croquetscores_application::operations::tournaments::players_of_team::PlayersOfTeamHandler;
use croquetscores_application::operations::tournaments::players_of_tournament::PlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::players_to_anonymise::PlayersToAnonymiseHandler;
use croquetscores_application::operations::tournaments::public_block_of_tournament::PublicBlockOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_commentaries_of_tournament::PublicCommentariesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_commentary_of_tournament::PublicCommentaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_group_of_tournament::PublicGroupOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_knockout_of_tournament::PublicKnockoutOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_manager_note_of_tournament::PublicManagerNoteOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_manager_notes_of_tournament::PublicManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_player_of_tournament::PublicPlayerOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_players_of_tournament::PublicPlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_rankings_of_tournament::PublicRankingsOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_swiss_of_tournament::PublicSwissOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_team_summary_of_tournament::PublicTeamSummaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_test_of_tournament::PublicTestOfTournamentHandler;
use croquetscores_application::operations::tournaments::recent_results::RecentResultsHandler;
use croquetscores_application::operations::tournaments::remove_manager::RemoveManagerHandler;
use croquetscores_application::operations::tournaments::remove_notable_status::RemoveNotableStatusHandler;
use croquetscores_application::operations::tournaments::remove_scorer::RemoveScorerHandler;
use croquetscores_application::operations::tournaments::representing_matching::RepresentingMatchingHandler;
use croquetscores_application::operations::tournaments::restore_competition::RestoreCompetitionHandler;
use croquetscores_application::operations::tournaments::restore_player::RestorePlayerHandler;
use croquetscores_application::operations::tournaments::restore_team::RestoreTeamHandler;
use croquetscores_application::operations::tournaments::restore_team_player::RestoreTeamPlayerHandler;
use croquetscores_application::operations::tournaments::restore_tournament::RestoreTournamentHandler;
use croquetscores_application::operations::tournaments::scorers_of_tournament::ScorersOfTournamentHandler;
use croquetscores_application::operations::tournaments::search::SearchHandler;
use croquetscores_application::operations::tournaments::search_players_of_website::SearchPlayersOfWebsiteHandler;
use croquetscores_application::operations::tournaments::standings_for_apps::StandingsForAppsHandler;
use croquetscores_application::operations::tournaments::start_commentary::{
    StartCommentaryHandler, StartCommentaryValidator,
};
use croquetscores_application::operations::tournaments::team_page::TeamPageHandler;
use croquetscores_application::operations::tournaments::teams_of_tournament::TeamsOfTournamentHandler;
use croquetscores_application::operations::tournaments::tournament_contents::TournamentContents as ContentsOfTournaments;
use croquetscores_application::operations::tournaments::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::operations::tournaments::tournament_for_apps::TournamentForAppsHandler;
use croquetscores_application::operations::tournaments::tournament_names_of_website::TournamentNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::tournament_page::TournamentPageHandler;
use croquetscores_application::operations::tournaments::tournament_to_change::{
    TournamentToChangeByIdHandler, TournamentToChangeHandler,
};
use croquetscores_application::operations::tournaments::tournament_years::TournamentYearsHandler;
use croquetscores_application::operations::tournaments::tournament_years_of_account::TournamentYearsOfAccountHandler;
use croquetscores_application::operations::tournaments::tournaments_archived::TournamentsArchivedHandler;
use croquetscores_application::operations::tournaments::tournaments_at_addresses::TournamentsAtAddressesHandler;
use croquetscores_application::operations::tournaments::tournaments_changed_year::TournamentsChangedYearHandler;
use croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsHandler;
use croquetscores_application::operations::tournaments::tournaments_in_days::TournamentsInDaysHandler;
use croquetscores_application::operations::tournaments::tournaments_in_year::TournamentsInYearHandler;
use croquetscores_application::operations::tournaments::tournaments_named::TournamentsNamedHandler;
use croquetscores_application::operations::tournaments::tournaments_of_account::TournamentsOfAccountHandler;
use croquetscores_application::operations::tournaments::upcoming_tournaments::UpcomingTournamentsHandler;
use croquetscores_application::operations::tournaments::update_block::{
    UpdateBlockHandler, UpdateBlockValidator,
};
use croquetscores_application::operations::tournaments::update_knockout::{
    UpdateKnockoutHandler, UpdateKnockoutValidator,
};
use croquetscores_application::operations::tournaments::update_player::{
    UpdatePlayerHandler, UpdatePlayerValidator,
};
use croquetscores_application::operations::tournaments::update_swiss::{
    UpdateSwissHandler, UpdateSwissValidator,
};
use croquetscores_application::operations::tournaments::update_team::{
    UpdateTeamHandler, UpdateTeamValidator,
};
use croquetscores_application::operations::tournaments::update_team_player::{
    UpdateTeamPlayerHandler, UpdateTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::update_test::{
    UpdateTestHandler, UpdateTestValidator,
};
use croquetscores_application::operations::tournaments::update_tournament::{
    UpdateTournamentHandler, UpdateTournamentValidator,
};
use croquetscores_application::operations::tournaments::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDoInTournamentHandler, WhatAReaderMayDoInTournamentHandler,
};
use croquetscores_application::operations::world_rankings::following_renames::FollowingRenames;
use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayersHandler;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportParts;
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNamesHandler;
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountriesHandler;
use croquetscores_application::operations::world_rankings::world_ranking_player_games_for_apps::WorldRankingPlayerGamesForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::WorldRankingPlayersMatchingHandler;
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::projection::Projection;
use croquetscores_application::sessions::Sessions;
use croquetscores_application::validation_behaviour::ValidationBehaviour;
use croquetscores_application::world_ranking_countries::WorldRankingCountries;
use croquetscores_domain::accounts::account::{Account, AccountError, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::anonymisings::anonymising::{
    Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_infrastructure::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::account_keys::AccountKeys;
use croquetscores_infrastructure::account_names::AccountNames;
use croquetscores_infrastructure::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::archived_tournaments::ArchivedTournaments;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::competition_games::CompetitionGames;
use croquetscores_infrastructure::competition_standings::CompetitionStandings;
use croquetscores_infrastructure::config::{Config, RecaptchaKeys};
use croquetscores_infrastructure::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::event_registry::EventRegistry;
use croquetscores_infrastructure::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::file_world_ranking_countries::{
    FileWorldRankingCountries, WorldRankingCountryFiles,
};
use croquetscores_infrastructure::google_open_id_connect::{
    Asking as GoogleAsking, GoogleOpenIdConnect, Returned as GoogleReturned,
};
use croquetscores_infrastructure::have_i_been_pwned_passwords::{
    self, HaveIBeenPwnedPasswords, PWNED_PASSWORDS_RANGE,
};
use croquetscores_infrastructure::imported_password_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::player_event_anonymising::{
    PlayerEventAnonymising, WritingAnonymising,
};
use croquetscores_infrastructure::pool::{PoolSettings, create_pool};
use croquetscores_infrastructure::postgres_anonymisings::PostgresAnonymisings;
use croquetscores_infrastructure::postgres_email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_event_store::{InTurn, PostgresEventStore};
use croquetscores_infrastructure::postgres_failed_sign_ins::PostgresFailedSignIns;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::postgres_help_search_index::PostgresHelpSearchIndex;
use croquetscores_infrastructure::postgres_password_reset_askings::PostgresPasswordResetAskings;
use croquetscores_infrastructure::postgres_server_log::{PostgresServerLog, level_of};
use croquetscores_infrastructure::postgres_sessions::{PostgresSessions, hash_of};
use croquetscores_infrastructure::postgres_tournament_events::PostgresTournamentEvents;
use croquetscores_infrastructure::postgres_world_ranking_players::PostgresWorldRankingPlayers;
use croquetscores_infrastructure::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::rebuild_read_models::{
    ReadModelsRebuild, RebuildProgress, Rebuilding,
};
use croquetscores_infrastructure::recaptcha_reader_check::{
    self, RECAPTCHA_SITE_VERIFY, RecaptchaReaderCheck,
};
use croquetscores_infrastructure::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::server_log_stream::{LogRow, LogTable, PostgresLogTable};
use croquetscores_infrastructure::sha1_password_hasher::Sha1PasswordHasher;
use croquetscores_infrastructure::sha256_help_fingerprinter::Sha256HelpFingerprinter;
use croquetscores_infrastructure::signed_links::SignedLinks;
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::tournament_contents::TournamentContents;
use croquetscores_infrastructure::tournament_pages::TournamentPages as TournamentPagesKept;
use croquetscores_infrastructure::tournament_rankings::TournamentRankings as TournamentRankingsKept;
use croquetscores_infrastructure::tournament_year_changes::TournamentYearChanges;
use croquetscores_infrastructure::tournaments::Tournaments;
use croquetscores_infrastructure::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::tournaments_tied_to::PostgresTournamentsTiedTo;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::world_ranking_player_games::WorldRankingPlayerGames;
use croquetscores_infrastructure::world_ranking_website::WorldRankingWebsite;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::admin_page::AdminBuild;
use crate::answered_to_the_end::answer_to_the_end;
use crate::auth::google::{Asking, GoogleIdentity, GoogleRoutes, GoogleSignIn, Returned};
use crate::cross_site::refuse_cross_site;
use crate::database_outage::{DatabaseOutage, TellingTheAdministrator};
use crate::email_queue_sending::QueueToSend;
use crate::error_report::{EmailedErrorReport, TellingOfFailures};
use crate::errors::{ErrorMapping, map_errors, not_there, not_there_with_null_characters};
use crate::help_pages_to_search::help_pages_to_search_in;
use crate::language::{Language, speak_to_requests};
use crate::maintenance::{Maintenance, refuse_while_database_access_is_off};
use crate::page_limit::limit_pages;
use crate::page_preview::preview_pages;
use crate::public::sign_in::SigningIn;
use crate::reader::{Reader, know_the_reader};
use crate::reader_check::{Judgement, ReaderCheck};
use crate::request_log::log_requests;
use crate::requested_at::{Clock, machine_clock, moment_of, stamp_requests};
use crate::search_engines::{ask_search_engines, register_robots_file};
use crate::security_headers::register_security_headers;
use crate::security_txt::register_security_file;
use crate::site::place_requests;
use crate::test_control::{
    AccountAsKept, AccountsToControl, EmailAsQueued, LogEntryToAdd, RoleChange, SettableClock,
    TestControl, TournamentsToControl, register_test_control,
};
use crate::test_control_event_store::{ReadsRefusable, Work};
use crate::test_control_kept::{plain_competition, plain_note, plain_tournament};
use crate::test_control_reader_check::StandInReaderCheck;
use crate::test_control_world_ranking_countries::ListedCountries;
use crate::theme::read_themes;
use crate::trusted_proxy::Believed;
use crate::web_app_manifest::link_the_manifest;

/// Where every event is kept, with every projection given each as it is appended.
pub type ApplicationEventStore<R> = SiteEventStore<ProjectingEventStore<PostgresEventStore<R>>>;

/// The store a site is handed: on a site given a token, one whose reads the test control can
/// refuse, and on any other the store itself, so that nothing can make a real site refuse anything
/// (`event_store_with_refusable_reads.rs`).
///
/// One type for both, rather than the application being made over either, since the application
/// is made before it is known which the settings ask for and is named by one type everywhere it is
/// handed on. Which it is is chosen once, as the application is built, and never changes.
///
/// Its `Debug` writes out which of the two it is.
pub enum SiteEventStore<S> {
    /// The store itself, on a site given no token.
    Itself(S),
    /// The store behind one whose reads can be refused, on a site given a token. Shared with the
    /// test control, which tells it.
    Refusable(Arc<EventStoreWithRefusableReads<S>>),
}

impl<S> fmt::Debug for SiteEventStore<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Itself(_) => "SiteEventStore::Itself",
            Self::Refusable(_) => "SiteEventStore::Refusable",
        })
    }
}

#[async_trait]
impl<S: EventStore> EventStore for SiteEventStore<S> {
    type Event = S::Event;

    /// Appends `events` to the store it is.
    ///
    /// # Panics
    ///
    /// Where the store it is does, as `EventStore::append_events` says an implementation may.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Self::Event],
    ) -> Result<(), Failure> {
        match self {
            Self::Itself(store) => store.append_events(stream, expected_version, events).await,
            Self::Refusable(store) => store.append_events(stream, expected_version, events).await,
        }
    }

    async fn events(&self, stream: &str) -> Result<Vec<Self::Event>, Failure> {
        match self {
            Self::Itself(store) => store.events(stream).await,
            Self::Refusable(store) => store.events(stream).await,
        }
    }
}

/// The application, put together. Its events are the site's own unless a scenario gives
/// examples in their place.
pub struct Application<R: EventRegistry = SiteEvents> {
    /// The connections everything here shares. Opened only as they are asked for.
    pub pool: PgPool,
    /// The site's settings, which it was built from.
    pub config: Config,
    /// The one mediator. Left open to registering until the site is served, which is when it is
    /// shared with the routes and no more can be registered with it.
    pub mediator: Mediator,
    /// Where a request's validator is registered, alongside its handler.
    pub validation: ValidationBehaviour,
    /// What a repository, the event store or a projection asks for its connection.
    pub unit_of_work: Arc<UnitOfWork>,
    /// Where every event is kept, with every read model kept in step as it is.
    pub event_store: Arc<ApplicationEventStore<R>>,
    /// Where the time comes from. The machine's clock, unless a scenario sets one; on a site given
    /// a token, the machine's as its test control has set it.
    pub clock: Clock,
    /// Whether the site may use its database, kept outside it in the file the settings name. One
    /// switch for the whole site, since it remembers what it last read for a second, and one made
    /// beside it would go on reading what this one had just changed.
    pub database_access: Arc<dyn DatabaseAccess>,
    /// What judges whether whoever is registering is a person: on a site given a token, the test
    /// control's stand-in, which never asks Google; on any other, reCAPTCHA where the settings give
    /// both its keys, and where they do not, a check that takes every reader for a person. The
    /// register page asks it.
    pub reader_check: Arc<dyn ReaderCheck>,
    /// What says whether a password has been breached: on a site given a token, the test control's
    /// stand-in, which never asks Have I Been Pwned, and on any other, Have I Been Pwned. So far
    /// only the control's confirming of an account asks it.
    pub breached_passwords: Arc<dyn BreachedPasswords>,
    // The test control, made with the clock it sets, on a site given a token and on no other.
    test_control: Option<TestControl>,
    // The account keys, kept with the site's key the settings give, which the events are sealed
    // with, the email queue seals with, and the key is changed from: made once, so that the
    // setting is read in one place.
    account_keys: Arc<AccountKeys>,
}

impl<R: EventRegistry> Application<R> {
    /// The test control, where the site's settings gave it a token, and nothing where they gave
    /// none, so that a site that was not given one has no control to answer for. It sets the clock
    /// the application was built with, and forgets what is kept in the application's database.
    #[must_use]
    pub fn test_control(&self) -> Option<TestControl> {
        self.test_control.clone()
    }

    /// Keeps every account's key, and every email waiting with no account, with `new_site_key` in
    /// place of the key the settings give, and rewrites no event (`changing_the_site_key.feature`).
    /// What the maintenance script that changes the site's key runs.
    ///
    /// One transaction, so that a change that fails part of the way leaves every key as it was,
    /// still read with the key the site is using. The application goes on with the key it was
    /// built with: a site started with the old key afterwards is refused every account's key, as
    /// another site's, so the setting is changed to the new key before it is started again.
    ///
    /// The site is stopped first, as the script says. Nothing here is locked: an account
    /// registered, or an email queued with no account, by a site still serving while this runs
    /// would be kept with the old key, and refused once the site is started with the new one.
    ///
    /// # Errors
    ///
    /// `AccountKeys.SiteKeyMissing` for a new key of nothing, `AccountKeys.WrongSiteKey` or
    /// `AccountKeys.Tampered` for what the key the site is using cannot read, or the database's
    /// failure. Nothing is changed for any of them.
    ///
    /// # Panics
    ///
    /// Never in practice, as `AccountKeys::change_site_key` says: a key is the 32 bytes AES-256
    /// takes, and an HMAC takes a key of any length.
    pub async fn change_site_key(&self, new_site_key: &str) -> Result<(), Failure> {
        self.unit_of_work
            .in_transaction(|| self.account_keys.change_site_key(new_site_key))
            .await
    }
}

impl Application {
    /// Makes every read model again from the events the site keeps, telling `progress` how far it
    /// has got, and answers how many events it read (`rebuilding_read_models.feature`). What the
    /// maintenance script that rebuilds the read models runs.
    ///
    /// The events are read as the site reads them, opened with the account keys it seals them
    /// with, and email addresses and Google accounts are hashed with the key its own read models
    /// hash them with, so that what is made again is what the site made as each was appended. One
    /// transaction, so that a rebuild that fails leaves every read model as it was
    /// ([`ReadModelsRebuild`]).
    ///
    /// # Errors
    ///
    /// Whatever stopped it, having changed nothing.
    ///
    /// # Panics
    ///
    /// Where a read model's rebuilding does, as `Rebuilding::rebuild` says an implementation may,
    /// which is never in practice.
    pub async fn rebuild_read_models(
        &self,
        progress: &mut dyn RebuildProgress,
    ) -> Result<u64, Failure> {
        let sealing = AccountEventSealing::new(
            Arc::clone(&self.account_keys),
            Arc::clone(&self.unit_of_work),
        );
        let events = PostgresEventStore::sealed(
            Arc::clone(&self.unit_of_work),
            SiteEvents,
            Arc::new(sealing),
        );
        let hash_key = &self.config.account_email_address_hash_key;
        ReadModelsRebuild::new(
            Arc::clone(&self.unit_of_work),
            events,
            Arc::new(KeyedEmailAddressHasher::new(hash_key)),
            hash_key,
        )
        .rebuild(progress)
        .await
    }
}

impl<R: EventRegistry> fmt::Debug for Application<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Application")
            .finish_non_exhaustive()
    }
}

/// The application as the site runs it: the site's own events, and every read model
/// projected from them.
///
/// # Errors
///
/// When the database's address cannot be read, there is no site's key to keep account keys with,
/// or, on a site given no token, what asks Have I Been Pwned or reCAPTCHA cannot be made. Nothing
/// is connected to yet.
///
/// # Panics
///
/// Never in practice: only where an HMAC refuses a key, as `AccountKeys::new` says, which it never
/// does, or a clock reads a moment the site cannot hold, which none does.
pub fn build_application(config: Config) -> Result<Application, Failure> {
    let hash_key = config.account_email_address_hash_key.clone();
    build_application_with(config, SiteEvents, |unit_of_work| {
        read_models(unit_of_work, &hash_key)
    })
}

/// The application with the kinds of event `events` knows and the projections `projections`
/// makes over its unit of work, in place of the site's own: for a scenario that appends
/// examples, which mean nothing to the site's read models.
///
/// # Errors
///
/// As [`build_application`].
///
/// # Panics
///
/// Never in practice: only where an HMAC refuses a key, as `AccountKeys::new` says, which it never
/// does, or a clock reads a moment the site cannot hold, which none does.
pub fn build_application_with<R: EventRegistry>(
    config: Config,
    events: R,
    projections: impl FnOnce(&Arc<UnitOfWork>) -> Vec<Box<dyn Projection<R::Event>>>,
) -> Result<Application<R>, Failure> {
    let pool = create_pool(
        &config.database_url,
        PoolSettings {
            connection_limit: config.database_connection_limit,
            ..PoolSettings::default()
        },
    )?;
    let unit_of_work = Arc::new(UnitOfWork::new(pool.clone()));
    let (mediator, validation) = put_together(&unit_of_work);

    // On the unit of work the mediator's transactions use, so that what a command's handler
    // appends, and what every projection writes of it, is kept in the command's transaction or
    // not at all. What is personal in an account's events is sealed with the account's own key
    // as they are kept, whatever kinds of event the store is given.
    let account_keys = Arc::new(AccountKeys::new(
        Arc::clone(&unit_of_work),
        Some(&config.account_encryption_key),
    )?);
    // And a player's name is rewritten out of their tournament's events as they are anonymised,
    // in the same append (`player_event_anonymising.rs`).
    let sealing = InTurn(vec![
        Arc::new(AccountEventSealing::new(
            Arc::clone(&account_keys),
            Arc::clone(&unit_of_work),
        )),
        Arc::new(PlayerEventAnonymising::new(Arc::clone(&unit_of_work))),
    ]);
    let kept = PostgresEventStore::sealed(Arc::clone(&unit_of_work), events, Arc::new(sealing));
    let projecting = ProjectingEventStore::new(kept, projections(&unit_of_work));

    // A clock anything can move, a store whose reads can be refused, and a stand-in for the
    // services the site asks, are made only for a site that has the control, so that no other
    // site has any of them; and that site is served with them, the control being handed each to
    // tell. Any other site asks the services themselves.
    let (event_store, mut test_control, reader_check, breached_passwords) =
        match config.test_control_token.as_deref() {
            Some(token) => {
                let refusable = Arc::new(EventStoreWithRefusableReads::new(projecting));
                let stand_in = Arc::new(StandInReaderCheck::default());
                let mut control =
                    TestControl::new(token, SettableClock::over(machine_clock()), pool.clone());
                control.refuse_reads_with(Arc::clone(&refusable) as _);
                control.stand_in_for_services_with(Arc::clone(&stand_in));
                (
                    SiteEventStore::Refusable(refusable),
                    Some(control),
                    Arc::clone(&stand_in) as Arc<dyn ReaderCheck>,
                    stand_in as Arc<dyn BreachedPasswords>,
                )
            }
            None => (
                SiteEventStore::Itself(projecting),
                None,
                judging_readers(config.recaptcha.as_ref())?,
                Arc::new(HaveIBeenPwnedPasswords::new(
                    PWNED_PASSWORDS_RANGE,
                    have_i_been_pwned_passwords::DEFAULT_WAIT,
                )?) as Arc<dyn BreachedPasswords>,
            ),
        };
    let event_store = Arc::new(event_store);
    let clock = test_control
        .as_ref()
        .map_or_else(machine_clock, TestControl::clock);

    // Read by the application's clock, so that on a site with the control a stretch of maintenance
    // is timed by the clock the control sets.
    let access_clock = Arc::clone(&clock);
    let database_access: Arc<dyn DatabaseAccess> =
        Arc::new(FileDatabaseAccess::new(FileDatabaseAccessOptions {
            path: repository_root().join(&config.database_access_file),
            now: Arc::new(move || moment_of(&access_clock())),
            log: Arc::new(|fault| tracing::error!("{fault}")),
            read_file: None,
        }));
    if let Some(control) = test_control.as_mut() {
        control.switch_database_access_with(Arc::clone(&database_access));
    }

    Ok(Application {
        pool,
        config,
        mediator,
        validation,
        unit_of_work,
        event_store,
        clock,
        database_access,
        reader_check,
        breached_passwords,
        test_control,
        account_keys,
    })
}

/// The root of the checkout the site was built in, where the site's own files are, and what the
/// builds of the admin and the help write: the site's files (`assets`), the switch for database
/// access where the settings name it from where it is, and `dist`. Read from where it was built,
/// as the migrations are (migrate.rs), since the site is served from a checkout, and not installed
/// apart from it.
#[must_use]
pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

// reCAPTCHA where the settings give its keys. Where they do not, development among them, every
// reader is taken for a person, which is what the page did before there was a check at all; a
// deployment without the keys has an open form, so they belong on its checklist.
fn judging_readers(keys: Option<&RecaptchaKeys>) -> Result<Arc<dyn ReaderCheck>, Failure> {
    Ok(match keys {
        Some(keys) => Arc::new(Recaptcha {
            check: RecaptchaReaderCheck::new(
                &keys.secret_key,
                RECAPTCHA_SITE_VERIFY,
                recaptcha_reader_check::DEFAULT_WAIT,
            )?,
            site_key: keys.site_key.clone(),
        }),
        None => Arc::new(EveryReaderAPerson),
    })
}

// The check the page wants, over the one the infrastructure offers: the page asks what a reader
// is and shows the key, and reCAPTCHA answers the first and the settings hold the second.
struct Recaptcha {
    check: RecaptchaReaderCheck,
    site_key: String,
}

#[async_trait]
impl ReaderCheck for Recaptcha {
    async fn judge(&self, token: Option<&str>) -> Result<Judgement, Refused> {
        use recaptcha_reader_check::Judgement as Judged;
        Ok(match self.check.judge(token).await? {
            Judged::APerson => Judgement::APerson,
            Judged::NotAPerson => Judgement::NotAPerson,
            Judged::NoJudgement => Judgement::NoJudgement,
        })
    }

    fn site_key(&self) -> Option<&str> {
        Some(&self.site_key)
    }
}

// What a site with no keys for reCAPTCHA judges with: every reader a person, and no key to show,
// so that a page asks for no script from Google.
struct EveryReaderAPerson;

#[async_trait]
impl ReaderCheck for EveryReaderAPerson {
    async fn judge(&self, _token: Option<&str>) -> Result<Judgement, Refused> {
        Ok(Judgement::APerson)
    }

    fn site_key(&self) -> Option<&str> {
        None
    }
}

/// The handled requests, on the connection of the request `unit_of_work` is serving. On a site with
/// `control`, a scenario that says time has passed sets the clock requests are stamped by ahead of
/// the database's, and a request stamped by it is not from a clock gone wrong, so the database's now
/// is moved on with it.
///
/// A clock set back is not moved back with it. A request stamped by it is behind the database's
/// now already, and what the control makes an account with is stamped by the machine's clock
/// (`test_control.rs`), which is the database's: moving now back would refuse that as asked in the
/// future, and a scenario that set the clock into the past could make no account.
fn handled_requests(
    unit_of_work: &Arc<UnitOfWork>,
    control: Option<&TestControl>,
) -> Arc<PostgresHandledRequests> {
    let unit_of_work = Arc::clone(unit_of_work);
    Arc::new(match control {
        Some(control) => {
            let set_ahead = control.set_ahead();
            PostgresHandledRequests::with_clock_set_ahead(
                unit_of_work,
                Arc::new(move || set_ahead().max(0)),
            )
        }
        None => PostgresHandledRequests::new(unit_of_work),
    })
}

/// Gives the pages of accounts what they send: signing in, with a password and with Google, and
/// the profile the reader of a session is asked about, registering and confirming, asking for a
/// way back in and setting a new password, with their validators, asking for a link to set a
/// password on an account with none, changing one, changing the name, and asking to move to
/// another address, each with its validator, moving there and what a link to move is worth, asking
/// to forget the account, forgetting it and what a link to forget is worth, what a confirmation
/// link and a link to set a new password are worth, sending the link again, and telling the
/// administrator that a service a page needed could not be reached, registered with the
/// application's mediator over its event store, the links signed with the site's token signing
/// key, and the email queue, which seals with the accounts' keys and would write with `writer` and
/// send with `sender`, and with the passwords hashed as the control's are, and whether one has
/// been breached asked of what the application was built with
/// ([`Application::breached_passwords`]). On every site, since the pages are on every site; the
/// test control of a site given a token registers and confirms an account, and asks for a way back
/// in to one, by sending the same commands ([`give_the_control_accounts`]). The rest of an
/// account's operations come here from the control's as the pages that send them arrive (#1178).
///
/// What a registration queues is sent by the sending of the queue, which whatever serves the site
/// starts on a site given no token ([`the_email_queue_to_send`]).
///
/// # Errors
///
/// When any of the fifteen commands or the five queries already has a handler, or any of the seven
/// commands with a validator already has one, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_accounts_their_operations(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &config.administrator_email_address,
    ));
    let written = Arc::new(PostgresEmailsWritten::new(Arc::clone(unit_of_work)));
    let accounts = accounts_of(&application.event_store);
    let links = signed_links(config);
    let handled = handled_requests(unit_of_work, application.test_control.as_ref());
    let (passwords, _) = passwords_of(config);
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &config.account_email_address_hash_key,
        )),
    ));
    let parts = AccountParts {
        accounts,
        by_address,
        queue,
        written,
        links,
        handled,
        passwords,
    };
    give_the_passwords_their_operations(application, &parts)?;
    give_the_email_addresses_their_operations(application, &parts)?;
    give_signing_in_its_operations(application, &parts)
}

// What every operation of an account is handed, made once for all of them.
struct AccountParts {
    accounts: Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>>,
    by_address: Arc<AccountsByEmailAddress>,
    queue: Arc<PostgresEmailQueue>,
    written: Arc<PostgresEmailsWritten>,
    links: Arc<SignedLinks>,
    handled: Arc<PostgresHandledRequests>,
    passwords: Arc<ImportedPasswordHasher>,
}

// An account's profile, and its password and name: resetting, setting and changing them.
fn give_the_passwords_their_operations(
    application: &mut Application,
    parts: &AccountParts,
) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(AccountProfileHandler::new(Arc::clone(&parts.accounts)))?;
    application
        .mediator
        .handle_command(ResetPasswordHandler::new(ResettingWith {
            accounts: Arc::clone(&parts.accounts),
            by_address: Arc::clone(&parts.by_address) as _,
            addresses: Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
            queue: Arc::clone(&parts.queue) as _,
            written: Arc::clone(&parts.written) as _,
            handled: Arc::clone(&parts.handled) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .validation
        .register_command(ResetPasswordValidator)?;
    application
        .mediator
        .handle_query(WhatASetNewPasswordLinkIsWorthHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.links) as _,
            Arc::clone(&parts.handled) as _,
        ))?;
    application
        .mediator
        .handle_command(SetNewPasswordHandler::new(SettingWith {
            accounts: Arc::clone(&parts.accounts),
            links: Arc::clone(&parts.links) as _,
            passwords: Arc::clone(&parts.passwords) as _,
            handled: Arc::clone(&parts.handled) as _,
            transactions: Arc::clone(&application.unit_of_work) as _,
            breached: Arc::clone(&application.breached_passwords),
        }))?;
    application
        .validation
        .register_command(SetNewPasswordValidator)?;
    application
        .mediator
        .handle_command(AskToSetPasswordHandler::new(AskingToSetPasswordWith {
            accounts: Arc::clone(&parts.accounts),
            queue: Arc::clone(&parts.queue) as _,
            written: Arc::clone(&parts.written) as _,
            handled: Arc::clone(&parts.handled) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .mediator
        .handle_command(ChangePasswordHandler::new(ChangingWith {
            accounts: Arc::clone(&parts.accounts),
            passwords: Arc::clone(&parts.passwords) as _,
            queue: Arc::clone(&parts.queue) as _,
            transactions: Arc::clone(&application.unit_of_work) as _,
            breached: Arc::clone(&application.breached_passwords),
        }))?;
    application
        .validation
        .register_command(ChangePasswordValidator)?;
    application
        .mediator
        .handle_command(ChangeNameHandler::new(Arc::clone(&parts.accounts)))?;
    application
        .validation
        .register_command(ChangeNameValidator)?;
    Ok(())
}

// Moving an account to another email address, and forgetting it.
fn give_the_email_addresses_their_operations(
    application: &mut Application,
    parts: &AccountParts,
) -> Result<(), Refused> {
    application
        .mediator
        .handle_command(AskToChangeEmailAddressHandler::new(AskingToMoveWith {
            accounts: Arc::clone(&parts.accounts),
            by_address: Arc::clone(&parts.by_address) as _,
            addresses: Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
            passwords: Arc::clone(&parts.passwords) as _,
            queue: Arc::clone(&parts.queue) as _,
            written: Arc::clone(&parts.written) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .validation
        .register_command(AskToChangeEmailAddressValidator)?;
    application
        .mediator
        .handle_command(ChangeEmailAddressHandler::new(MovingWith {
            accounts: Arc::clone(&parts.accounts),
            addresses: Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
            queue: Arc::clone(&parts.queue) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .mediator
        .handle_query(WhatAMovingLinkIsWorthHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.links) as _,
        ))?;
    // No validator for asking to forget or for forgetting, since neither command has one: what
    // each carries is read where it is handled.
    let by_role = Arc::new(AccountsByRole::new(Arc::clone(&application.unit_of_work)));
    application
        .mediator
        .handle_command(AskToForgetAccountHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.queue) as _,
            Arc::clone(&parts.links) as _,
        ))?;
    application
        .mediator
        .handle_command(ForgetAccountHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.links) as _,
            Arc::clone(&by_role) as _,
        ))?;
    application
        .mediator
        .handle_query(WhatAForgettingLinkIsWorthHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.links) as _,
            by_role,
        ))?;
    Ok(())
}

// Signing in, with a password or by Google, registering, and confirming an email address.
fn give_signing_in_its_operations(
    application: &mut Application,
    parts: &AccountParts,
) -> Result<(), Refused> {
    application.mediator.handle_command(SignInHandler::new(
        Arc::clone(&parts.accounts),
        Arc::clone(&parts.by_address) as _,
        Arc::clone(&parts.passwords) as _,
    ))?;
    // The way in by Google sends it, on a site given Google's credentials, and so does the test
    // control, which makes an account with no password by it.
    application
        .mediator
        .handle_command(SignInWithGoogleHandler::new(SigningInWithGoogleWith {
            accounts: Arc::clone(&parts.accounts),
            by_address: Arc::clone(&parts.by_address) as _,
            by_google: Arc::new(AccountsByGoogleAccount::new(
                Arc::clone(&application.unit_of_work),
                &application.config.account_email_address_hash_key,
            )),
            addresses: Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
        }))?;
    application
        .mediator
        .handle_command(RegisterAccountHandler::new(RegisteringWith {
            accounts: Arc::clone(&parts.accounts),
            by_address: Arc::clone(&parts.by_address) as _,
            addresses: Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
            queue: Arc::clone(&parts.queue) as _,
            written: Arc::clone(&parts.written) as _,
            handled: Arc::clone(&parts.handled) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .validation
        .register_command(RegisterAccountValidator)?;
    // No validator, since the command has none: what it carries is the page's, read from a link
    // judged sound, and never anything a reader typed.
    application
        .mediator
        .handle_command(SendConfirmationLinkAgainHandler::new(SendingAgainWith {
            accounts: Arc::clone(&parts.accounts),
            queue: Arc::clone(&parts.queue) as _,
            written: Arc::clone(&parts.written) as _,
            handled: Arc::clone(&parts.handled) as _,
            links: Arc::clone(&parts.links) as _,
        }))?;
    application
        .mediator
        .handle_query(WhatAConfirmationLinkIsWorthHandler::new(
            Arc::clone(&parts.accounts),
            Arc::clone(&parts.links) as _,
        ))?;
    application
        .mediator
        .handle_command(ConfirmEmailAddressHandler::new(ConfirmingWith {
            accounts: Arc::clone(&parts.accounts),
            links: Arc::clone(&parts.links) as _,
            passwords: Arc::clone(&parts.passwords) as _,
            handled: Arc::clone(&parts.handled) as _,
            transactions: Arc::clone(&application.unit_of_work) as _,
            breached: Arc::clone(&application.breached_passwords),
        }))?;
    application
        .validation
        .register_command(ConfirmEmailAddressValidator)?;
    // No validator, since the command has none: the service it names is the page's, never
    // anything a reader typed.
    application
        .mediator
        .handle_command(ReportUnreachableServiceHandler::new(
            Arc::clone(&parts.queue) as _,
            Arc::clone(&parts.written) as _,
            application.config.administrator_email_address.clone(),
        ))
}

/// What the sign in page keeps besides the account: the sessions, the attempts at signing in and
/// the askings for a way back in kept in Postgres, each written in a transaction of the page's
/// own on the application's unit of work, and the proxies whose word is taken for where an
/// attempt came from.
///
/// # Panics
///
/// Where one of the proxies the settings say to believe is neither an address nor a range, which
/// the loader of the site's settings refuses before anything is built.
#[must_use]
pub fn signing_in(application: &Application) -> SigningIn {
    let unit_of_work = &application.unit_of_work;
    SigningIn {
        sessions: Arc::new(PostgresSessions::new(Arc::clone(unit_of_work))),
        failed_sign_ins: Arc::new(PostgresFailedSignIns::new(Arc::clone(unit_of_work))),
        transactions: Arc::clone(unit_of_work) as _,
        believed: Believed::of(&application.config.trusted_proxies),
        askings: Arc::new(PostgresPasswordResetAskings::new(Arc::clone(unit_of_work))),
    }
}

// Google's sign-in as the way in by Google wants it, over the OpenID Connect client the
// infrastructure offers. Its refusals are passed on as they are, Google being unreachable among
// them, which is the one the way in tells a reader of.
struct GoogleAsASignIn(GoogleOpenIdConnect);

#[async_trait]
impl GoogleSignIn for GoogleAsASignIn {
    fn where_to_send(&self, asking: Asking<'_>) -> Result<String, Failure> {
        self.0.where_to_send(GoogleAsking {
            redirect_uri: asking.redirect_uri,
            state: asking.state,
            nonce: asking.nonce,
            code_challenge: asking.code_challenge,
        })
    }

    async fn who_came_back(&self, returned: Returned<'_>) -> Result<GoogleIdentity, Failure> {
        let claims = self
            .0
            .who_came_back(GoogleReturned {
                code: returned.code,
                code_verifier: returned.code_verifier,
                redirect_uri: returned.redirect_uri,
                nonce: returned.nonce,
            })
            .await?;
        Ok(GoogleIdentity {
            subject: claims.subject,
            email_address: claims.email_address,
            email_address_verified: claims.email_address_verified,
            name: claims.name,
        })
    }
}

/// The way in by Google, where the site has been given Google's credentials, and nothing where it
/// has not: without them there is nothing to send a reader to Google with. Google is asked where
/// the settings say it answers, which is its own unless the site has the test control and the
/// specs stand another in its place. A reader signed in by it is given a session where the sign in
/// page gives one (`signing_in`), and the cookie they are sent to Google with is signed with the
/// site's secret for its cookies.
///
/// # Errors
///
/// The client for Google's sign-in failing to be made.
pub fn google_routes(
    application: &Application,
    signing_in: &SigningIn,
) -> Result<Option<Arc<GoogleRoutes>>, Failure> {
    let config = &application.config;
    let Some(credentials) = config.google.clone() else {
        return Ok(None);
    };
    let google = GoogleOpenIdConnect::new(credentials, config.google_endpoints.clone())?;
    Ok(Some(Arc::new(GoogleRoutes {
        google: Arc::new(GoogleAsASignIn(google)),
        sessions: Arc::clone(&signing_in.sessions),
        transactions: Arc::clone(&signing_in.transactions),
        cookie_secret: config.session_cookie_secret.clone(),
    })))
}

/// Gives the test control of a site given a token what it makes accounts with, over the
/// application's event store, with the email queue, which seals with the accounts' keys and would
/// write with `writer` and send with `sender`. Registering, confirming, asking for a way back in,
/// asking to forget and forgetting are the pages', and are on every site
/// ([`give_the_accounts_their_operations`]), so they are given first, and so is signing in with
/// Google, the one way an account with no password is made. The control makes an account, asks one
/// to forget itself, forgets one, and asks for a way back in to one, by sending those, registering
/// and confirming, as the site's own pages send them, and finds the link the registering queued,
/// what else is queued, whether an address has an account, and whether a password is an account's,
/// brings an account over as the import did, records emails as written to an account, gives an
/// account a role or takes one away, and starts a session for one in the sessions the site keeps,
/// through what it is handed here. Nothing is done to a site given no token, whose mediator gets
/// no handler that nothing would send.
///
/// The writer and the sender are those the site is served with, which what serves it chooses, as it
/// chooses them for the error report ([`report_failures`]). A site given a token never sends the
/// queue ([`the_email_queue_to_send`]), so a scenario finds what was queued in the queue. Whether a
/// password has been breached is asked of the control's stand-in, which the application was built
/// with ([`Application::breached_passwords`]), and which says none is unless Have I Been Pwned has
/// been taken down. The passwords are hashed and checked today's way, and as imported for an
/// account brought over by the import, with the imported passwords' salt from the settings. Without
/// the salt an account brought over matches no password, and none can be brought over.
///
/// # Errors
///
/// When signing in with Google already has a handler, or the mediator has been shared and takes no
/// more.
pub fn give_the_control_accounts(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let Some(control) = application.test_control.as_mut() else {
        return Ok(());
    };
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let accounts = accounts_of(&application.event_store);
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &config.account_email_address_hash_key,
        )),
    ));
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &config.administrator_email_address,
    ));
    let written = Arc::new(PostgresEmailsWritten::new(Arc::clone(unit_of_work)));
    let (passwords, sha1) = passwords_of(config);

    control.find_accounts_with(Arc::new(KeptAccounts {
        unit_of_work: Arc::clone(unit_of_work),
        accounts,
        by_address,
        addresses: KeyedEmailAddressHasher::new(&config.account_email_address_hash_key),
        queue,
        passwords,
        sha1,
        written,
        sessions: Arc::new(PostgresSessions::new(Arc::clone(unit_of_work))),
        log: PostgresLogTable::new(application.pool.clone()),
    }));
    Ok(())
}

/// Gives the test control of a site given a token what it makes tournaments, their players, blocks
/// and games, their commentaries and comments, their teams and their teams' players, and their
/// managers' notes. It registers no operation of its own: what it sends is registered where the
/// site's own pages and dialogs send it from. Creating and updating a tournament are the admin's,
/// on every site ([`give_the_admin_its_tournaments`]), as adding, editing and deleting a note are
/// ([`give_the_admin_its_notes`]), starting a commentary and adding, editing and deleting a comment
/// are a tournament's public pages' ([`give_the_notes_and_commentaries_their_operations`]), and
/// archiving and restoring a tournament, adding a block, a Swiss and a knockout to one, archiving,
/// restoring and moving a competition, adding a player, a team, a team's player and a test,
/// archiving a team and a player, entering a player in a competition and withdrawing one, and
/// adding, correcting, archiving and withdrawing a game are the API's
/// ([`give_the_api_its_operations`]). It is given what a competition holds and a tournament's notes
/// too, to say them as plain data. The control sends those as the site's own pages and dialogs send
/// them, as the account a scenario names, which it finds by what it was given to find accounts
/// with, so it has the routes for them only where it was given that too. Nothing is done to a site
/// given no token.
///
/// # Errors
///
/// None, since it registers nothing with the mediator; it answers as the other `give_the_`
/// functions do, so that the site puts them together alike.
pub fn give_the_control_tournaments(application: &mut Application) -> Result<(), Refused> {
    let Some(control) = application.test_control.as_mut() else {
        return Ok(());
    };
    control.make_tournaments();
    control.say_what_tournaments_hold_with(Arc::new(KeptTournaments {
        unit_of_work: Arc::clone(&application.unit_of_work),
        tournaments: tournaments_of(&application.event_store),
        competitions: competitions_of(&application.event_store),
        notes: notes_of(&application.event_store),
        headings: ManagerNotesByTournament::new(Arc::clone(&application.unit_of_work)),
        pool: application.pool.clone(),
    }));
    Ok(())
}

/// Gives the sitemap (sitemap.rs) what it asks: the addresses of a website's tournaments,
/// registered with the application's mediator over the read model of the tournaments of each
/// website. On every site, since the sitemap is on every site that serves it.
///
/// # Errors
///
/// When the query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_sitemap_its_operations(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(AddressesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Gives the admin's first page what it asks of `/api/site` (api/site.rs): the tournaments and the
/// years of the account the reader is signed in to, registered with the application's mediator over
/// the read model of the tournaments of each account, as that account loaded from the event store
/// asks them, and the names of a website's tournaments, over the read model of the tournaments of
/// each website (`my_tournaments.feature`). On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the three queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_admin_its_lists(application: &mut Application) -> Result<(), Refused> {
    let by_account = Arc::new(TournamentsByAccount::new(Arc::clone(
        &application.unit_of_work,
    )));
    let accounts = accounts_of(&application.event_store);
    application
        .mediator
        .handle_query(TournamentsOfAccountHandler::new(
            Arc::clone(&by_account) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TournamentYearsOfAccountHandler::new(by_account, accounts))?;
    application
        .mediator
        .handle_query(TournamentNamesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Gives the API and the admin what they change of a tournament's teams and tests
/// (`api/v1/teams_corrected.rs` and api/site/teams.rs) and the list of its competitions
/// (api/site/competitions.rs): a team, a team's player and the name the
/// world rankings know that player by, each with its validator, and a test, with its validator,
/// whose teams are not changed once it has games, which are asked of the games its competitions
/// keep, as is whether a test listed has any (`tournament_teams.feature`). On every site, since the
/// routes are on every site.
///
/// # Errors
///
/// When any of the five operations already has a handler, or any of the four commands a validator,
/// or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_teams(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        competitions_of(&application.event_store),
    ));
    application.mediator.handle_command(UpdateTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(UpdateTeamValidator)?;
    application
        .mediator
        .handle_command(UpdateTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(UpdateTeamPlayerValidator)?;
    application
        .mediator
        .handle_command(ChangeTeamPlayerWorldRankingNameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(ChangeTeamPlayerWorldRankingNameValidator)?;
    application.mediator.handle_command(UpdateTestHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&games),
    ))?;
    application
        .validation
        .register_command(UpdateTestValidator)?;
    application
        .mediator
        .handle_query(CompetitionsOfTournamentHandler::new(
            tournaments,
            accounts,
            games,
        ))
}

/// Gives the API and the admin what they ask and change of a tournament's competitions
/// (`api/v1/competition_changes.rs` and api/site/competitions.rs): the names the website's competitions go by, over the read model
/// the website is searched by; a block, a knockout and a Swiss changed, each with its validator,
/// over the games their competitions keep, since whether one may stop or start being Advantage
/// turns on whether it has any; a competition's players and its games listed, several players
/// entered at once and what a player carries forward changed, each with its validator, over the
/// competitions of the event store (competitions.feature, `competition_players.feature`); and a
/// test's teams with their players. On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the nine operations already has a handler, or any of the five commands a
/// validator, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_competitions(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        Arc::clone(&competitions),
    ));
    application
        .mediator
        .handle_query(CompetitionNamesOfWebsiteHandler::new(Arc::new(
            SearchByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))?;
    application
        .mediator
        .handle_command(UpdateBlockHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(UpdateBlockValidator)?;
    application
        .mediator
        .handle_command(UpdateKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(UpdateKnockoutValidator)?;
    application
        .mediator
        .handle_command(UpdateSwissHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            games,
        ))?;
    application
        .validation
        .register_command(UpdateSwissValidator)?;
    application
        .mediator
        .handle_query(PlayersOfCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(EnterPlayersHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(EnterPlayersValidator)?;
    application
        .mediator
        .handle_command(ChangeCarryForwardHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(ChangeCarryForwardValidator)?;
    application
        .mediator
        .handle_query(GamesOfCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            competitions,
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTestHandler::new(tournaments, accounts))
}

/// Gives the API what it asks and changes of a tournament's notes (`api/v1/manager_notes.rs`),
/// which the admin asks and changes them through too: the notes listed, over the read model of each
/// tournament's notes; one added, with its validator, over the notes of the event store and that
/// read model, which says the titles taken; and one opened to edit it, edited, with its validator,
/// and deleted, over the notes of the event store (`manager_notes.feature`). On every site, since
/// the routes are on every site; the test control of a site given a token adds, edits and deletes
/// notes through them too.
///
/// # Errors
///
/// When any of the five operations already has a handler, or the addition or the edit a validator,
/// or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_notes(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let notes = notes_of(&application.event_store);
    application
        .mediator
        .handle_command(AddManagerNoteHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
            Arc::new(ManagerNotesByTournament::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .validation
        .register_command(AddManagerNoteValidator)?;
    application
        .mediator
        .handle_query(ManagerNotesOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::new(ManagerNotesByTournament::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(ManagerNoteToEditHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
        ))?;
    application
        .mediator
        .handle_command(EditManagerNoteHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
        ))?;
    application
        .validation
        .register_command(EditManagerNoteValidator)?;
    application
        .mediator
        .handle_command(DeleteManagerNoteHandler::new(tournaments, accounts, notes))
}

/// Gives the admin what an administrator reads and clears (api/site/administrator.rs): every key
/// that works, over the keys of the read model; the server's log read and pruned, over the copy of
/// it kept in Postgres; and the tournaments played in countries the world rankings' lists do not
/// name (administrator.feature). The lists are the test control's on a site given a token, which
/// name none until a scenario says which, and on any other those the repository keeps, read once as
/// the site starts. On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the four operations already has a handler, or the mediator has been shared and takes
/// no more, and `WorldRankingCountries.UnreadableRow` or `WorldRankingCountries.Unreadable` where
/// the repository's lists cannot be read.
///
/// # Panics
///
/// Never in practice: only where the domain's tables of countries make no countries, as
/// `FileWorldRankingCountries::parse` says.
pub fn give_the_admin_its_administration(application: &mut Application) -> Result<(), Refused> {
    let accounts = accounts_of(&application.event_store);
    let lists: Arc<dyn WorldRankingCountries> = match application.test_control.as_mut() {
        Some(control) => {
            let listed = Arc::new(ListedCountries::default());
            control.list_countries_with(Arc::clone(&listed));
            listed
        }
        None => Arc::new(world_ranking_countries_kept()?),
    };
    let log = Arc::new(PostgresServerLog::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(ApiKeysOfEveryAccountHandler::new(
            Arc::clone(&accounts),
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application.mediator.handle_query(LogEntriesHandler::new(
        Arc::clone(&accounts),
        Arc::clone(&log) as _,
    ))?;
    application
        .mediator
        .handle_command(PruneLogHandler::new(Arc::clone(&accounts), log))?;
    application
        .mediator
        .handle_query(TournamentsInUnlistedCountriesHandler::new(
            accounts,
            Arc::new(TournamentsByWebsite::new(Arc::clone(
                &application.unit_of_work,
            ))),
            lists,
        ))
}

/// Every operation of the site's that is handed nothing of the site's own, registered with its
/// mediator: what the site is served with, and what the administrator's programs that ask the
/// application, such as the export, are given, so that the two are one list.
///
/// # Errors
///
/// Where an operation is registered twice, as each `give_` says.
pub fn give_the_site_its_operations(application: &mut Application) -> Result<(), Refused> {
    give_the_api_its_operations(application)
        .and_then(|()| give_the_sitemap_its_operations(application))
        .and_then(|()| give_the_home_page_its_operations(application))
        .and_then(|()| give_the_search_its_operations(application))
        .and_then(|()| give_the_tournament_pages_their_operations(application))
        .and_then(|()| give_the_notes_and_commentaries_their_operations(application))
        .and_then(|()| give_the_help_its_search(application))
        .and_then(|()| give_the_api_keys_their_operations(application))
        .and_then(|()| give_the_admin_its_lists(application))
        .and_then(|()| give_the_admin_its_players(application))
        .and_then(|()| give_the_admin_its_teams(application))
        .and_then(|()| give_the_admin_its_competitions(application))
        .and_then(|()| give_the_admin_its_notes(application))
        .and_then(|()| give_the_admin_its_administration(application))
}

/// What the export of the tournaments asks besides what the site does: the marks of each
/// tournament of a website, which say which tournaments have changed since the last run
/// (`export_tournaments_cli.feature`). No page asks for them, so the site is not given them.
///
/// # Errors
///
/// Where they are registered already.
pub fn give_the_export_its_operations(application: &mut Application) -> Result<(), Refused> {
    let by_website = Arc::new(TournamentsByWebsite::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(TournamentFingerprintsHandler::new(by_website))
}

/// Gives the admin what its pages of accounts send: the accounts holding a role listed, a role
/// given by an email address with its validator, and a role taken away (accounts.feature), over the
/// accounts of the event store and the read models that find them by role and by address; and when
/// an account may next ask for emergency access, and the asking itself
/// (`in_case_of_emergency.feature`), over what the site has written and the email queue, which
/// seals with the accounts' keys and would write with `writer` and send with `sender`, to the
/// emergency contacts the settings name. On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the five operations already has a handler, giving a role a validator, or the
/// mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_accounts(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let accounts = accounts_of(&application.event_store);
    let by_role = Arc::new(AccountsByRole::new(Arc::clone(unit_of_work)));
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &config.account_email_address_hash_key,
        )),
    ));
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &config.administrator_email_address,
    ));
    let written = Arc::new(PostgresEmailsWritten::new(Arc::clone(unit_of_work)));
    let contacts = config.emergency_contact_email_addresses.clone();
    application
        .mediator
        .handle_query(AccountsWithRoleHandler::new(
            Arc::clone(&accounts),
            Arc::clone(&by_role) as _,
        ))?;
    application.mediator.handle_command(AddRoleHandler::new(
        Arc::clone(&accounts),
        by_address as Arc<dyn FindsConfirmedAccountByAddress>,
    ))?;
    application.validation.register_command(AddRoleValidator)?;
    application
        .mediator
        .handle_command(RemoveRoleHandler::new(Arc::clone(&accounts), by_role))?;
    application
        .mediator
        .handle_query(WhenEmergencyAccessMayBeAskedAgainHandler::new(
            Arc::clone(&written) as _,
        ))?;
    application
        .mediator
        .handle_command(AskForEmergencyAccessHandler::new(
            accounts, queue, written, contacts,
        ))
}

// The code the repository's lists of countries are refused with where a file of them cannot be
// read at all, as against a row of one that cannot (`UNREADABLE_ROW`).
const UNREADABLE_LISTS: &str = "WorldRankingCountries.Unreadable";

// The countries the world rankings' lists name, read from where the repository keeps the lists,
// since a deploy builds in the repository.
fn world_ranking_countries_kept() -> Result<FileWorldRankingCountries, Refused> {
    let folder = repository_root()
        .join("src")
        .join("infrastructure")
        .join("world-rankings")
        .join("events");
    let read = |file: &str| {
        std::fs::read_to_string(folder.join(file)).map_err(|failure| {
            Refused::new(
                UNREADABLE_LISTS,
                format!("{file} could not be read: {failure}"),
            )
        })
    };
    FileWorldRankingCountries::parse(WorldRankingCountryFiles {
        ac_countries: &read("ac-world-ranking-countries.csv")?,
        gc_events: &read("gc-world-ranking-events.csv")?,
    })
}

/// Gives the admin what it asks of a tournament found by its address (`api/site/at_address.rs`),
/// and the API the tournament it creates (`api/v1/create_tournament.rs`): a tournament created,
/// with its validator; the tournament to change and changing it, with the update's validator; the
/// tournament, a competition of it and a team of it as their pages show them; and every event kept
/// of it, registered with the application's mediator over its event store and the read model of
/// addresses (`tournament_at_address.feature`, `create_tournament.feature`). A tournament is
/// created at the first address nobody has had, and an update moves one there when it changes its
/// year or its sport; the administrator is told of one that is notable or looks like a test, in the
/// email queue, which seals with the accounts' keys and would write with `writer` and send with
/// `sender`, as for the accounts. An administrator's judgements of a tournament are given here too,
/// since they change it and email its managers through the same queue: its notable status removed,
/// and a test tournament deleted (`administrator_actions.feature`). So is anonymising the players
/// a person asked to have their name taken off (`anonymise_players.feature`). On every site, since the routes
/// are on every site; the test control of a site given a token creates and updates tournaments
/// through them too.
///
/// # Errors
///
/// When any of the ten operations already has a handler, the creation, the update or the
/// anonymising a validator, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_tournaments(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let accounts = accounts_of(&application.event_store);
    let tournaments = tournaments_of(&application.event_store);
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let competitions = competitions_of(&application.event_store);
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &application.config.administrator_email_address,
    ));
    application
        .mediator
        .handle_command(CreateTournamentHandler::new(TournamentsWith {
            tournaments: Arc::clone(&tournaments),
            accounts: Arc::clone(&accounts),
            addresses: Arc::clone(&addresses) as _,
            queue: Arc::clone(&queue) as _,
            administrator_email_address: application.config.administrator_email_address.clone(),
        }))?;
    application
        .validation
        .register_command(CreateTournamentValidator)?;
    application
        .mediator
        .handle_command(UpdateTournamentHandler::new(TournamentsWith {
            tournaments: Arc::clone(&tournaments),
            accounts: Arc::clone(&accounts),
            addresses: Arc::clone(&addresses) as _,
            queue: Arc::clone(&queue) as _,
            administrator_email_address: application.config.administrator_email_address.clone(),
        }))?;
    application
        .validation
        .register_command(UpdateTournamentValidator)?;
    application
        .mediator
        .handle_query(TournamentToChangeHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TournamentPageHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(EventsOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
            Arc::new(PostgresTournamentEvents::new(Arc::clone(unit_of_work))),
        ))?;
    application
        .mediator
        .handle_query(CompetitionPageHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
            Arc::new(GamesKeptByCompetitions::new(
                Arc::clone(&tournaments),
                competitions,
            )),
        ))?;
    application
        .mediator
        .handle_command(AnonymisePlayersHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            anonymisings_of(&application.event_store),
            Arc::new(WritingAnonymising::new(Arc::clone(unit_of_work))),
        ))?;
    application
        .validation
        .register_command(AnonymisePlayersValidator)?;
    give_the_admin_its_anonymisings(application, &accounts)?;
    application
        .mediator
        .handle_command(RemoveNotableStatusHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&addresses) as _,
            Arc::clone(&queue) as _,
        ))?;
    application
        .mediator
        .handle_command(DeleteTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            queue,
        ))?;
    application
        .mediator
        .handle_query(TeamPageHandler::new(tournaments, addresses, accounts))
}

/// Gives the admin and the API what they ask to change of a tournament's players
/// (api/site/players.rs and `api/v1/tournament_players.rs`): adding
/// several at once, pairing two, correcting one and changing their world ranking name alone, each
/// with its validator, registered with the application's mediator over its event store
/// (`tournament_players.feature`). Listing them, and archiving one, which the test control sends,
/// are the API's ([`give_the_api_its_operations`]). On every site, since the routes are on every
/// site.
///
/// # Errors
///
/// When any of the four commands already has a handler or a validator, or the mediator has been
/// shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_players(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application.mediator.handle_command(AddPlayersHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(AddPlayersValidator)?;
    application.mediator.handle_command(AddPairHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddPairValidator)?;
    application
        .mediator
        .handle_command(UpdatePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(UpdatePlayerValidator)?;
    application
        .mediator
        .handle_command(ChangePlayerWorldRankingNameHandler::new(
            tournaments,
            accounts,
        ))?;
    application
        .validation
        .register_command(ChangePlayerWorldRankingNameValidator)
}

/// Gives the home page (public/home.rs) what it asks: the recent results and the upcoming
/// tournaments, the tournaments at the addresses the reader's device visited lately, and the
/// tournaments from one day to another that its filter's days lead to
/// (`public/tournaments_in_days.rs`), registered with the application's mediator over the read
/// model of the tournaments of each website. On every site, since the home page is on every site.
/// The years there are tournaments in, which the home page asks too, and the tournaments of a
/// year's month, which a year's page asks (public/year.rs), are registered once, with the API
/// keys page's operations, since a query takes one handler and the API keys page asks them as
/// well.
///
/// # Errors
///
/// When any of the four queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_home_page_its_operations(application: &mut Application) -> Result<(), Refused> {
    let by_website = Arc::new(TournamentsByWebsite::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(RecentResultsHandler::new(Arc::clone(&by_website) as _))?;
    application
        .mediator
        .handle_query(UpcomingTournamentsHandler::new(Arc::clone(&by_website) as _))?;
    application
        .mediator
        .handle_query(TournamentsAtAddressesHandler::new(
            Arc::clone(&by_website) as _
        ))?;
    application
        .mediator
        .handle_query(TournamentsInDaysHandler::new(by_website))
}

/// Gives the searches of the website what they ask: the tournaments, players and competitions
/// found by their names (public/search.rs), the players alone (`public/website_players.rs`), and
/// a player with the tournaments they are in (`public/website_player.rs`), and what players
/// already added represent, as the admin's player dialog offers it as it is typed
/// (api/site/offered.rs), registered with the application's mediator over the read model kept for
/// searching. On every site, since the search box is in the header of every page and the
/// navigation leads to the players on every site.
///
/// # Errors
///
/// When any of the four queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_search_its_operations(application: &mut Application) -> Result<(), Refused> {
    let searched = Arc::new(SearchByWebsite::new(Arc::clone(&application.unit_of_work)));
    application
        .mediator
        .handle_query(SearchHandler::new(Arc::clone(&searched) as _))?;
    application
        .mediator
        .handle_query(SearchPlayersOfWebsiteHandler::new(
            Arc::clone(&searched) as _
        ))?;
    application
        .mediator
        .handle_query(PlayerOfWebsiteHandler::new(Arc::clone(&searched) as _))?;
    // Found in what the search keeps, which is every website's, as an administrator looks for
    // whom to anonymise (`players_to_anonymise.feature`).
    application
        .mediator
        .handle_query(PlayersToAnonymiseHandler::new(
            accounts_of(&application.event_store),
            Arc::clone(&searched) as _,
        ))?;
    application
        .mediator
        .handle_query(RepresentingMatchingHandler::new(searched))
}

/// Gives the pages of a tournament a reader follows (public/tournament.rs, public/players.rs,
/// public/player.rs, `public/competition_pages.rs`) what they ask: a tournament's games, its
/// players, each player's own page, each block's, knockout's, Swiss's and test's, its teams'
/// summary and each group's, registered with the application's mediator over the read models of the
/// tournaments by address, of their pages, of their competitions' games, and of their notes and
/// commentaries, which the section bar is drawn from. On every site, since a tournament's pages are
/// on every site. The other sections' pages add theirs here as they arrive.
///
/// # Errors
///
/// When a query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_tournament_pages_their_operations(
    application: &mut Application,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(unit_of_work)));
    let notes = Arc::new(ManagerNotesByTournament::new(Arc::clone(unit_of_work)));
    let commentaries = Arc::new(CommentariesByTournament::new(Arc::clone(unit_of_work)));
    let games = Arc::new(CompetitionGames::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_query(GamesOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicPlayerOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicBlockOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicSwissOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicKnockoutOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicTestOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicTeamSummaryOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicRankingsOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::new(TournamentRankingsKept::new(Arc::clone(unit_of_work))) as _,
            Arc::clone(&games) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicGroupOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            games,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicPlayersOfTournamentHandler::new(
            addresses,
            pages,
            notes,
            commentaries,
        ))
}

/// Gives a tournament's pages of its notes and commentaries what they read (public/notes.rs,
/// public/note.rs, public/commentaries.rs): a tournament's notes, one of them, its commentaries and
/// one of them, by the names of their writers, for a reader, registered with the application's
/// mediator over the read models of the tournaments by address, of what each tournament's pages
/// show, of its notes and commentaries, and of the accounts' names; and starting a commentary,
/// changing its title, and adding, editing and deleting a comment, with their validators. On every
/// site, since the pages are on every site.
///
/// # Errors
///
/// When an operation already has a handler, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_notes_and_commentaries_their_operations(
    application: &mut Application,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(unit_of_work)));
    let notes = Arc::new(ManagerNotesByTournament::new(Arc::clone(unit_of_work)));
    let commentaries = Arc::new(CommentariesByTournament::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_query(PublicManagerNotesOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicManagerNoteOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicCommentariesOfTournamentHandler::new(
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicCommentaryOfTournamentHandler::new(
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
            addresses,
            pages,
            notes,
            Arc::clone(&commentaries) as _,
        ))?;
    give_the_commentaries_their_commands(application, commentaries)
}

// Starting a commentary, changing its title, and adding, editing and deleting a comment, as the
// pages of the commentaries send them, registered with the application's mediator over its event
// store, with their validators. A commentary is started, or given a title, that none of the
// tournament's others has, as `listed`, the read model of commentaries, says. The test control
// sends the same, as the account a scenario names.
fn give_the_commentaries_their_commands(
    application: &mut Application,
    listed: Arc<CommentariesByTournament>,
) -> Result<(), Refused> {
    let accounts = accounts_of(&application.event_store);
    let tournaments = tournaments_of(&application.event_store);
    let commentaries = Arc::new(AggregateRepository::new(
        Arc::clone(&application.event_store),
        |id: CommentaryId, events: &[Event]| {
            Commentary::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ));
    application
        .mediator
        .handle_command(StartCommentaryHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
            Arc::clone(&listed) as _,
        ))?;
    application
        .validation
        .register_command(StartCommentaryValidator)?;
    application
        .mediator
        .handle_command(ChangeCommentaryTitleHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
            listed,
        ))?;
    application
        .validation
        .register_command(ChangeCommentaryTitleValidator)?;
    application.mediator.handle_command(AddCommentHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&commentaries),
    ))?;
    application
        .validation
        .register_command(AddCommentValidator)?;
    application
        .mediator
        .handle_command(EditCommentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
        ))?;
    application
        .validation
        .register_command(EditCommentValidator)?;
    // No validator, since the command has none: what it carries is read where it is handled.
    application
        .mediator
        .handle_command(DeleteCommentHandler::new(
            tournaments,
            accounts,
            commentaries,
        ))
}

/// Gives the help its search: searching the help, registered with the application's mediator over
/// the index kept in Postgres, which the panel at the top of the help asks by the API and by its
/// form (`help_search.feature`). On every site, since the help is on every site.
///
/// # Errors
///
/// When the query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_help_its_search(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(SearchHelpHandler::new(Arc::new(
            PostgresHelpSearchIndex::new(Arc::clone(&application.unit_of_work)),
        )))
}

// What `/api/v1` reads for apps beside the year's tournaments, registered apart from what it changes
// and called first by `give_the_api_its_operations`: what a key may do in a tournament, over the
// keys that work and the part each account has in each tournament; a tournament and a competition
// of one, over the read model of what is in each; a competition's games and its standings, over
// that read model, those of the tournaments' pages, which say who played, and of the competitions'
// games and their standings; the tournaments archived, over the read model of those; and the
// tournaments that changed year, over the read model of the years each has been in.
fn give_the_api_its_reads(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(TournamentsChangedYearHandler::new(Arc::new(
            TournamentYearChanges::new(Arc::clone(&application.unit_of_work)),
        )))?;
    application
        .mediator
        .handle_query(TournamentsArchivedHandler::new(Arc::new(
            ArchivedTournaments::new(Arc::clone(&application.unit_of_work)),
        )))?;
    let contents: Arc<dyn ContentsOfTournaments> = Arc::new(TournamentContents::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(TournamentForAppsHandler::new(Arc::clone(&contents)))?;
    application
        .mediator
        .handle_query(CompetitionOfTournamentForAppsHandler::new(Arc::clone(
            &contents,
        )))?;
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(
        &application.unit_of_work,
    )));
    application.mediator.handle_query(GamesForAppsHandler::new(
        Arc::clone(&contents),
        Arc::clone(&pages) as _,
        Arc::new(CompetitionGames::new(Arc::clone(&application.unit_of_work))),
    ))?;
    application
        .mediator
        .handle_query(PlayersForAppsHandler::new(
            Arc::clone(&contents),
            Arc::clone(&pages) as _,
            Arc::new(CompetitionGames::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application
        .mediator
        .handle_query(StandingsForAppsHandler::new(
            contents,
            pages,
            Arc::new(CompetitionStandings::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(WhatAKeyMayDoInTournamentHandler::new(
            IdentifyApiKeyHandler::new(
                Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
                Arc::new(CryptoApiKeys),
            ),
            Arc::new(TournamentsByAccount::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(WhatAReaderMayDoInTournamentHandler::new(Arc::new(
            TournamentsByAccount::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Makes the help searchable from the pages of the languages `tags` that the build wrote under
/// `directory`, as the site starts: again only where the help is not the one it was last made
/// from, and in a transaction, so that a reader searching meanwhile finds the old pages or the new
/// ones and never some of each. Answers whether it was made again.
///
/// A failure is the caller's to tell and to go no further with: the help is read from its files,
/// and the site works without being able to search it.
///
/// # Errors
///
/// `HelpSearchIndex.Unreadable` where the help cannot be read, and the index's own failure.
pub async fn make_the_help_searchable(
    unit_of_work: &Arc<UnitOfWork>,
    directory: PathBuf,
    tags: Vec<String>,
) -> Result<bool, Failure> {
    let pages = help_pages_to_search_in(directory, move || tags.clone());
    let index = PostgresHelpSearchIndex::new(Arc::clone(unit_of_work));
    unit_of_work
        .in_transaction(|| async {
            make_help_search_index(&pages, &index, &Sha256HelpFingerprinter).await
        })
        .await
}

/// Gives the routes of `/api/site` (api/site.rs) and `/api/v1` (api/v1.rs) what they send: changing
/// a key's limits, registered with the application's mediator over its event store and the keys
/// that work, with its validator; knowing who a key an app sends belongs to, over the keys that
/// work, by the hash the site makes of a key; and a year's tournaments for an app, over the
/// tournaments of each website; a tournament archived and restored, and its competitions added,
/// moved, archived and restored, with the validators of adding a block, a Swiss and a knockout and
/// of moving one; its scorers and managers made, taken off and listed, with the validators of the
/// two that are made; its players, its teams and their players added, moved, archived, restored and
/// listed, with the validators of adding and moving each; its tests added, with the validator of
/// adding one; its competitions' players entered, moved, withdrawn, taken back and removed, with
/// the validator of moving one; and their games added, corrected, moved, archived, restored,
/// withdrawn and taken back, with the validators of adding, correcting and moving one. On every
/// site, since the routes are on every site.
///
/// # Errors
///
/// When an operation already has a handler or a validator, or the mediator has been shared and
/// takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_api_its_operations(application: &mut Application) -> Result<(), Refused> {
    give_the_api_its_reads(application)?;
    application
        .mediator
        .handle_command(ChangeApiKeyLimitsHandler::new(
            accounts_of(&application.event_store),
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application
        .validation
        .register_command(ChangeApiKeyLimitsValidator)?;
    application
        .mediator
        .handle_query(IdentifyApiKeyHandler::new(
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
            Arc::new(CryptoApiKeys),
        ))?;
    application
        .mediator
        .handle_query(TournamentsForAppsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))?;
    give_the_api_its_tournaments(application)?;
    give_the_api_its_competitions(application)?;
    give_the_api_its_people(application)?;
    give_the_api_its_players(application)?;
    give_the_api_its_teams(application)?;
    give_the_api_its_entrants(application)?;
    give_the_api_its_games(application)
}

/// Gives `/api/v1` its world ranking players and their games (`api/v1/world_ranking_players.rs`,
/// `api/v1/world_ranking_player_games.rs`), and the admin the import of both sports' players an
/// administrator asks for (`api/site/world_ranking_import.rs`): the import, over the same lists and
/// tables as the refresh, emailing the administrator of a list refused for its names; a sport's
/// players for an app, over the tables the rankings' players are kept in; refreshing a sport's
/// names before the list is read from the start, over the rankings' own site where the settings say
/// it is, with a list refused for its names said to the server's log; and a player's games for an
/// app, over the read models of the competitions and the tournaments; and the players of a sport a
/// name typed may be, as the admin's player dialogs offer them as it is typed
/// (api/site/offered.rs). On every site, since the routes are on every site.
/// Given the email writer and sender for the email queue, which the refresh never writes to: only
/// the administrator's import emails.
///
/// # Errors
///
/// When any of the five operations already has a handler, or the mediator has been shared and
/// takes no more, and `WorldRankingLists.Unmade` where what reads the rankings' site cannot be
/// made.
pub fn give_the_api_its_world_rankings(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let players = Arc::new(PostgresWorldRankingPlayers::new(Arc::clone(unit_of_work)));
    let lists = WorldRankingWebsite::new(
        &config.world_ranking_addresses.association_croquet,
        &config.world_ranking_addresses.golf_croquet,
        config.world_ranking_wait,
    )
    .map_err(|failure| Refused::new("WorldRankingLists.Unmade", failure.to_string()))?;
    let parts = ImportParts {
        lists: Arc::new(lists),
        players: Arc::clone(&players) as _,
        transactions: Arc::clone(unit_of_work) as _,
        renames: Arc::new(FollowingRenames::new(
            tournaments_of(&application.event_store),
            Arc::new(PostgresTournamentsTiedTo::new(Arc::clone(unit_of_work))),
            Arc::new(ServerErrorLog),
        )),
        errors: Arc::new(ServerErrorLog),
        queue: Arc::new(PostgresEmailQueue::new(
            Arc::clone(unit_of_work),
            Arc::clone(&application.account_keys),
            writer,
            sender,
            &config.administrator_email_address,
        )),
        administrator: config.administrator_email_address.clone(),
    };
    let games = Arc::new(WorldRankingPlayerGames::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_command(ImportWorldRankingPlayersHandler::new(
            accounts_of(&application.event_store),
            parts.clone(),
        ))?;
    application
        .mediator
        .handle_command(RefreshWorldRankingPlayerNamesHandler::new(parts))?;
    application
        .mediator
        .handle_query(WorldRankingPlayersForAppsHandler::new(
            Arc::clone(&players) as _
        ))?;
    application
        .mediator
        .handle_query(WorldRankingPlayersMatchingHandler::new(players))?;
    application
        .mediator
        .handle_query(WorldRankingPlayerGamesForAppsHandler::new(games))
}

// Where the world rankings' refresh says what somebody has to put right: the server's log, at
// error, where the administrator who reads it will look.
struct ServerErrorLog;

impl ErrorLog for ServerErrorLog {
    fn error(&self, message: &str, details: &serde_json::Value) {
        tracing::error!(details = %details, "{message}");
    }
}

// The games of a tournament's competitions, added, corrected, moved, archived, restored, withdrawn
// and taken back through `/api/v1`, over the tournaments, the accounts and the competitions of the
// event store. They are listed by the admin's routes ([`give_the_admin_its_competitions`]). Adding,
// archiving and withdrawing one are here and not with the control, which does all three through
// them, since every site answers the routes that send them. Adding and correcting one have
// validators, of the scores and the players, and moving one, of its direction: what the other
// four carry is read where they are handled.
fn give_the_api_its_games(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    application.mediator.handle_command(AddGameHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&competitions),
    ))?;
    application.validation.register_command(AddGameValidator)?;
    application
        .mediator
        .handle_command(CorrectGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(CorrectGameValidator)?;
    application.mediator.handle_command(MoveGameHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&competitions),
    ))?;
    application.validation.register_command(MoveGameValidator)?;
    application
        .mediator
        .handle_command(ArchiveGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(RestoreGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(WithdrawGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(ReverseGameWithdrawalHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// A tournament archived and restored through `/api/v1`, and asked for as it is now by its id, so
// that a change sent there fills in what it leaves out, over the tournaments and the accounts of
// the event store. Here and not with the control, which archives and restores one through them,
// since every site answers the routes that send them. Neither command has a validator, since what
// each carries is read where it is handled; the change itself is the Edit page's, registered with
// the admin's tournaments.
fn give_the_api_its_tournaments(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application
        .mediator
        .handle_query(TournamentToChangeByIdHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(ArchiveTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(RestoreTournamentHandler::new(tournaments, accounts))
}

// A tournament's competitions added, moved, archived and restored through `/api/v1`: a block, a
// Swiss, a knockout with its losers knockouts, and a losers knockout of a knockout there already,
// over the tournaments, the accounts and the competitions of the event store, and whether a
// competition has games asked of the games its competitions keep. Here and not with the control,
// which adds the first three and archives and restores one through them, since every site answers
// the routes that send them. Adding a block, a Swiss and a knockout have validators of what they
// were sent, and moving one of its direction; what the others carry is read where they are handled.
fn give_the_api_its_competitions(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application.mediator.handle_command(AddBlockHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddBlockValidator)?;
    application.mediator.handle_command(AddSwissHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddSwissValidator)?;
    application
        .mediator
        .handle_command(AddKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(AddKnockoutValidator)?;
    let competitions = competitions_of(&application.event_store);
    application
        .mediator
        .handle_command(AddLosersKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(MoveCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(MoveCompetitionValidator)?;
    application
        .mediator
        .handle_command(ArchiveCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::new(GamesKeptByCompetitions::new(
                Arc::clone(&tournaments),
                Arc::clone(&competitions),
            )),
        ))?;
    application
        .mediator
        .handle_command(RestoreCompetitionHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// The players of a tournament's competitions, entered, moved, withdrawn, taken back and removed
// through `/api/v1`, over the tournaments, the accounts and the competitions of the event store.
// They are listed by the admin's routes ([`give_the_admin_its_competitions`]). Entering and
// withdrawing one are here and not with the control, which enters and withdraws a player through
// them, since every site answers the routes that send them. Entering one has no validator, since
// what it carries is read where it is handled.
fn give_the_api_its_entrants(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    application
        .mediator
        .handle_command(EnterPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(MoveCompetitionPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(MoveCompetitionPlayerValidator)?;
    application
        .mediator
        .handle_command(WithdrawPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(ReverseWithdrawalHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(RemovePlayerHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// A tournament's players, added, moved, archived and restored through `/api/v1` and listed through
// `/api/site`, over the tournaments, the accounts and the competitions of the event store, and
// whether a player has played asked of the games its competitions keep.
fn give_the_api_its_players(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        Arc::clone(&competitions),
    ));
    application.mediator.handle_command(AddPlayerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(AddPlayerValidator)?;
    application.mediator.handle_command(MovePlayerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(MovePlayerValidator)?;
    application
        .mediator
        .handle_command(ChangeCompetitionKindHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(ChangeCompetitionKindValidator)?;
    application
        .mediator
        .handle_command(ArchivePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
            Arc::clone(&games),
        ))?;
    application
        .mediator
        .handle_command(RestorePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTournamentHandler::new(
            tournaments,
            accounts,
            competitions,
            games,
        ))
}

// A tournament's teams, their players and their tests, added, moved, archived and restored through
// `/api/v1` and listed through `/api/site`, over the tournaments and the accounts of the event
// store, and whether a team's player has played asked of the games its tests keep.
fn give_the_api_its_teams(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        competitions_of(&application.event_store),
    ));
    application.mediator.handle_command(AddTestHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddTestValidator)?;
    application.mediator.handle_command(AddTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddTeamValidator)?;
    application
        .mediator
        .handle_command(AddTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(AddTeamPlayerValidator)?;
    application.mediator.handle_command(MoveTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(MoveTeamValidator)?;
    application
        .mediator
        .handle_command(ArchiveTeamHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(RestoreTeamHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TeamsOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(MoveTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(MoveTeamPlayerValidator)?;
    application
        .mediator
        .handle_command(ArchiveTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .mediator
        .handle_command(RestoreTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTeamHandler::new(tournaments, accounts, games))
}

// A tournament's scorers and managers, made and taken off through `/api/v1` and listed through
// `/api/site`, over the tournaments and the accounts of the event store, and an account to make one
// of found by its email address as signing in finds it, by the hash the site makes of an address.
fn give_the_api_its_people(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(&application.unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &application.config.account_email_address_hash_key,
        )),
    ));
    application.mediator.handle_command(AddScorerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&by_address) as Arc<dyn FindsConfirmedAccountByAddress>,
    ))?;
    application
        .validation
        .register_command(AddScorerValidator)?;
    application
        .mediator
        .handle_command(RemoveScorerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application.mediator.handle_command(AddManagerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        by_address,
    ))?;
    application
        .validation
        .register_command(AddManagerValidator)?;
    application
        .mediator
        .handle_command(RemoveManagerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(ScorersOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(ManagersOfTournamentHandler::new(tournaments, accounts))
}

// Made in one place for the test control and the API alike, as the tournaments are.
fn competitions_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<CompetitionState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: CompetitionId, events: &[Event]| {
            Competition::from_stream(id, events)
                .map(Into::into)
                .map_err(|failure| failure.code().into())
        },
    ))
}

// The anonymisings done before, as an administrator reads them back (`anonymisings_done.feature`):
// read from the events kept of them, with the names of the administrators who did them.
fn give_the_admin_its_anonymisings(
    application: &mut Application,
    accounts: &Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    application
        .mediator
        .handle_query(AnonymisingsDoneHandler::new(
            Arc::clone(accounts),
            anonymisings_of(&application.event_store),
            Arc::new(PostgresAnonymisings::new(Arc::clone(unit_of_work))),
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
        ))
}

// Each anonymising, as the event store keeps it, apart from every tournament.
fn anonymisings_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<AnonymisingState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: AnonymisingId, events: &[Event]| {
            Anonymising::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

// A tournament's notes, as the event store keeps them, for the test control and the admin alike.
fn notes_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<ManagerNoteState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: ManagerNoteId, events: &[Event]| {
            ManagerNote::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

// Made in one place for the test control and the API alike, as the accounts are.
fn tournaments_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<TournamentState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: TournamentId, events: &[Event]| {
            Tournament::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

/// Gives the API keys page (`public/api_keys.rs`) what it sends: a reader's own keys, making one
/// and revoking one, registered with the application's mediator over the accounts' event store,
/// with the validators of the two commands; the years and the tournaments of a year that a key can
/// be limited to one of, over the tournaments of each website; and the names of the tournaments the
/// keys are limited to, read from their own streams. On every site, since the page is on every
/// site.
///
/// # Errors
///
/// When any of the two commands or the four queries already has a handler, or either command
/// already has a validator, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_api_keys_their_operations(application: &mut Application) -> Result<(), Refused> {
    let accounts = accounts_of(&application.event_store);
    let by_website = Arc::new(TournamentsByWebsite::new(Arc::clone(
        &application.unit_of_work,
    )));
    let tournaments = tournaments_of(&application.event_store);
    application
        .mediator
        .handle_query(ApiKeysOfAccountHandler::new(Arc::clone(&accounts)))?;
    application
        .mediator
        .handle_command(CreateApiKeyHandler::new(
            Arc::clone(&accounts),
            Arc::new(CryptoApiKeys),
        ))?;
    application
        .validation
        .register_command(CreateApiKeyValidator)?;
    application
        .mediator
        .handle_command(RevokeApiKeyHandler::new(accounts))?;
    application
        .validation
        .register_command(RevokeApiKeyValidator)?;
    application
        .mediator
        .handle_query(TournamentYearsHandler::new(Arc::clone(&by_website) as _))?;
    application
        .mediator
        .handle_query(TournamentsInYearHandler::new(by_website))?;
    application
        .mediator
        .handle_query(TournamentsNamedHandler::new(tournaments))
}

// Made in one place for the test control and the API alike, so that an account the one changes is
// loaded by the other from the same events, read the same way.
fn accounts_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| as_refusal(failure).into())
        },
    ))
}

// The salt of an account the test control brings over as the import did, made from the salt of the
// imported passwords, which the settings hold: the first sixteen bytes of its SHA-256, in base64,
// as an imported account's sixteen bytes are written. Made rather than written here, so that no
// salt is written in the code, and the same for every account, so that the same account made twice
// has the same hash. Sixteen bytes of a hash say nothing anyone could use of the salt they are
// made from, and an account brought over is kept only on a site given the token, over a database
// the specs made and drop.
fn account_salt_from(site_salt: &str) -> String {
    STANDARD.encode(&Sha256::digest(site_salt.as_bytes())[..16])
}

// What the test control finds of accounts, read from where the site keeps them, each in a
// read-only transaction of its own, since the control's call is no request of the application's,
// and an account changed in a transaction of its own that can write, for the same reason. What
// the test control says a tournament holds by: the tournament as its events make it, found by its
// id, or by its name in the read model of tournaments, and a competition and a note as theirs
// make them, the notes found by the read model of each tournament's.
struct KeptTournaments {
    unit_of_work: Arc<UnitOfWork>,
    tournaments: Arc<AggregateRepository<TournamentState, Arc<ApplicationEventStore<SiteEvents>>>>,
    competitions:
        Arc<AggregateRepository<CompetitionState, Arc<ApplicationEventStore<SiteEvents>>>>,
    notes: Arc<AggregateRepository<ManagerNoteState, Arc<ApplicationEventStore<SiteEvents>>>>,
    headings: ManagerNotesByTournament,
    pool: PgPool,
}

#[async_trait]
impl TournamentsToControl for KeptTournaments {
    /// What the tournament holds, as plain data.
    ///
    /// # Panics
    ///
    /// Never in practice, as the tournament's own accessors say: what it recorded is what it can
    /// apply. Nor where `plain_tournament` does, and it says why it does not.
    async fn kept_of(
        &self,
        id: &str,
        name: Option<&str>,
    ) -> Result<Option<serde_json::Value>, Failure> {
        let found = match name {
            Some(name) => {
                sqlx::query_scalar::<_, String>(
                    "select tournament_id from tournaments where name = $1",
                )
                .bind(name)
                .fetch_optional(&self.pool)
                .await?
            }
            None => Some(id.to_owned()),
        };
        // An id that is not one is no tournament's.
        let Some(id) = found.and_then(|found| TournamentId::from_str(&found).ok()) else {
            return Ok(None);
        };
        let tournament = self
            .unit_of_work
            .in_read_only_transaction(|| self.tournaments.load(&id))
            .await?;
        Ok(tournament.as_ref().map(plain_tournament))
    }

    async fn competition_of(&self, id: &str) -> Result<Option<serde_json::Value>, Failure> {
        // An id that is not one is no competition's.
        let Ok(id) = CompetitionId::from_str(id) else {
            return Ok(None);
        };
        let competition = self
            .unit_of_work
            .in_read_only_transaction(|| self.competitions.load(&id))
            .await?;
        Ok(competition.map(|kept| plain_competition(&Competition::from(kept))))
    }

    /// The tournament's notes, as plain data.
    ///
    /// # Panics
    ///
    /// Never in practice, as `ManagerNote::title` says: what it recorded is what it can apply.
    async fn notes_of(&self, id: &str) -> Result<Vec<serde_json::Value>, Failure> {
        // An id that is not one is no tournament's, and has no notes.
        let Ok(id) = TournamentId::from_str(id) else {
            return Ok(Vec::new());
        };
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let mut notes = Vec::new();
                for heading in self.headings.of(&id).await? {
                    let Ok(note) = ManagerNoteId::from_str(&heading.id) else {
                        continue;
                    };
                    if let Some(note) = self.notes.load(&note).await? {
                        notes.push(plain_note(&note));
                    }
                }
                Ok(notes)
            })
            .await
    }
}

struct KeptAccounts {
    unit_of_work: Arc<UnitOfWork>,
    accounts: Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>>,
    by_address: Arc<AccountsByEmailAddress>,
    addresses: KeyedEmailAddressHasher,
    queue: Arc<PostgresEmailQueue>,
    passwords: Arc<ImportedPasswordHasher>,
    sha1: Option<Sha1Passwords>,
    written: Arc<PostgresEmailsWritten>,
    sessions: Arc<PostgresSessions>,
    log: PostgresLogTable,
}

/// The links the site emails, signed and read with the token signing key the settings give: what
/// the pages a link opens read the account it is for out of, and what the operations that send one
/// make it with.
#[must_use]
pub fn signed_links(config: &Config) -> Arc<SignedLinks> {
    Arc::new(SignedLinks::new(&config.token_signing_key))
}

// The passwords, hashed and checked today's way, and as imported for an account brought over by
// the import, with the imported passwords' salt from the settings, and the SHA-1 hasher's own,
// for the control to bring an account over with. Without the salt an account brought over
// matches no password.
fn passwords_of(config: &Config) -> (Arc<ImportedPasswordHasher>, Option<Sha1Passwords>) {
    // The settings never hold a blank salt, which is the one the SHA-1 hasher refuses.
    let sha1 = config.imported_password_salt.as_deref().and_then(|salt| {
        let hasher = Sha1PasswordHasher::new(Some(salt)).ok()?;
        Some(Sha1Passwords {
            hasher: Arc::new(hasher),
            account_salt: account_salt_from(salt),
        })
    });
    let passwords = Arc::new(ImportedPasswordHasher::new(
        Arc::new(Argon2id::default()),
        sha1.as_ref().map(|sha1| Arc::clone(&sha1.hasher)),
    ));
    (passwords, sha1)
}

// The SHA-1 hasher, and the salt the control gives an account it brings over, both made from
// the imported passwords' salt in the settings, so that a site with none has neither.
struct Sha1Passwords {
    hasher: Arc<Sha1PasswordHasher>,
    account_salt: String,
}

#[async_trait]
impl AccountsToControl for KeptAccounts {
    async fn account_at(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| self.by_address.find(address))
            .await
    }

    // The newest email waiting for the address, and its link where it carries one: an email with
    // none, such as word that somebody tried to register with a confirmed account, is the newest
    // all the same, and an older link is not followed in its place. The address is compared as
    // addresses are, since an account registered again with its address written otherwise is sent
    // its link at the address as it was first written.
    async fn newest_link_to(
        &self,
        address: &EmailAddress,
        kind: Option<&str>,
    ) -> Result<Option<String>, Failure> {
        let emails = self
            .unit_of_work
            .in_read_only_transaction(|| self.queue.emails())
            .await?;
        Ok(emails
            .into_iter()
            .rfind(|email| {
                !email.given_up
                    && kind.is_none_or(|kind| email.kind == kind)
                    && email
                        .to
                        .as_deref()
                        .is_some_and(|to| EmailAddress::new(to).is_ok_and(|to| &to == address))
            })
            .and_then(|email| email.link))
    }

    // Found by its address and started in one transaction, so that an account forgotten between
    // the two is not given a session by an address it no longer has.
    async fn start_session(
        &self,
        address: &EmailAddress,
        at: ReadOnlyDate,
    ) -> Result<Option<String>, Failure> {
        self.unit_of_work
            .in_transaction(|| async {
                match self.by_address.find(address).await? {
                    Some(id) => Ok(Some(self.sessions.start(&id, at).await?)),
                    None => Ok(None),
                }
            })
            .await
    }

    // Read from the table itself, and not through the store, which answers only for a session
    // used within its 90 days: the control says whose a session is, used or not. The cookie is
    // hashed as the store hashes it, since the table keeps no cookie.
    async fn account_of_session(&self, cookie: &str) -> Result<Option<AccountId>, Failure> {
        let hash = hash_of(cookie);
        let found: Option<String> = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let found: Option<String> =
                    sqlx::query_scalar("select account_id from sessions where id_hash = $1")
                        .bind(&hash)
                        .fetch_optional(connection.get())
                        .await?;
                Ok(found)
            })
            .await?;
        found
            .map(|account| {
                AccountId::from_str(&account).map_err(|failure| as_refusal(failure).into())
            })
            .transpose()
    }

    // Counted in the table itself, and not through the store, which answers only for a
    // session used within its 90 days.
    async fn sessions_of(&self, account: &AccountId) -> Result<u64, Failure> {
        let counted: i64 = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let counted: i64 =
                    sqlx::query_scalar("select count(*) from sessions where account_id = $1")
                        .bind(account.value())
                        .fetch_one(connection.get())
                        .await?;
                Ok(counted)
            })
            .await?;
        Ok(u64::try_from(counted)?)
    }

    // Every row as a whole, read as text, so that the cookie is looked for in whatever the table
    // keeps, its columns as they are now and any added later, and not in the one column it is meant
    // to be hashed into.
    async fn sessions_hold(&self, cookie: &str) -> Result<bool, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let holds: bool = sqlx::query_scalar(
                    "select exists (select 1 from sessions t where strpos(t::text, $1) > 0)",
                )
                .bind(cookie)
                .fetch_one(connection.get())
                .await?;
                Ok(holds)
            })
            .await
    }

    // Found by its address and read from its events in one transaction, so that an account
    // forgotten between the two is not told of by an address it no longer has.
    async fn kept_at(&self, address: &EmailAddress) -> Result<Option<AccountAsKept>, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let Some(id) = self.by_address.find(address).await? else {
                    return Ok(None);
                };
                Ok(self.accounts.load(&id).await?.map(|account| AccountAsKept {
                    id,
                    name: account.name().map(|name| name.as_str().to_owned()),
                    confirmed: account.confirmed(),
                }))
            })
            .await
    }

    /// Recorded as given or taken away by an account minted for it, which no account is, since
    /// the control is not an administrator of the site's.
    ///
    /// # Panics
    ///
    /// Where `AggregateRepository::save` does, as `EventStore::append_events` says an
    /// implementation may. Otherwise never in practice: only where `Account::add_role` or
    /// `Account::remove_role` does, and each says why it does not.
    async fn change_role(
        &self,
        address: &EmailAddress,
        role: Role,
        change: RoleChange,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let by = AccountId::mint();
        self.change(address, "the change of its role", |account| match change {
            RoleChange::Given => account.add_role(role, &by, at),
            RoleChange::TakenAway => account.remove_role(role, &by, at),
        })
        .await
    }

    /// Links the account to the Google account.
    ///
    /// # Panics
    ///
    /// Where `AggregateRepository::save` does, as `EventStore::append_events` says an
    /// implementation may. Otherwise never in practice: only where `Account::link_google_account`
    /// does, and it says why it does not.
    async fn link_google_account(
        &self,
        address: &EmailAddress,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        self.change(address, "the link to a Google account", |account| {
            account.link_google_account(subject, at)
        })
        .await
    }

    /// The password hashed as the import would have kept it, with a salt of the account's own
    /// that is sixteen bytes, made from the imported passwords' salt ([`account_salt_from`]);
    /// then imported as the import imports one, before the transaction, since hashing it again
    /// takes as long as a hash is made to take. Saved through the store as every account is, so
    /// that the read models are told of it. An address that has an account already is not looked
    /// for: a scenario brings over an account at an address nothing else has.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash` does, as it says an implementation may, or where
    /// `AggregateRepository::save` does, as `EventStore::append_events` says an implementation may.
    /// Otherwise never in practice: only where `Account::bring_over` does, and it says why it does
    /// not.
    async fn bring_over(
        &self,
        address: &EmailAddress,
        name: &str,
        password: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let sha1 = self
            .sha1
            .as_ref()
            .ok_or_else(|| Refused::new("Sha1Password.SaltMissing", "Sha1Password.SaltMissing"))?;
        let salt = &sha1.account_salt;
        let kept = format!(
            "{}{}{}",
            &salt[..4],
            sha1.hasher.hash_of(password, salt),
            &salt[4..]
        );
        let mut account = Account::bring_over(
            AccountId::mint(),
            &PersonName::new(name)?,
            address,
            &self.addresses.hash(address),
            &self.passwords.import(&kept).await?,
            at,
        );
        self.unit_of_work
            .in_transaction(|| self.accounts.save(&mut account))
            .await
    }

    // The hash read in a read-only transaction, and checked once it is let go, since a check takes
    // as long as a hash is made to take and the connection is not held for it. An account the
    // address is found for and whose events say nothing has no hash, and is checked against none.
    async fn check_password(
        &self,
        address: &EmailAddress,
        password: &str,
    ) -> Result<Option<PasswordCheck>, Failure> {
        let hash = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let Some(id) = self.by_address.find(address).await? else {
                    return Ok(None);
                };
                Ok(Some(self.accounts.load(&id).await?.and_then(|account| {
                    account.password_hash().map(str::to_owned)
                })))
            })
            .await?;
        let Some(hash) = hash else {
            return Ok(None);
        };
        Ok(Some(self.passwords.check(password, hash.as_deref()).await?))
    }

    // Recorded one at a time, by what the site records an email it writes with, so that the record
    // is the one the limit counts, in one transaction, so that a scenario finds them all or none.
    async fn write_emails(
        &self,
        account: &AccountId,
        kind: &str,
        times: u64,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let whom = WrittenTo::Account(account.clone());
        self.unit_of_work
            .in_transaction(|| async {
                for _ in 0..times {
                    self.written.record(&whom, kind, at).await?;
                }
                Ok(())
            })
            .await
    }

    async fn emails_queued(&self) -> Result<Vec<EmailAsQueued>, Failure> {
        let emails = self
            .unit_of_work
            .in_read_only_transaction(|| self.queue.emails())
            .await?;
        Ok(emails
            .into_iter()
            .map(|email| EmailAsQueued {
                to: email.to,
                kind: email.kind,
                link: email.link,
                given_up: email.given_up,
                fill: email.fill,
            })
            .collect())
    }

    // Kept as the server's log keeps a line it wrote: the line is what the logger would have
    // written, its severity in the log's number, what it said, and the reference a reader was
    // given where there is one.
    async fn add_log_entry(&self, entry: &LogEntryToAdd) -> Result<(), Failure> {
        let level = level_of(entry.severity);
        let mut line = serde_json::json!({ "level": level, "msg": entry.message });
        if let Some(reference) = &entry.reference {
            line["correlationId"] = serde_json::Value::from(reference.as_str());
        }
        self.log
            .keep(&[LogRow {
                written_at: entry.written_at,
                level,
                message: entry.message.clone(),
                details: line.to_string(),
            }])
            .await
    }
}

impl KeptAccounts {
    // Found, changed as `change` changes it, and saved, in one transaction, so that the account
    // changed is the one the address belongs to as it is saved. Saved through the store as every
    // change to an account is, so that the read models are told of it. A refusal of the account's
    // is said to be one of `what`.
    async fn change(
        &self,
        address: &EmailAddress,
        what: &str,
        change: impl FnOnce(&mut Account) -> Result<(), AccountError>,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .in_transaction(|| async {
                let no_account = || -> Failure {
                    Box::new(Refused::new(
                        "TestControl.NoAccount",
                        format!("No account for {address}."),
                    ))
                };
                let id = self
                    .by_address
                    .find(address)
                    .await?
                    .ok_or_else(no_account)?;
                let mut account = self.accounts.load(&id).await?.ok_or_else(no_account)?;
                // The account's own code is said in the message too, since the control answers a
                // refusal with its message alone, and the code is what says why.
                change(&mut account).map_err(|refusal| -> Failure {
                    let code = refusal.code();
                    Box::new(Refused::new(
                        code,
                        format!("The account for {address} refused {what}: {code}."),
                    ))
                })?;
                self.accounts.save(&mut account).await
            })
            .await
    }
}

// The one mediator, and the order its behaviours run in. Validation stands first in both lines and
// is the same behaviour in each, so that a request that was never going to be carried out is
// refused before it costs a connection, and a validator is registered once whichever side its
// request comes in on. Behind it a command gets a transaction it can write in, and a query one it
// cannot, except for the few commands that say they run their own, which the transaction
// behaviour gives none.
fn put_together(unit_of_work: &Arc<UnitOfWork>) -> (Mediator, ValidationBehaviour) {
    let mut mediator = Mediator::default();
    let validation = ValidationBehaviour::default();

    mediator.add_command_behaviour(validation.clone());
    mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(unit_of_work)));

    mediator.add_query_behaviour(validation.clone());
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(unit_of_work)));

    (mediator, validation)
}

// Every read model, each given every event as it is appended. The same list the rebuild makes
// again (rebuild_read_models.rs), written out twice because the rebuild's is of what it can make
// again and this is of what is projected, and the two traits are not one; nothing holds them
// together yet, so a read model added to either is added to both. The rebuild through the site
// (`Application::rebuild_read_models`, rebuilding_read_models.feature) empties every table a
// rebuild fills before it makes them again, so one left out of the rebuild is left empty there,
// though only a scenario that reads it would say so.
fn read_models(unit_of_work: &Arc<UnitOfWork>, hash_key: &str) -> Vec<Box<dyn Projection<Event>>> {
    let on = || Arc::clone(unit_of_work);
    vec![
        Box::new(AccountsByEmailAddress::new(
            on(),
            Arc::new(KeyedEmailAddressHasher::new(hash_key)),
        )),
        Box::new(AccountsByGoogleAccount::new(on(), hash_key)),
        Box::new(AccountsByRole::new(on())),
        Box::new(AccountsByApiKey::new(on())),
        Box::new(AccountNames::new(on())),
        Box::new(TournamentsByAddress::new(on())),
        Box::new(Tournaments::new(on())),
        Box::new(TournamentsByAccount::new(on())),
        Box::new(TournamentContents::new(on())),
        Box::new(CompetitionGames::new(on())),
        Box::new(SearchByWebsite::new(on())),
        Box::new(ManagerNotesByTournament::new(on())),
        Box::new(CommentariesByTournament::new(on())),
    ]
}

/// What tells the administrator of a failure of the server's own (`error_report.rs`): the
/// administrator the settings name is told, from that same address, as the database outage tells
/// them, in an email written by `writer` and handed straight to `sender`, which is whatever sends
/// the site's email, without the queue. What serves the site hands it to the error mapping
/// ([`ErrorMapping`]) with the rest of what a failure is answered with.
#[must_use]
pub fn report_failures(
    config: &Config,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> EmailedErrorReport {
    EmailedErrorReport::new(TellingOfFailures {
        administrator: config.administrator_email_address.clone(),
        from: config.administrator_email_address.clone(),
        writer,
        sender,
    })
}

/// What tells the administrator that the database cannot be reached (`database_outage.rs`): the
/// administrator the settings name is told, from that same address, at most once in each interval
/// the settings say, in an email written by `writer` and handed straight to `sender`, without the
/// queue, which is in the database and so is down with it. What serves the site hands it to the
/// error mapping ([`ErrorMapping`]) beside the error report.
#[must_use]
pub fn tell_of_outages(
    config: &Config,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> DatabaseOutage {
    DatabaseOutage::new(TellingTheAdministrator {
        administrator: Some(config.administrator_email_address.clone()),
        from: config.administrator_email_address.clone(),
        interval_minutes: config.database_unreachable_email_interval_minutes,
        writer,
        sender,
    })
}

/// What the sending of the email queue sends (`email_queue_sending.rs`), on a site given no token:
/// the queue every operation queues to, writing with `writer` and sending with `sender`, and
/// sealing and opening with the accounts' keys. Whatever serves the site starts the sending once
/// it is listening, and stops it before it closes the pool.
///
/// Nothing on a site given a token: what such a site has queued is what a scenario reads from
/// the queue through the control, and an email sent is an email taken out of the queue before
/// the scenario read it.
#[must_use]
pub fn the_email_queue_to_send(
    application: &Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Option<Arc<dyn QueueToSend>> {
    if application.test_control.is_some() {
        return None;
    }
    Some(Arc::new(PostgresEmailQueue::new(
        Arc::clone(&application.unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &application.config.administrator_email_address,
    )))
}

// The queue in Postgres, as the sending asks of a queue. Here, since this is the one place outside
// the infrastructure that names it.
#[async_trait]
impl QueueToSend for PostgresEmailQueue {
    async fn send_due(&self, at: ReadOnlyDate) -> Result<(), Failure> {
        Self::send_due(self, at).await
    }
}

/// What the site is served with, besides its routes.
///
/// Its `Debug` writes out the proxies it believes and whether search engines are welcome, and
/// leaves out the rest, which are ports and what is built of them.
pub struct Serving {
    /// The one mediator, which each route reaches as the state of the router it is on.
    pub mediator: Arc<Mediator>,
    /// What every request is stamped from.
    pub clock: Clock,
    /// The languages the site offers, the first being the one it falls back to.
    pub languages: Vec<Language>,
    /// Who the reader of a request is.
    pub reader: Arc<dyn Reader>,
    /// The proxies whose word is taken for the host a request was sent to (`trusted_proxy.rs`).
    pub trusted_proxies: Vec<String>,
    /// What a failure is drawn with and told of.
    pub errors: ErrorMapping,
    /// The test control, on a site given a token, and nothing on any other (`test_control.rs`).
    pub test_control: Option<TestControl>,
    /// Whether search engines are welcome on the websites a reader is sent to
    /// (`search_engines.rs`).
    pub search_engines_welcome: bool,
    /// What the site is refused with while database access is off (maintenance.rs), and nothing
    /// for a site put together without it, such as one a feature of the web tier's own lays it
    /// over itself.
    pub maintenance: Option<Maintenance>,
    /// How many pages an address may ask for in a minute (`page_limit.rs`), and nothing for a site
    /// that is not served from a socket, which has no address to count a request by, or one a
    /// feature of the web tier's own lays the limit over itself.
    pub page_requests_a_minute: Option<u32>,
}

impl fmt::Debug for Serving {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Serving")
            .field("trusted_proxies", &self.trusted_proxies)
            .field("search_engines_welcome", &self.search_engines_welcome)
            .finish_non_exhaustive()
    }
}

/// The test control, where the site has one, able from now on to say the site has been deployed
/// again, by `build`, the one the site names: the admin's (`newer_build.feature`).
pub fn give_the_control_the_build(application: &mut Application, build: Arc<AdminBuild>) {
    if let Some(control) = application.test_control.as_mut() {
        control.name_the_build_with(build);
    }
}

/// The site as it is served: `routes`, each able to reach the mediator as the state of the router
/// it is on, and nothing else of the application, with an address nothing answers answered as not
/// there. Every request is stamped with the moment the clock read as it arrived
/// (`requested_at.rs`), placed on the website it was sent to (site.rs), spoken to in its language
/// (language.rs), read for its theme (theme.rs), refused while database access is off but for an
/// administrator turning it on again, before its reader is asked (maintenance.rs), read for its
/// reader (reader.rs), counted against the pages its address may ask for in a minute where
/// `serving` gives an allowance (`page_limit.rs`), and refused where it would change something and
/// came from another site (`cross_site.rs`); every page a reader is sent to is given its canonical
/// link and its preview as it leaves all of those (`page_preview.rs`); every failure is answered as
/// errors.rs says, over all of those, since an error page is drawn with them; every page, an error
/// page included, is given the links to the manifest and to the website's pictures
/// (`web_app_manifest.rs`); every answer, an error page included, tells search engines what they
/// are asked (`search_engines.rs`); the security headers are laid over the whole of it
/// (`security_headers.rs`); and every request is logged as it arrives and once it is answered, over
/// all of that (`request_log.rs`). The robots file is added to the routes here, since every site
/// served this way has one, as it has the header, and an address holding a null character is
/// answered as not there before any route is asked (errors.rs).
///
/// The test control, where the site has one, is beneath the stamping and over the placing: so
/// that a call to it is stamped as any request is, and what the control sends the application, as
/// it will when it is given tournaments and accounts, is sent with the moment its call arrived,
/// as a page's is. Its failures are answered as any other's. Being over the placing, it is over
/// the refusal of changes from another site too: a call to it carries its token in a header,
/// which no page on another site can make a browser send.
///
/// # Panics
///
/// Where `serving` offers no language, which is a mistake in putting the site together, as
/// `speak_to_requests` says; or where one of its trusted proxies is neither an address nor a range,
/// which the loader of the site's settings refuses before anything is built. And never in practice,
/// where a route it adds is at an address already on the router, as `Router::route` says, and no
/// two of the site's routes share one.
pub fn router(serving: Serving, routes: Router<Arc<Mediator>>) -> Router {
    // An address asked in a way nothing there answers is not there: a method an address
    // does not take says nothing to a reader that "not found" does not.
    let routes =
        register_security_file(register_robots_file(routes, serving.search_engines_welcome))
            .fallback(|| async { not_there() })
            .method_not_allowed_fallback(|| async { not_there() });
    let routes = not_there_with_null_characters(routes).with_state(Arc::clone(&serving.mediator));
    let refusing = refuse_cross_site(routes, &serving.trusted_proxies);
    let limited = match serving.page_requests_a_minute {
        Some(allowance) => limit_pages(
            refusing,
            allowance,
            Arc::clone(&serving.clock),
            &serving.trusted_proxies,
        ),
        None => refusing,
    };
    let known = know_the_reader(limited, serving.reader);
    let read = read_themes(match serving.maintenance {
        Some(maintenance) => refuse_while_database_access_is_off(known, maintenance),
        None => known,
    });
    let placed = preview_pages(place_requests(
        speak_to_requests(read, serving.languages),
        &serving.trusted_proxies,
    ));
    let controlled = match &serving.test_control {
        Some(control) => register_test_control(placed, control, &serving.mediator),
        None => placed,
    };
    let assets = Arc::clone(&serving.errors.assets);
    let mapped = link_the_manifest(map_errors(controlled, serving.errors), assets);
    let asked = ask_search_engines(mapped, serving.search_engines_welcome);
    let headed = register_security_headers(stamp_requests(asked, serving.clock));
    answer_to_the_end(log_requests(headed, &serving.trusted_proxies))
}

// The store whose reads the test control can refuse, as the web tier asks it of one
// (test_control_event_store.rs). Here, since this is the one place outside the infrastructure that
// names the store.
impl<S: Send + Sync + 'static> ReadsRefusable for EventStoreWithRefusableReads<S> {
    fn refuse(&self, refused: bool) {
        Self::refuse(self, refused);
    }

    fn marked(&self, work: Work) -> Work {
        Box::pin(Self::marked(self, work))
    }
}
