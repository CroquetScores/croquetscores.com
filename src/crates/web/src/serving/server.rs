//! The composition root (server.feature): where the application is put together, once, and the
//! only file outside the infrastructure that names a concrete implementation (docs/SETUP.md section
//! 7.8).
//!
//! A route knows nothing of the application but the mediator. So the mediator's behaviours, the
//! transactions and the event store are chosen here and nowhere else, and a route is handed the
//! mediator through the router it is put on.
//!
//! What is not here yet is left out until the item that brings it, rather than stood in for: a
//! handler registered with nothing to send it is wiring no scenario holds, so a route brings its
//! handler here with it ([`api::give_the_api_its_operations`]). The parts every request goes through are
//! applied to the router in turn, the way the security headers are ([`router`]). The test control
//! is laid over the router that way too, on a site given a token and on no other. It makes accounts
//! by the commands the pages of accounts send, which are registered on every site
//! ([`accounts::give_the_accounts_their_operations`]), and registers only what nothing but the control sends
//! ([`control::give_the_control_accounts`]). It makes tournaments, with their commentaries and their
//! comments and their teams, by the commands the site's own pages and dialogs send, so it registers
//! none of those itself ([`control::give_the_control_tournaments`]): starting a commentary, changing its
//! title and adding, editing and deleting a comment are registered on every site, since a
//! tournament's public pages send them ([`pages::give_the_notes_and_commentaries_their_operations`]).
//!
//! What judges whoever is registering, and says whether a password has been breached, is chosen
//! here too: the services themselves on a site given no token, and the test control's stand-in on a
//! site given one (`test_control/reader_check.rs`), so that a site with the control never asks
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
//! The limit on pages (`requests/page_limit.rs`) counts by the address of the connection too, so it is laid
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

pub mod accounts;
pub mod admin;
pub mod api;
pub mod control;
pub mod pages;

use croquetscores_infrastructure::read_models::rebuild::Rebuilding;
use sha2::Digest;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use axum::Router;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::manager_note::{
    ManagerNote, ManagerNoteId, ManagerNoteState,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId, TournamentState};
use croquetscores_infrastructure::config::{Config, RecaptchaKeys};
use croquetscores_infrastructure::database::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::database::pool::{PoolSettings, create_pool};
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::EventRegistry;
use croquetscores_infrastructure::events::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::events::player_event_anonymising::PlayerEventAnonymising;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::outside::recaptcha_reader_check::{
    self, RECAPTCHA_SITE_VERIFY, RecaptchaReaderCheck,
};
use croquetscores_infrastructure::passwords::argon2id::Argon2id;
use croquetscores_infrastructure::passwords::have_i_been_pwned::{
    self, HaveIBeenPwnedPasswords, PWNED_PASSWORDS_RANGE,
};
use croquetscores_infrastructure::passwords::imported_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::passwords::sha1_hasher::Sha1PasswordHasher;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres::event_store::{InTurn, PostgresEventStore};
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::read_models::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::read_models::rebuild::{ReadModelsRebuild, RebuildProgress};
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournaments::Tournaments;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use sha2::Sha256;
use sqlx::PgPool;

use self::accounts::give_the_api_keys_their_operations;
use self::admin::{
    give_the_admin_its_administration, give_the_admin_its_competitions, give_the_admin_its_lists,
    give_the_admin_its_notes, give_the_admin_its_players, give_the_admin_its_teams,
};
use self::api::give_the_api_its_operations;
use self::pages::{
    give_the_help_its_search, give_the_home_page_its_operations,
    give_the_notes_and_commentaries_their_operations, give_the_search_its_operations,
    give_the_sitemap_its_operations, give_the_tournament_pages_their_operations,
};
use crate::alerts::database_outage::{DatabaseOutage, TellingTheAdministrator};
use crate::alerts::error_report::{EmailedErrorReport, TellingOfFailures};
use crate::discovery::search_engines::{ask_search_engines, register_robots_file};
use crate::discovery::security_txt::register_security_file;
use crate::discovery::web_app_manifest::link_the_manifest;
use crate::email::email_queue_sending::QueueToSend;
use crate::languages::page_words::{Language, speak_to_requests};
use crate::page::page_preview::preview_pages;
use crate::page::theme::read_themes;
use crate::readers::reader::{Reader, know_the_reader};
use crate::readers::reader_check::{Judgement, ReaderCheck};
use crate::requests::answered_to_the_end::answer_to_the_end;
use crate::requests::cross_site::refuse_cross_site;
use crate::requests::log::log_requests;
use crate::requests::page_limit::limit_pages;
use crate::requests::requested_at::{Clock, machine_clock, moment_of, stamp_requests};
use crate::requests::security_headers::register_security_headers;
use crate::serving::errors::{ErrorMapping, map_errors, not_there, not_there_with_null_characters};
use crate::serving::maintenance::{Maintenance, refuse_while_database_access_is_off};
use crate::serving::site::place_requests;
use crate::test_control::reader_check::StandInReaderCheck;
use crate::test_control::{TestControl, clock::SettableClock, register_test_control};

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
                    have_i_been_pwned::DEFAULT_WAIT,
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
/// (`cli/export_tournaments.feature`). No page asks for them, so the site is not given them.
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
// again (read_models/rebuild.rs), written out twice because the rebuild's is of what it can make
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
        Box::new(ConfirmedAccounts::new(on())),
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
    /// The proxies whose word is taken for the host a request was sent to (`requests/trusted_proxy.rs`).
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
    /// How many pages an address may ask for in a minute (`requests/page_limit.rs`), and nothing for a site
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

/// The site as it is served: `routes`, each able to reach the mediator as the state of the router
/// it is on, and nothing else of the application, with an address nothing answers answered as not
/// there. Every request is stamped with the moment the clock read as it arrived
/// (`requests/requested_at.rs`), placed on the website it was sent to (site.rs), spoken to in its language
/// (`languages/page_words.rs`), read for its theme (theme.rs), refused while database access is off
/// but for an administrator turning it on again, before its reader is asked (maintenance.rs), read
/// for its reader (reader.rs), counted against the pages its address may ask for in a minute where
/// `serving` gives an allowance (`requests/page_limit.rs`), and refused where it would change something and
/// came from another site (`requests/cross_site.rs`); every page a reader is sent to is given its canonical
/// link and its preview as it leaves all of those (`page_preview.rs`); every failure is answered as
/// errors.rs says, over all of those, since an error page is drawn with them; every page, an error
/// page included, is given the links to the manifest and to the website's pictures
/// (`web_app_manifest.rs`); every answer, an error page included, tells search engines what they
/// are asked (`search_engines.rs`); the security headers are laid over the whole of it
/// (`requests/security_headers.rs`); and every request is logged as it arrives and once it is answered, over
/// all of that (`requests/log.rs`). The robots file is added to the routes here, since every site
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
