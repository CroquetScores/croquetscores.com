//! What stands behind the application's features about accounts and tournaments: the accounts and
//! tournaments kept in Postgres, on a database of the scenario's own
//! (`infrastructure/support/kept_accounts.rs`), and each part of the application, stood up over
//! them as the site stands it up, with what the scenarios ask of it put around what it is given.
//! The world and the steps are the application's (`specs/rust/application/support/accounts.rs` and
//! those beside it), which ask what keeps the accounts through `KeepsAccounts` and send what they
//! ask through the mediator put together here. Included by the steps of every feature of the
//! application about accounts.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::emails_written::{EmailsWritten, WrittenTo};
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::games::{Games, GamesKeptByCompetitions};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::account_profile::AccountProfileHandler;
use croquetscores_application::operations::accounts::accounts_by_address::{
    FindsAccountByAddress, FindsConfirmedAccountByAddress,
};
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
    AccountsByGoogleAccount, SignInWithGoogleHandler, SigningInWithGoogleWith,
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
use croquetscores_application::operations::logs::log_entries::LogEntriesHandler;
use croquetscores_application::operations::logs::prune_log::PruneLogHandler;
use croquetscores_application::operations::tournaments::add_block::{
    AddBlockHandler, AddBlockValidator,
};
use croquetscores_application::operations::tournaments::add_knockout::{
    AddKnockoutHandler, AddKnockoutValidator,
};
use croquetscores_application::operations::tournaments::add_losers_knockout::{
    AddLosersKnockoutHandler, AddLosersKnockoutValidator,
};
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
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetitionHandler;
use croquetscores_application::operations::tournaments::archive_player::ArchivePlayerHandler;
use croquetscores_application::operations::tournaments::archive_team::ArchiveTeamHandler;
use croquetscores_application::operations::tournaments::archive_team_player::ArchiveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournamentHandler;
use croquetscores_application::operations::tournaments::change_commentary_title::{
    ChangeCommentaryTitleHandler, ChangeCommentaryTitleValidator,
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
use croquetscores_application::operations::tournaments::manager_note_operations::{
    ManagerNoteHeading, ManagerNoteRead, TournamentManagerNotes,
};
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
use croquetscores_application::operations::tournaments::players_of_team::PlayersOfTeamHandler;
use croquetscores_application::operations::tournaments::players_of_tournament::PlayersOfTournamentHandler;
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
use croquetscores_application::operations::tournaments::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::operations::tournaments::tournament_for_apps::TournamentForAppsHandler;
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentaryChanged, CommentaryListed, CommentaryRead, TournamentCommentaries,
};
use croquetscores_application::operations::tournaments::tournament_names_of_website::TournamentNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::tournament_page::TournamentPageHandler;
use croquetscores_application::operations::tournaments::tournament_to_change::TournamentToChangeHandler;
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
use croquetscores_application::operations::tournaments::what_a_key_may_do_in_tournament::WhatAKeyMayDoInTournamentHandler;
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountriesHandler;
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::transactions::Transactions;
use croquetscores_application::validation_behaviour::ValidationBehaviour;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{
    CommentariesTaken, Commentary, CommentaryId, CommentaryState,
};
use croquetscores_domain::tournaments::competition::{CompetitionId, CompetitionState};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{
    KnockoutRoundsPlayed, TestPlayed, Tournament, TournamentId, TournamentState,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::archived_tournaments::ArchivedTournaments;
use croquetscores_infrastructure::argon2_password_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::competition_standings::CompetitionStandings;
use croquetscores_infrastructure::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::imported_password_hasher::{IMPORTED, ImportedPasswordHasher};
use croquetscores_infrastructure::old_site_password_hasher::OldSitePasswordHasher;
use croquetscores_infrastructure::postgres_emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::postgres_server_log::PostgresServerLog;
use croquetscores_infrastructure::postgres_tournament_events::PostgresTournamentEvents;
use croquetscores_infrastructure::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::signed_links::SignedLinks;
use croquetscores_infrastructure::tournament_pages::TournamentPages;
use croquetscores_infrastructure::tournament_rankings::TournamentRankings;
use croquetscores_infrastructure::tournament_year_changes::TournamentYearChanges;
use croquetscores_infrastructure::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::given;
use serde_json::Value;

use crate::accounts::{
    Accounts, GoogleFinding, KeepsAccounts, KeepsCommentaries, KeepsManagerNotes, KeepsTournaments,
    Pairing, SeenEmail, WhileChecking, done_meanwhile, wait_for_the_other,
};
use crate::database::ScenarioDatabase;
use crate::kept_accounts::{KeptAccounts, Store, a_key};
use crate::old_site::{SCENARIOS_SITE_SALT, old_hash_of};
use crate::opaque::Opaque;

// The entries of the server's log are put where they are kept the same way for every feature that
// holds them, so they are written by one file, found here beside the rest of what keeps accounts.
#[path = "server_log_rows.rs"]
mod server_log_rows;

// The players the world rankings know are kept on the same database, and the import is stood up
// over them in the mediator the accounts stand up.
#[path = "postgres_world_rankings.rs"]
mod postgres_world_rankings;

/// What signing in checks and hashes its passwords with: the application's hasher, which checks
/// today's hashes and the old site's, and the argon2 it checks with, which counts every check, real
/// ones and those against no hash alike.
struct SigningIn {
    argon2: Arc<Argon2id>,
    hasher: Arc<ImportedPasswordHasher>,
}

/// What keeps the accounts, and the password hasher, made the first time anything stood up asks for
/// it, so that everything stood up beside it checks and hashes alike.
pub struct PostgresAccounts {
    kept: KeptAccounts,
    signing_in: tokio::sync::OnceCell<SigningIn>,
}

impl PostgresAccounts {
    /// The scenario's database, to be dropped once the scenario is over.
    pub fn database(&self) -> ScenarioDatabase {
        self.kept.database.clone()
    }

    /// What signing in checks and hashes its passwords with.
    ///
    /// # Panics
    ///
    /// Where the application's password hasher has not been stood up yet.
    fn signing_in(&self) -> &SigningIn {
        self.signing_in
            .get()
            .expect("The application's password hasher has not been stood up.")
    }

    /// The application's password hasher, made the first time anything asks for it.
    ///
    /// # Panics
    ///
    /// Where Argon2 or its hashing thread fails while the hasher is made ready. The scenarios' salt
    /// for the old site's hashes is always one it takes.
    async fn hasher(&self) -> Arc<ImportedPasswordHasher> {
        let signing_in = self
            .signing_in
            .get_or_init(|| async {
                let argon2 = Arc::new(Argon2id::default());
                let old_site = Arc::new(
                    OldSitePasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt"),
                );
                let hasher = Arc::new(ImportedPasswordHasher::new(
                    Arc::clone(&argon2),
                    Some(old_site),
                ));
                hasher.prepare().await.expect("prepared");
                SigningIn { argon2, hasher }
            })
            .await;
        Arc::clone(&signing_in.hasher)
    }

    fn accounts<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<AccountState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn tournaments<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<TournamentState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: TournamentId, events: &[Event]| {
                Tournament::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn competitions<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<CompetitionState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: CompetitionId, events: &[Event]| {
                AggregateRoot::rebuilt_from(id, CompetitionState::default(), events)
                    .map_err(|failure| failure.code().into())
            },
        ))
    }

    fn commentaries<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<CommentaryState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: CommentaryId, events: &[Event]| {
                Commentary::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn manager_notes<E: EventStore<Event = Event>>(
        store: E,
    ) -> Arc<AggregateRepository<ManagerNoteState, E>> {
        Arc::new(AggregateRepository::new(
            store,
            |id: ManagerNoteId, events: &[Event]| {
                ManagerNote::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        ))
    }

    fn projecting(&self) -> Arc<ProjectingEventStore<Store>> {
        Arc::clone(&self.kept.keeping.projecting)
    }

    fn handled(&self) -> Arc<PostgresHandledRequests> {
        Arc::new(PostgresHandledRequests::new(Arc::clone(
            &self.kept.unit_of_work,
        )))
    }

    fn written(&self) -> Arc<PostgresEmailsWritten> {
        Arc::new(PostgresEmailsWritten::new(Arc::clone(
            &self.kept.unit_of_work,
        )))
    }

    fn addresses(&self) -> Arc<dyn EmailAddressHasher> {
        Arc::clone(&self.kept.hasher) as Arc<dyn EmailAddressHasher>
    }
}

#[async_trait]
impl KeepsAccounts for PostgresAccounts {
    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length, as `KeyedEmailAddressHasher::hash`
    /// says.
    fn hash(&self, address: &EmailAddress) -> String {
        self.kept.hash(address)
    }

    /// Appends `events` to the account's stream, which is expected to be at `expected`, as a
    /// command would.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn append(&self, id: &AccountId, expected: u64, events: &[Event]) -> Result<(), Failure> {
        self.kept.append(id, expected, events).await
    }

    /// The account, as a command would load it.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        self.kept.read_back(id).await
    }

    /// The account found at `address`, in any case.
    ///
    /// # Panics
    ///
    /// Where looking for the account fails.
    async fn find(&self, address: &EmailAddress) -> Option<AccountId> {
        let by_address = Arc::clone(&self.kept.by_address);
        self.kept
            .request(|| async { by_address.find(address).await })
            .await
            .expect("looked")
    }

    /// How many accounts are found at `address`, which is one at most where nothing has gone wrong.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn accounts_at(&self, address: &EmailAddress) -> usize {
        let accounts: i64 = sqlx::query_scalar(
            "select count(*) from accounts_by_email_address where email_address_hash = $1",
        )
        .bind(self.kept.hash(address))
        .fetch_one(&mut self.kept.database.connect().await)
        .await
        .expect("counted");
        usize::try_from(accounts).expect("a count")
    }

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Where reading the queue fails.
    async fn emails(&self) -> Vec<SeenEmail> {
        self.kept
            .emails()
            .await
            .into_iter()
            .map(|email| SeenEmail {
                kind: email.kind,
                language: email.language,
                to: email.to,
                website: email.website,
                link: email.link,
                link_works_until: email.link_works_until,
                reply_to: email.reply_to,
                given_up: email.given_up,
                fill: email.fill.unwrap_or_default(),
            })
            .collect()
    }

    /// The name and what was kept of each of the account's events, in the order they were kept, as
    /// they are kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn kept_events(&self, id: &AccountId) -> Vec<(String, Value)> {
        self.kept
            .events_of(id)
            .await
            .into_iter()
            .map(|(_, name, data)| (name, data))
            .collect()
    }

    /// Counts an email of `kind` as written to `to` at `at`, as sending it would have.
    ///
    /// # Panics
    ///
    /// Where recording it fails.
    async fn record_written(&self, to: &WrittenTo, kind: &str, at: ReadOnlyDate) {
        let written = self.written();
        self.kept
            .request(|| async { written.record(to, kind, at).await })
            .await
            .expect("recorded");
    }

    /// Whom every email counted as written was written to, as each is kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn written_to(&self) -> Vec<String> {
        self.kept
            .rows("select written_to from emails_written")
            .await
    }

    /// How many passwords have been checked, against a hash or against none.
    ///
    /// # Panics
    ///
    /// Where the application's password hasher has not been stood up yet.
    fn passwords_checked(&self) -> usize {
        self.signing_in().argon2.asked()
    }

    /// What an account brought over from the old site with `password` is kept with: the old site's
    /// hash of it, imported as the site imports one.
    ///
    /// # Panics
    ///
    /// Where importing the hash fails.
    async fn brought_over_with(&self, password: &str) -> String {
        self.hasher()
            .await
            .import(&old_hash_of(password))
            .await
            .expect("imported")
    }

    fn is_the_old_sites(&self, hash: &str) -> bool {
        hash.starts_with(IMPORTED)
    }

    /// Keeps an entry in the server's log as the logger's stream would have written it.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not keep the entry.
    async fn keep_log_line(
        &self,
        at: ReadOnlyDate,
        message: &str,
        severity: Option<&str>,
        reference: Option<&str>,
    ) {
        server_log_rows::keep_line(&self.kept.database, at, message, severity, reference).await;
    }

    /// What every entry kept in the server's log says, in no order.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn log_messages(&self) -> Vec<String> {
        server_log_rows::messages_kept(&self.kept.database).await
    }

    /// Takes every kept event away, as nothing on the site does.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the statement.
    async fn lose_the_events(&self) {
        sqlx::raw_sql("delete from events")
            .execute(&mut self.kept.database.connect().await)
            .await
            .expect("the events gone");
    }
}

