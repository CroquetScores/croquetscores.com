//! The composition root, in `serving/server.rs`: the application, and how it is built from the
//! settings.

use crate::readers::reader_check::ReaderCheck;
use crate::requests::requested_at::{Clock, machine_clock, moment_of};
use crate::test_control::reader_check::StandInReaderCheck;
use crate::test_control::{TestControl, clock::SettableClock};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_infrastructure::config::Config;
use croquetscores_infrastructure::database::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::database::pool::{PoolSettings, create_pool};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::EventRegistry;
use croquetscores_infrastructure::events::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::events::player_event_anonymising::PlayerEventAnonymising;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::passwords::have_i_been_pwned::{
    self, HaveIBeenPwnedPasswords, PWNED_PASSWORDS_RANGE,
};
use croquetscores_infrastructure::postgres::event_store::{InTurn, PostgresEventStore};
use croquetscores_infrastructure::read_models::rebuild::Rebuilding;
use croquetscores_infrastructure::read_models::rebuild::{ReadModelsRebuild, RebuildProgress};
use sqlx::PgPool;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::event_store::{ApplicationEventStore, SiteEventStore};
use super::operations::{put_together, read_models};
use super::readers::judging_readers;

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
    pub(super) test_control: Option<TestControl>,
    // The account keys, kept with the site's key the settings give, which the events are sealed
    // with, the email queue seals with, and the key is changed from: made once, so that the
    // setting is read in one place.
    pub(super) account_keys: Arc<AccountKeys>,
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