#[async_trait]
impl KeepsTournaments for PostgresAccounts {
    /// The tournament, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a tournament.
    async fn tournament(&self, id: &TournamentId) -> Option<Tournament> {
        let events = self.tournament_events(id).await;
        (!events.is_empty())
            .then(|| Tournament::from_stream(id.clone(), &events).expect("a tournament"))
    }

    /// Every event kept of the tournament, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn tournament_events(&self, id: &TournamentId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }

    /// How many tournaments are kept.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached or does not take the query.
    async fn tournaments_kept(&self) -> usize {
        let kept: i64 = sqlx::query_scalar(
            "select count(distinct stream_id) from events where stream_id like 'tournament/%'",
        )
        .fetch_one(&mut self.kept.database.connect().await)
        .await
        .expect("counted");
        usize::try_from(kept).expect("a count")
    }

    /// Every event kept in `stream`, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn stream_events(&self, stream: &str) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(stream).await })
            .await
            .expect("its events")
    }

    /// Appends `events` to `stream`, which is at `expected`, through the projecting store in a
    /// request of its own.
    ///
    /// # Panics
    ///
    /// Where appending fails.
    async fn append(&self, stream: &str, expected: u64, events: &[Event]) {
        let projecting = self.projecting();
        self.kept
            .request(|| async { projecting.append_events(stream, expected, events).await })
            .await
            .expect("appended");
    }
}

#[async_trait]
impl KeepsCommentaries for PostgresAccounts {
    /// The tournament's commentaries as its read model lists them, the most recently started first.
    ///
    /// # Panics
    ///
    /// Where reading them fails.
    async fn commentaries_of(&self, tournament: &TournamentId) -> Vec<CommentaryListed> {
        let commentaries = Arc::clone(&self.kept.commentaries);
        self.kept
            .request(|| async { commentaries.listed(tournament).await })
            .await
            .expect("its commentaries")
    }

    /// The commentary, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a commentary.
    async fn commentary(&self, id: &CommentaryId) -> Option<Commentary> {
        let events = self.commentary_events(id).await;
        (!events.is_empty())
            .then(|| Commentary::from_stream(id.clone(), &events).expect("a commentary"))
    }

    /// Every event kept of the commentary, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn commentary_events(&self, id: &CommentaryId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }
}

#[async_trait]
impl KeepsManagerNotes for PostgresAccounts {
    /// The tournament's notes as its read model lists them, the most recently written first.
    ///
    /// # Panics
    ///
    /// Where reading them fails.
    async fn manager_notes_of(&self, tournament: &TournamentId) -> Vec<ManagerNoteHeading> {
        let notes = Arc::clone(&self.kept.manager_notes);
        self.kept
            .request(|| async { notes.of(tournament).await })
            .await
            .expect("its manager notes")
    }

    /// The note, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Where reading its events fails, or they are not a manager note.
    async fn manager_note(&self, id: &ManagerNoteId) -> Option<ManagerNote> {
        let events = self.manager_note_events(id).await;
        (!events.is_empty())
            .then(|| ManagerNote::from_stream(id.clone(), &events).expect("a manager note"))
    }

    /// Every event kept of the note, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Where reading its events fails.
    async fn manager_note_events(&self, id: &ManagerNoteId) -> Vec<Event> {
        let store = Arc::clone(&self.kept.keeping.store);
        self.kept
            .request(|| async { store.events(id.value()).await })
            .await
            .expect("its events")
    }
}

/// What keeps the scenario's accounts, made the first time anything stood up asks, with the site's
/// links beside it, so that what one part makes and another reads are signed with the one key.
///
/// # Panics
///
/// Where something other than what keeps accounts in Postgres was stood up behind the world, or the
/// scenario's database cannot be made or reached, as `KeptAccounts::stand_up` says.
async fn stood_up(world: &mut Accounts) -> Arc<PostgresAccounts> {
    if world.keeping.is_none() {
        let kept = KeptAccounts::stand_up(Arc::default(), Arc::default()).await;
        let postgres = Arc::new(PostgresAccounts {
            kept,
            signing_in: tokio::sync::OnceCell::new(),
        });
        world.keeping = Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsAccounts>));
        world.tournaments.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsTournaments>));
        world.commentaries.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsCommentaries>));
        world.manager_notes.keeping =
            Some(Opaque(Arc::clone(&postgres) as Arc<dyn KeepsManagerNotes>));
        world.links = Some(Opaque(Arc::new(SignedLinks::new(&a_key()))));
        world.behind.put(Arc::clone(&postgres));
    }
    Arc::clone(world.behind.get::<Arc<PostgresAccounts>>())
}

/// The application's password hasher, made the first time anything stood up asks for it.
///
/// # Panics
///
/// As `stood_up` does: where something else was stood up behind the world, or the scenario's
/// database cannot be made or reached.
async fn the_application_hasher(world: &mut Accounts) -> Arc<ImportedPasswordHasher> {
    let hasher = stood_up(world).await.hasher().await;
    if world.passwords.is_none() {
        world.passwords = Some(Opaque(Arc::clone(&hasher) as Arc<dyn PasswordHasher>));
    }
    hasher
}

/// The validation standing in front of the mediator, which `what` is registered with.
///
/// # Panics
///
/// Where nothing stands in front of `what` to validate it.
fn validation(world: &Accounts, what: &str) -> ValidationBehaviour {
    world
        .validation
        .clone()
        .unwrap_or_else(|| panic!("Nothing stands in front of {what} to validate it."))
}

/// The mediator `what` is sent through.
///
/// # Panics
///
/// Where nothing stands in front of `what` to send it.
fn mediator<'a>(world: &'a mut Accounts, what: &str) -> &'a mut Mediator {
    world
        .mediator
        .as_mut()
        .unwrap_or_else(|| panic!("Nothing stands in front of {what} to send it."))
}

/// A mediator validating each command first, so that one breaking a rule is refused before a
/// transaction is opened for it, and running it in a transaction then.
fn a_mediator<'a>(world: &'a mut Accounts, postgres: &PostgresAccounts) -> &'a mut Mediator {
    let validation = ValidationBehaviour::default();
    world.validation = Some(validation.clone());
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(validation);
    mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    world.mediator.insert(mediator)
}

// What is put around what the parts are given ----------------------------------------------------

/// The store the accounts are kept in, which fails every append once the scenario says recording
/// the account will, so that what is kept with the account can be seen to go with it.
struct Refusing {
    store: Arc<ProjectingEventStore<Store>>,
    refusing: Arc<AtomicBool>,
}

#[async_trait]
impl EventStore for Refusing {
    type Event = Event;

    /// Appends `events` to the stream, which must be at `expected_version`, unless the scenario has
    /// said recording the account fails.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        if self.refusing.load(Ordering::Relaxed) {
            return Err("Recording the account failed.".into());
        }
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    /// Every event in the stream, in the order it was appended.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        self.store.events(stream).await
    }
}

/// The accounts confirming and setting a new password keep, whose loads are taken in pairs once the
/// scenario says so.
struct Paired {
    store: Arc<ProjectingEventStore<Store>>,
    pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}

#[async_trait]
impl EventStore for Paired {
    type Event = Event;

    /// Appends `events` to the stream, which must be at `expected_version`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    /// Every event in the stream, in the order it was appended, the load waiting for the other of a
    /// pair where the scenario has said loads are paired.
    ///
    /// # Panics
    ///
    /// Where a lock on the pairing has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        let pairing = self.pairing.lock().expect("the pairing").clone();
        if let Some(pairing) = pairing
            && pairing
                .left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok()
        {
            wait_for_the_other(&pairing.barrier).await?;
        }
        self.store.events(stream).await
    }
}

/// The commentaries' read model, held just after it says what the tournament's commentaries have
/// taken, until whatever is asked at once has been told too, once the scenario says two are. Where
/// nothing is asked at once nothing is held, and one that cannot be told until the other is done,
/// since asking takes a lock of the tournament's, goes on alone after a moment, as it would had
/// nothing held it.
struct HeldAtOnce {
    read_model:
        Arc<croquetscores_infrastructure::commentaries_by_tournament::CommentariesByTournament>,
    holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

#[async_trait]
impl TournamentCommentaries for HeldAtOnce {
    /// The titles and slugs the tournament's commentaries have taken, held until whatever is asked
    /// at once has been told too.
    ///
    /// # Panics
    ///
    /// Where a lock on the holding has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn taken(
        &self,
        tournament: &TournamentId,
        except: Option<&CommentaryId>,
    ) -> Result<CommentariesTaken, Failure> {
        let taken = self.read_model.taken(tournament, except).await?;
        let barrier = self.holding.lock().expect("the holding").clone();
        if let Some(barrier) = barrier {
            // A timeout is the expected end for the request that waits on the tournament's lock,
            // which the other holds until it is kept: it goes on alone, as it would had nothing
            // held it.
            let _ =
                tokio::time::timeout(std::time::Duration::from_millis(250), barrier.wait()).await;
        }
        Ok(taken)
    }

    /// Each commentary of `tournament` with when it last changed, the most recently started first,
    /// its writer not forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<CommentaryChanged>, Failure> {
        self.read_model.of(tournament).await
    }

    /// The tournament's commentaries, the most recently started first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn listed(&self, tournament: &TournamentId) -> Result<Vec<CommentaryListed>, Failure> {
        self.read_model.listed(tournament).await
    }

    /// The commentary of `tournament` found at `slug`, with its comments, or nothing where no
    /// commentary of it has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<CommentaryRead>, Failure> {
        self.read_model.read(tournament, slug).await
    }
}

/// The manager notes' read model, held just after it says which slugs the tournament's notes have
/// taken, as the commentaries' is: until whatever is asked at once has been told too, once the
/// scenario says two are.
struct NotesHeldAtOnce {
    read_model:
        Arc<croquetscores_infrastructure::manager_notes_by_tournament::ManagerNotesByTournament>,
    holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

#[async_trait]
impl TournamentManagerNotes for NotesHeldAtOnce {
    /// The notes of `tournament` not deleted, the most recently written first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<ManagerNoteHeading>, Failure> {
        self.read_model.of(tournament).await
    }

    /// Every slug the notes of `tournament` have, deleted or not, held until whatever is asked at
    /// once has been told too.
    ///
    /// # Panics
    ///
    /// Where a lock on the holding has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn slugs_taken_in(&self, tournament: &TournamentId) -> Result<Vec<String>, Failure> {
        let taken = self.read_model.slugs_taken_in(tournament).await?;
        let barrier = self.holding.lock().expect("the holding").clone();
        if let Some(barrier) = barrier {
            // A timeout is the expected end for the request that waits on the tournament's lock,
            // which the other holds until it is kept: it goes on alone, as it would had nothing
            // held it.
            let _ =
                tokio::time::timeout(std::time::Duration::from_millis(250), barrier.wait()).await;
        }
        Ok(taken)
    }

    /// The note of `tournament` found at `slug`, with what it says, or nothing where no note of it
    /// not deleted has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<ManagerNoteRead>, Failure> {
        self.read_model.read(tournament, slug).await
    }
}

/// The application's hasher, which does what the scenario said is to be done while a password is
/// checked before it checks it: in a task of its own, since what is done is kept in a request of
/// its own, and the signing in it happens during is still underway on this one.
struct Interrupting {
    hasher: Arc<ImportedPasswordHasher>,
    while_checking: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl PasswordHasher for Interrupting {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.hasher.hash(password).await
    }

    /// Whether `password` is the one `hash` was made from, once what the scenario said is done
    /// meanwhile is done.
    ///
    /// # Panics
    ///
    /// Where a lock on what is done has been poisoned by a panic while it was held.
    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        let done = self.while_checking.lock().expect("what is done").take();
        if let Some(done) = done {
            done_meanwhile(done).await?;
        }
        self.hasher.check(password, hash).await
    }
}

/// The accounts found by their Google account, doing what the scenario said the next finding does
/// besides: in a task of its own, since what is done is kept in a request of its own, and the
/// signing in it happens during is still underway on this one.
struct WatchedGoogle {
    read_model:
        Arc<croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount>,
    next: Arc<Mutex<Option<GoogleFinding>>>,
}

#[async_trait]
impl AccountsByGoogleAccount for WatchedGoogle {
    /// The account the Google account `subject` is linked to, where it is linked to one, doing what
    /// the scenario said the next finding does besides.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find(&self, subject: &str) -> Result<Option<AccountId>, Failure> {
        let next = self.next.lock().expect("what the next does").take();
        match next {
            Some(GoogleFinding::TooEarly) => Ok(None),
            Some(GoogleFinding::ThenMeanwhile(done)) => {
                let found = self.read_model.find(subject).await?;
                done_meanwhile(done).await?;
                Ok(found)
            }
            None => self.read_model.find(subject).await,
        }
    }
}

/// The accounts found by their address, doing what the scenario said the next finding does to the
/// account once it is found.
struct WatchedAddress {
    read_model: Arc<AccountsByEmailAddress>,
    next: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl FindsAccountByAddress for WatchedAddress {
    /// The account `address` belongs to, where it has one, doing what the scenario said the next
    /// finding does to it once it is found.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        let found = self.read_model.find(address).await?;
        let next = self.next.lock().expect("what the next does").take();
        if let Some(done) = next {
            done_meanwhile(done).await?;
        }
        Ok(found)
    }
}

#[async_trait]
impl FindsConfirmedAccountByAddress for WatchedAddress {
    /// The account `address` belongs to, where it is confirmed and not forgotten, doing what the
    /// scenario said the next finding does to it once it is found.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find_confirmed(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        let found = self.read_model.find_confirmed(address).await?;
        let next = self.next.lock().expect("what the next does").take();
        if let Some(done) = next {
            done_meanwhile(done).await?;
        }
        Ok(found)
    }
}

// Standing each part up ----------------------------------------------------------------------------

// Registering, asking for a way back in and asking to set a password each stand up the mediator
// when nothing has yet, and are put in the one already there when something has, so that a
// scenario can send a request of one kind carrying the id another kind claimed.

/// Stands up the application's registering, in the mediator already there or in a new one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's registering")]
async fn the_applications_registering(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = RegisterAccountHandler::new(RegisteringWith {
        accounts: PostgresAccounts::accounts(Refusing {
            store: postgres.projecting(),
            refusing: Arc::clone(&world.refusing),
        }),
        by_address: Arc::clone(&postgres.kept.by_address) as _,
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "registering")
        .handle_command(handler)
        .expect("registered");
    validation(world, "registering")
        .register_command(RegisterAccountValidator)
        .expect("registered");
}

/// Confirming, and asking what a link to confirm is worth, are put in the mediator registering
/// stood up, beside registering, over the same accounts, links and validation.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where no mediator,
/// or no validation, stands in front of it yet; where the mediator already has a handler for what
/// it stands up; or where the validation already has a validator for it, or was left poisoned by a
/// validator that panicked.
#[given(expr = "the application's confirming")]
async fn the_applications_confirming(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(Paired {
        store: postgres.projecting(),
        pairing: Arc::clone(&world.confirmations.pairing),
    });
    let worth = WhatAConfirmationLinkIsWorthHandler::new(Arc::clone(&accounts), world.links());
    let handler = ConfirmEmailAddressHandler::new(ConfirmingWith {
        accounts,
        links: world.links(),
        passwords: Arc::new(Argon2PasswordHasher::over(Arc::new(Argon2id::default()))),
        handled: postgres.handled(),
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "confirming")
        .register_command(ConfirmEmailAddressValidator)
        .expect("registered");
    let mediator = mediator(world, "confirming");
    mediator.handle_command(handler).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Put in the mediator registering stands up, over the same accounts, queue, record of emails
/// written, requests already handled and links, so that confirming, stood up beside it, reads the
/// links it sends.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's sending of the confirmation link again")]
async fn the_applications_sending_again(world: &mut Accounts) {
    the_applications_registering(world).await;
    let postgres = stood_up(world).await;
    let handler = SendConfirmationLinkAgainHandler::new(SendingAgainWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    mediator(world, "sending the link again")
        .handle_command(handler)
        .expect("registered");
}

/// Signing in's handler over the accounts, the accounts found by their address, and the
/// application's password hasher; and signing in with Google's beside it, as the application has
/// the two.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's signing in")]
#[given(expr = "the application's signing in with Google")]
async fn the_applications_signing_in(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let hasher = the_application_hasher(world).await;
    let handler = SignInHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.by_address) as _,
        Arc::new(Interrupting {
            hasher,
            while_checking: Arc::clone(&world.while_checking.0),
        }),
    );
    let google = SignInWithGoogleHandler::new(SigningInWithGoogleWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        by_address: Arc::clone(&postgres.kept.by_address) as _,
        by_google: Arc::new(WatchedGoogle {
            read_model: Arc::clone(&postgres.kept.by_google),
            next: Arc::clone(&world.google_finding),
        }),
        addresses: postgres.addresses(),
    });
    // Beside whatever was stood up before it, as every other part is.
    let mediator = if world.mediator.is_some() {
        mediator(world, "signing in")
    } else {
        a_mediator(world, &postgres)
    };
    mediator.handle_command(handler).expect("registered");
    mediator.handle_command(google).expect("registered");
}

// Validated first, though asking has no rules of its own, so that what stands beside it in the
// mediator is validated too.
/// Stands up the application's asking to set a password, in the mediator already there or in a new
/// one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's asking to set a password")]
async fn the_applications_asking_to_set_a_password(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = AskToSetPasswordHandler::new(AskingToSetPasswordWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "asking to set a password")
        .handle_command(handler)
        .expect("registered");
}

/// Over the accounts found by their address, which the scenario can have forget an account just
/// after finding it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's asking for a way back in")]
async fn the_applications_asking_for_a_way_back_in(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = ResetPasswordHandler::new(ResettingWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        by_address: Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        handled: postgres.handled(),
        links: world.links(),
    });
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "asking for a way back in")
        .handle_command(handler)
        .expect("registered");
    validation(world, "asking for a way back in")
        .register_command(ResetPasswordValidator)
        .expect("registered");
}

/// Setting, and asking what a link to set a new password is worth, are put in the mediator asking
/// for a way back in, or asking to set a password, stood up, over the same accounts, links and
/// record of requests carried out, with the application's password hasher.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where no mediator, or no validation, stands in
/// front of it yet; where the mediator already has a handler for what it stands up; or where the
/// validation already has a validator for it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's setting of new passwords")]
async fn the_applications_setting(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let worth = WhatASetNewPasswordLinkIsWorthHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        world.links(),
        postgres.handled(),
    );
    let handler = SetNewPasswordHandler::new(SettingWith {
        // Its loads taken in pairs once the scenario says so, so that two settings sent at once
        // have both read the account before either goes on, in the reading and in the writing.
        accounts: PostgresAccounts::accounts(Paired {
            store: postgres.projecting(),
            pairing: Arc::clone(&world.confirmations.pairing),
        }),
        links: world.links(),
        passwords: passwords as Arc<dyn PasswordHasher>,
        handled: postgres.handled(),
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "setting a new password")
        .register_command(SetNewPasswordValidator)
        .expect("registered");
    let mediator = mediator(world, "setting a new password");
    mediator.handle_command(handler).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Put in the mediator asking for a way back in stood up, over the same accounts, with the
/// application's password hasher and the email queue.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where no mediator, or no validation, stands in
/// front of it yet; where the mediator already has a handler for what it stands up; or where the
/// validation already has a validator for it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of passwords")]
async fn the_applications_changing_passwords(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let handler = ChangePasswordHandler::new(ChangingWith {
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        passwords: passwords as Arc<dyn PasswordHasher>,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        transactions: Arc::clone(&postgres.kept.unit_of_work) as Arc<dyn Transactions>,
        breached: Arc::clone(&world.breaches) as _,
    });
    validation(world, "changing a password")
        .register_command(ChangePasswordValidator)
        .expect("registered");
    mediator(world, "changing a password")
        .handle_command(handler)
        .expect("registered");
}

/// Stands up the application's changing of names, in the mediator already there or in a new one.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of names")]
async fn the_applications_changing_names(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = ChangeNameHandler::new(PostgresAccounts::accounts(postgres.projecting()));
    // Beside what is already stood up, as a tournament's pages name an account by what it is called
    // now, so that a scenario about them can change it. So it comes after the application's
    // tournaments, which stand up a mediator of their own.
    if world.mediator.is_none() {
        a_mediator(world, &postgres);
    }
    mediator(world, "changing a name")
        .handle_command(handler)
        .expect("registered");
    validation(world, "changing a name")
        .register_command(ChangeNameValidator)
        .expect("registered");
}

/// Asking to move, moving and asking what a link to move is worth, put in the mediator registering
/// stands up, beside registering, over the same accounts, queue and links, with the application's
/// password hasher.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; where the mediator already has a handler for what
/// it stands up; or where the validation already has a validator for it, or was left poisoned by a
/// validator that panicked.
#[given(expr = "the application's changing of email addresses")]
async fn the_applications_changing_email_addresses(world: &mut Accounts) {
    the_applications_registering(world).await;
    let postgres = stood_up(world).await;
    let passwords = the_application_hasher(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let asking = AskToChangeEmailAddressHandler::new(AskingToMoveWith {
        accounts: Arc::clone(&accounts),
        // Which the scenario can have forget an account just after finding it, as asking for a way
        // back in's can.
        by_address: Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
        addresses: postgres.addresses(),
        passwords: passwords as Arc<dyn PasswordHasher>,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        written: postgres.written(),
        links: world.links(),
    });
    let moving = ChangeEmailAddressHandler::new(MovingWith {
        accounts: Arc::clone(&accounts),
        addresses: postgres.addresses(),
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        links: world.links(),
    });
    let worth = WhatAMovingLinkIsWorthHandler::new(accounts, world.links());
    validation(world, "asking to move an account")
        .register_command(AskToChangeEmailAddressValidator)
        .expect("registered");
    let mediator = mediator(world, "moving an account");
    mediator.handle_command(asking).expect("registered");
    mediator.handle_command(moving).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// Finding profiles, asked in a read-only transaction, as every query is, with the application's
/// password hasher beside it, for the accounts given a password.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's finding of profiles")]
async fn the_applications_finding_of_profiles(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    the_application_hasher(world).await;
    let handler = AccountProfileHandler::new(PostgresAccounts::accounts(postgres.projecting()));
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

/// What the accounts page asks of the application: giving roles, over the accounts found by their
/// address, and taking them and listing who holds them, over the accounts found by the roles they
/// hold.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's accounts")]
async fn the_applications_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let giving = AddRoleHandler::new(
        Arc::clone(&accounts),
        Arc::new(WatchedAddress {
            read_model: Arc::clone(&postgres.kept.by_address),
            next: Arc::clone(&world.confirmations.address_finding.0),
        }),
    );
    let taking = RemoveRoleHandler::new(
        Arc::clone(&accounts),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(giving).expect("registered");
    mediator.handle_command(taking).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(AccountsWithRoleHandler::new(
            Arc::clone(&accounts),
            Arc::clone(&postgres.kept.by_role) as _,
        ))
        .expect("registered");
    validation(world, "giving a role")
        .register_command(AddRoleValidator)
        .expect("registered");
}

/// Making keys, with the keys the site makes, and listing an account's keys, asked in a read-only
/// transaction, as every query is.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's creating of API keys")]
async fn the_applications_creating_of_api_keys(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let making = CreateApiKeyHandler::new(Arc::clone(&accounts), Arc::new(CryptoApiKeys));
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(making).expect("registered");
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(ApiKeysOfAccountHandler::new(accounts))
        .expect("registered");
    validation(world, "making a key")
        .register_command(CreateApiKeyValidator)
        .expect("registered");
}

/// Making keys, as creating them is stood up, and knowing who a key sent belongs to, asked of the
/// accounts by API key, as every request an app makes asks it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's identifying of API keys")]
async fn the_applications_identifying_of_api_keys(world: &mut Accounts) {
    the_applications_creating_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "knowing who a key belongs to")
        .handle_query(IdentifyApiKeyHandler::new(
            Arc::clone(&postgres.kept.by_api_key) as _,
            Arc::new(CryptoApiKeys),
        ))
        .expect("registered");
}

/// Changing the limits of keys, beside making, listing and knowing them, with the keys found by
/// their ids in the accounts by API key.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's changing of the limits of API keys")]
async fn the_applications_changing_of_the_limits_of_api_keys(world: &mut Accounts) {
    the_applications_identifying_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    let changing = ChangeApiKeyLimitsHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.by_api_key) as _,
    );
    mediator(world, "changing a key's limits")
        .handle_command(changing)
        .expect("registered");
    validation(world, "changing a key's limits")
        .register_command(ChangeApiKeyLimitsValidator)
        .expect("registered");
}

/// Revoking keys, beside making and listing them, and knowing them, so that a key revoked can be
/// shown to be known to nobody.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's revoking of API keys")]
async fn the_applications_revoking_of_api_keys(world: &mut Accounts) {
    the_applications_identifying_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "revoking a key")
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    validation(world, "revoking a key")
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
}

/// Listing the keys of every account, found in the accounts by API key, beside revoking keys and
/// changing their limits, which change what is listed.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's listing of every account's API keys")]
async fn the_applications_listing_of_every_accounts_api_keys(world: &mut Accounts) {
    the_applications_changing_of_the_limits_of_api_keys(world).await;
    let postgres = stood_up(world).await;
    mediator(world, "revoking a key")
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    validation(world, "revoking a key")
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
    mediator(world, "listing every account's keys")
        .handle_query(ApiKeysOfEveryAccountHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::clone(&postgres.kept.by_api_key) as _,
        ))
        .expect("registered");
}

/// Asking to forget an account, forgetting it, and asking what a link to confirm forgetting is
/// worth, over the accounts found by their roles, which say who the administrators are.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's forgetting of accounts")]
async fn the_applications_forgetting_of_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let asking = AskToForgetAccountHandler::new(
        Arc::clone(&accounts),
        Arc::clone(&postgres.kept.keeping.queue) as _,
        world.links(),
    );
    let forgetting = ForgetAccountHandler::new(
        Arc::clone(&accounts),
        world.links(),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let worth = WhatAForgettingLinkIsWorthHandler::new(
        accounts,
        world.links(),
        Arc::clone(&postgres.kept.by_role) as _,
    );
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(asking).expect("registered");
    mediator.handle_command(forgetting).expect("registered");
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(worth).expect("registered");
}

/// A mediator running each report in a transaction of its own, as whatever found the service down
/// asks it, which reporting is put in once the scenario says where the administrator is.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says.
#[given(expr = "the application's reporting of unreachable services")]
async fn the_applications_reporting_of_unreachable_services(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    a_mediator(world, &postgres);
}

/// Where the site is set up to tell its administrator, which reporting is made with.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where no mediator,
/// or no validation, stands in front of it yet; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the site's administrator is at {string}")]
async fn the_administrator_is_at(world: &mut Accounts, address: String) {
    let postgres = stood_up(world).await;
    let reporting = ReportUnreachableServiceHandler::new(
        Arc::clone(&postgres.kept.keeping.queue) as _,
        postgres.written(),
        &address,
    );
    mediator(world, "reporting a service unreachable")
        .handle_command(reporting)
        .expect("registered");
}

/// Reading and pruning the server's log, over the accounts that say who is an administrator and the
/// log kept in the scenario's database, asked in a read-only transaction, as every query is. What
/// is in the log is put there by the scenario's own steps, as the logger's stream would have
/// written it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's server log")]
async fn the_applications_server_log(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let log = Arc::new(PostgresServerLog::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    let pruning = PruneLogHandler::new(Arc::clone(&accounts), Arc::clone(&log) as _);
    let mediator = a_mediator(world, &postgres);
    mediator.handle_command(pruning).expect("registered");
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator
        .handle_query(LogEntriesHandler::new(accounts, log))
        .expect("registered");
}

/// Asking when an account may ask again, which is read from what was written and asked in a
/// read-only transaction as every query is. Asking itself is put in the mediator once the people to
/// ask are named, since they are what its handler is made with.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's asking for emergency access")]
async fn the_applications_asking_for_emergency_access(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let handler = WhenEmergencyAccessMayBeAskedAgainHandler::new(postgres.written());
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

/// Stands up the application's asking for emergency access, with the emergency contacts at
/// `contacts`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
async fn asking_the(world: &mut Accounts, contacts: Vec<String>) {
    let postgres = stood_up(world).await;
    let handler = AskForEmergencyAccessHandler::new(
        PostgresAccounts::accounts(postgres.projecting()),
        Arc::clone(&postgres.kept.keeping.queue) as _,
        postgres.written(),
        contacts,
    );
    mediator(world, "asking for emergency access")
        .handle_command(handler)
        .expect("registered");
}

/// Puts asking for emergency access, with the emergency contacts at `first` and `second`, in the
/// mediator.
///
/// # Panics
///
/// As `asking_the` does: where the scenario's database cannot be made or reached, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
#[given(expr = "the emergency contacts are at {string} and {string}")]
async fn the_contacts_are_at(world: &mut Accounts, first: String, second: String) {
    asking_the(world, vec![first, second]).await;
}

/// Puts asking for emergency access, with no emergency contacts, in the mediator.
///
/// # Panics
///
/// As `asking_the` does: where the scenario's database cannot be made or reached, nothing stands in
/// front of asking for emergency access to send it, or its handler is already registered.
#[given(expr = "no emergency contacts are set")]
async fn no_contacts(world: &mut Accounts) {
    asking_the(world, Vec::new()).await;
}

/// What is done to tournaments, over the tournaments and the accounts that run them, with every
/// address a tournament has been found at, and the administrator told of what they would want to
/// know of at "administrator@example.com". Accounts are found by their address over the read model
/// the scenario can have forget an account just after finding it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's tournaments")]
async fn the_applications_tournaments(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let with = TournamentsWith {
        tournaments: PostgresAccounts::tournaments(postgres.projecting()),
        accounts: PostgresAccounts::accounts(postgres.projecting()),
        addresses: Arc::clone(&postgres.kept.tournament_addresses) as _,
        queue: Arc::clone(&postgres.kept.keeping.queue) as _,
        administrator_email_address: "administrator@example.com".to_owned(),
    };
    let watched = Arc::new(WatchedAddress {
        read_model: Arc::clone(&postgres.kept.by_address),
        next: Arc::clone(&world.confirmations.address_finding.0),
    });
    let holding = Arc::clone(&world.commentaries.holding);
    let listed = Arc::new(HeldAtOnce {
        read_model: Arc::clone(&postgres.kept.commentaries),
        holding,
    });
    let countries = Arc::clone(&world.world_rankings.listed_countries);
    let headings = Arc::new(NotesHeldAtOnce {
        read_model: Arc::clone(&postgres.kept.manager_notes),
        holding: Arc::clone(&world.manager_notes.holding),
    });
    // Asked inside the request's own transaction, as the rest of what the request reads is.
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        PostgresAccounts::tournaments(postgres.projecting()),
        PostgresAccounts::competitions(postgres.projecting()),
    ));
    let parts = TournamentParts {
        postgres: &postgres,
        with: &with,
        games: &games,
        listed: &listed,
        headings: &headings,
        watched: &watched,
    };
    let mediator = a_mediator(world, &postgres);
    register_tournament_parts(mediator, &parts);
    register_competition_entries(mediator, &parts);
    register_games(mediator, &parts);
    register_competition_pages(mediator, &parts);
    register_public_competitions(mediator, &parts);
    register_public_rankings_and_moves(mediator, &parts);
    register_roles_and_events(mediator, &parts);
    register_tournament_lists(mediator, &parts);
    register_website_lists(mediator, &parts);
    mediator
        .handle_query(TournamentsInUnlistedCountriesHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::new(TournamentsByWebsite::new(Arc::clone(
                &postgres.kept.unit_of_work,
            ))),
            countries,
        ))
        .expect("registered");
    register_notes_and_commentaries(mediator, &parts);
    register_scorers_and_representing(mediator, &parts);
    mediator
        .handle_command(UpdateTournamentHandler::new(with))
        .expect("registered");
    let validating = validation(world, "the application's tournaments");
    register_tournament_validators(&validating);
    register_competition_validators(&validating);
}

/// What the application's tournaments are stood up over, handed to each part of standing them up.
struct TournamentParts<'a> {
    postgres: &'a PostgresAccounts,
    with: &'a TournamentsWith<Arc<ProjectingEventStore<Store>>>,
    games: &'a Arc<dyn Games>,
    listed: &'a Arc<HeldAtOnce>,
    headings: &'a Arc<NotesHeldAtOnce>,
    watched: &'a Arc<WatchedAddress>,
}

/// Registers, for the application's tournaments, the tournament itself, its players and teams, and
/// the blocks and swisses that are changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
fn register_tournament_parts(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
}

/// Registers, for the application's tournaments, tests, competitions archived and restored, and the
/// players entered in, moved within, withdrawn from and removed from them.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
fn register_competition_entries(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_games(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_competition_pages(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_public_competitions(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_public_rankings_and_moves(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
/// scorers given and taken off, tournaments archived, deleted and restored, and, asked in a
/// read-only transaction, a tournament's events.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
fn register_roles_and_events(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
    // Asked in a read-only transaction, as every query is.
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &parts.postgres.kept.unit_of_work,
    )));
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
fn register_tournament_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
        .handle_query(SearchHandler::new(
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the competitions named on a website, and the
/// tournaments upcoming, in a year, for apps, archived, and whose year changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
fn register_website_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_notes_and_commentaries(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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
fn register_scorers_and_representing(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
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

/// Registers, for the application's tournaments, the validators of what is said of the tournament,
/// its players and teams, and of moving them.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
fn register_tournament_validators(validating: &ValidationBehaviour) {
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

/// Registers, for the application's tournaments, the validators of what is said of competitions,
/// games, scorers, manager notes and commentaries.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
fn register_competition_validators(validating: &ValidationBehaviour) {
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

/// The application's tournaments, with making and revoking keys beside them in the one mediator,
/// and asking what a key may do in a tournament: the key known as every request an app makes knows
/// it, from the accounts by API key, and the part its account has asked of the tournaments by
/// account.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's tournaments and API keys")]
async fn the_applications_tournaments_and_api_keys(world: &mut Accounts) {
    the_applications_tournaments(world).await;
    let postgres = stood_up(world).await;
    let mediator = mediator(world, "making a key");
    mediator
        .handle_command(CreateApiKeyHandler::new(
            PostgresAccounts::accounts(postgres.projecting()),
            Arc::new(CryptoApiKeys),
        ))
        .expect("registered");
    mediator
        .handle_command(RevokeApiKeyHandler::new(PostgresAccounts::accounts(
            postgres.projecting(),
        )))
        .expect("registered");
    mediator
        .handle_query(WhatAKeyMayDoInTournamentHandler::new(
            IdentifyApiKeyHandler::new(
                Arc::clone(&postgres.kept.by_api_key) as _,
                Arc::new(CryptoApiKeys),
            ),
            Arc::clone(&postgres.kept.tournaments_by_account) as _,
        ))
        .expect("registered");
    let validating = validation(world, "making a key");
    validating
        .register_command(CreateApiKeyValidator)
        .expect("registered");
    validating
        .register_command(RevokeApiKeyValidator)
        .expect("registered");
}

/// The application's games, each asking a request of its own, as an operation's asking is part of
/// the request it serves.
struct GamesInARequest {
    games: GamesKeptByCompetitions<Arc<ProjectingEventStore<Store>>>,
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Games for GamesInARequest {
    /// Whether `player` has played any game in use in `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn has_played(
        &self,
        tournament: &TournamentId,
        player: &TournamentPlayerId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.has_played(tournament, player))
            .await
    }

    /// Whether changing the knockout `competition` of `tournament` to a draw of `draw`'s shape
    /// moves a player who has played in it, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn moves_a_player_who_has_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
        draw: &KnockoutDraw,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| {
                self.games
                    .moves_a_player_who_has_played(tournament, competition, draw)
            })
            .await
    }

    /// Which rounds of the knockout `competition` of `tournament` have a match won by playing it,
    /// and which have any game in use, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn knockout_rounds_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<KnockoutRoundsPlayed, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.knockout_rounds_played(tournament, competition))
            .await
    }

    /// Whether the player of a team `player` has played any game in use in any of the tests of
    /// `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn team_player_has_played(
        &self,
        tournament: &TournamentId,
        player: &TeamPlayerId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.team_player_has_played(tournament, player))
            .await
    }

    /// Every player who has played any game in use in `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<std::collections::HashSet<TournamentPlayerId>, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.players_who_have_played(tournament))
            .await
    }

    /// Every player of a team who has played any game in use in any of the tests of `tournament`,
    /// asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn team_players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<std::collections::HashSet<TeamPlayerId>, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.team_players_who_have_played(tournament))
            .await
    }

    /// Whether the competition `competition` of `tournament` has any game kept, not only one in
    /// use, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn has_any_in(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.has_any_in(tournament, competition))
            .await
    }

    /// What has been played in the test `test` of `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn played_in(
        &self,
        tournament: &TournamentId,
        test: &CompetitionId,
    ) -> Result<TestPlayed, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.played_in(tournament, test))
            .await
    }
}

/// The application's tournaments, and its games: the ones the tournaments' competitions keep, read
/// from the event store as an operation would.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where the mediator
/// already has a handler for what it stands up; or where the validation already has a validator for
/// it, or was left poisoned by a validator that panicked.
#[given(expr = "the application's games")]
async fn the_applications_games(world: &mut Accounts) {
    the_applications_tournaments(world).await;
    let postgres = stood_up(world).await;
    let games = GamesInARequest {
        games: GamesKeptByCompetitions::new(
            PostgresAccounts::tournaments(postgres.projecting()),
            PostgresAccounts::competitions(postgres.projecting()),
        ),
        unit_of_work: Arc::clone(&postgres.kept.unit_of_work),
    };
    world.tournaments.games = Some(Opaque(Arc::new(games) as Arc<dyn Games>));
}
