//! The composition root (server.feature): where the application is put together, once, and the
//! only file outside the infrastructure that names a concrete implementation, as `server.ts` is
//! for the TypeScript site (SETUP.md section 7.8).
//!
//! A route knows nothing of the application but the mediator. So the mediator's behaviours, the
//! transactions and the event store are chosen here and nowhere else, and a route is handed the
//! mediator through the router it is put on.
//!
//! What `server.ts` puts together and the Rust site does not yet have is left out until the item
//! that brings it, rather than stood in for: the routes and pages, and the handlers they send to,
//! since a handler registered with nothing to send it is wiring no scenario holds; the log's copy
//! in the database, the sessions, the email queue, the help and its search, and the world
//! rankings. Each is added here by its own item, as a part applied to the router in
//! turn, the way the security headers are. The test control is laid over the router that way too,
//! on a site given a token and on no other, and has so far only the parts its feature's rules have
//! brought.
//!
//! The errors are applied (errors.rs), and with them what an error page is drawn from: the website
//! a request is for, the language it is spoken to in, its theme and its reader. Who the reader is
//! is handed in by whatever serves the site ([`Serving`]), since what it stands on is not in Rust
//! yet: the sessions. So is what tells the administrator of a failure, as [`ErrorMapping`] takes
//! it, since what sends email is chosen with the rest of what the site is served with and nothing
//! here serves it yet: the error report, made here from the settings ([`report_failures`]), and
//! the database outage, made here from them too ([`tell_of_outages`]). Each tells
//! the administrator the settings name, from that address, in an email written by the site's
//! email writer and handed straight to whatever sends email, without the queue.
//!
//! The switch for maintenance is in Rust (maintenance.rs) and is not applied here yet: it is laid
//! beneath the placing of a request, its language and its theme, and over what knows the reader,
//! which are all laid here. Whatever first serves the site lays it there, and keeps the switch
//! where the TypeScript site keeps it (file_database_access.rs), with a setting for where that is.
//!
//! The assets are in Rust (assets.rs) and are not applied here yet either: they count the reader
//! by the address of the connection, which a router has only when it is served from a socket with
//! `into_make_service_with_connect_info::<SocketAddr>()`, and nothing here listens on one yet.
//! Whatever first serves the site applies them and serves it that way.
//!
//! The limit on pages is in Rust (page_limit.rs) and is not applied here either, for the same
//! reason: it counts by the address of the connection, as the assets do. Whatever first serves the
//! site from a socket lays it over the routes and their fallback, so that an address nothing
//! answers is counted as a page is, and beneath what knows the reader, since a reader who is signed
//! in is not counted, with the allowance the settings give (`page_requests_a_minute`), the proxies they
//! believe and the application's clock; until then `page_rate_limit.steps.rs` lays it there.
//!
//! The sending of the email queue is in Rust (email_queue_sending.rs) and is not started here
//! either: it is started once the site is listening, and stopped as it stops, and nothing here
//! listens yet. Whatever first serves the site has the Postgres queue answer what the sending asks
//! of it, and starts it.

use std::sync::Arc;

use axum::Router;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::email_writer::EmailWriter;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_application::projection::Projection;
use croquetscores_application::validation_behaviour::ValidationBehaviour;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::account_keys::AccountKeys;
use croquetscores_infrastructure::account_names::AccountNames;
use croquetscores_infrastructure::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::competition_games::CompetitionGames;
use croquetscores_infrastructure::config::Config;
use croquetscores_infrastructure::event_registry::EventRegistry;
use croquetscores_infrastructure::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::pool::{PoolSettings, create_pool};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::tournament_contents::TournamentContents;
use croquetscores_infrastructure::tournaments::Tournaments;
use croquetscores_infrastructure::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use sqlx::PgPool;

use crate::database_outage::{DatabaseOutage, TellingTheAdministrator};
use crate::error_report::{EmailedErrorReport, TellingOfFailures};
use crate::errors::{ErrorMapping, map_errors, not_there};
use crate::language::{Language, speak_to_requests};
use crate::reader::{Reader, know_the_reader};
use crate::requested_at::{Clock, machine_clock, stamp_requests};
use crate::security_headers::register_security_headers;
use crate::site::place_requests;
use crate::test_control::{SettableClock, TestControl, register_test_control};
use crate::test_control_event_store::{ReadsRefusable, Work};
use crate::theme::read_themes;

/// Where every event is kept, with every projection given each as it is appended.
pub type ApplicationEventStore<R> = ProjectingEventStore<PostgresEventStore<R>>;

/// The application, put together. Its events are the site's own unless a scenario gives
/// examples in their place.
pub struct Application<R: EventRegistry = SiteEvents> {
    /// The connections everything here shares. Opened only as they are asked for.
    pub pool: PgPool,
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
    // The test control, made with the clock it sets, on a site given a token and on no other.
    test_control: Option<TestControl>,
    // The account keys, kept with the site's key the settings give, which the events are sealed
    // with and the key is changed from: made once, so that the setting is read in one place.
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
    /// place of the key the settings give, and rewrites no event (changing_the_site_key.feature).
    /// What the maintenance script that changes the site's key runs, as `changeSiteKey` is for
    /// the TypeScript site's (scripts/change-site-key.mjs).
    ///
    /// One transaction, so that a change that fails part of the way leaves every key as it was,
    /// still read with the key the site is using. The application goes on with the key it was
    /// built with: a site started with the old key afterwards is refused every account's key, as
    /// another site's, so the setting is changed to the new key before it is started again.
    ///
    /// The site is stopped first, as the script says. Nothing here is locked, as nothing is in the
    /// TypeScript site's: an account registered, or an email queued with no account, by a site
    /// still serving while this runs would be kept with the old key, and refused once the site is
    /// started with the new one.
    ///
    /// # Errors
    ///
    /// `AccountKeys.SiteKeyMissing` for a new key of nothing, `AccountKeys.WrongSiteKey` or
    /// `AccountKeys.Tampered` for what the key the site is using cannot read, or the database's
    /// failure. Nothing is changed for any of them.
    pub async fn change_site_key(&self, new_site_key: &str) -> Result<(), Failure> {
        self.unit_of_work
            .in_transaction(|| self.account_keys.change_site_key(new_site_key))
            .await
    }
}

impl<R: EventRegistry> std::fmt::Debug for Application<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Application")
            .finish_non_exhaustive()
    }
}

/// The application as the site runs it: the site's own events, and every read model the Rust
/// site has projected from them.
///
/// # Errors
///
/// When the database's address cannot be read, or there is no site's key to keep account keys
/// with. Nothing is connected to yet.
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
    // as they are kept, whatever kinds of event the store is given, as server.ts seals them.
    let account_keys = Arc::new(AccountKeys::new(
        Arc::clone(&unit_of_work),
        Some(&config.account_encryption_key),
    )?);
    let sealing = AccountEventSealing::new(Arc::clone(&account_keys), Arc::clone(&unit_of_work));
    let kept = PostgresEventStore::sealed(Arc::clone(&unit_of_work), events, Arc::new(sealing));
    // server.ts puts the store behind one whose reads the test control can refuse, on a site with
    // the control. That store and what tells it are in Rust (below), but the control they are part
    // of is not, nor a router that serves it, so every site is handed the store itself until the
    // control's own item puts them in front of it, on a site given the token and no other.
    let event_store = Arc::new(ProjectingEventStore::new(kept, projections(&unit_of_work)));

    // A clock anything can move is made only for a site that has the control, as server.ts makes
    // its settable clock, so that no other site has one; and that site is served with it.
    let test_control = config
        .test_control_token
        .as_deref()
        .map(|token| TestControl::new(token, SettableClock::over(machine_clock()), pool.clone()));
    let clock = test_control
        .as_ref()
        .map_or_else(machine_clock, TestControl::clock);

    Ok(Application {
        pool,
        config,
        mediator,
        validation,
        unit_of_work,
        event_store,
        clock,
        test_control,
        account_keys,
    })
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
// again and this is of what is projected, and the two traits are not one. server.ts keeps them in
// one list so that a read model is never projected and left out of a rebuild; here nothing holds
// that yet, so a read model added to either is added to both. The rebuild through the site
// (rebuildingReadModels.feature, still to be converted) is where it will be held.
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

/// What tells the administrator of a failure of the server's own (error_report.rs), as `server.ts`
/// makes it: the administrator the settings name is told, from that same address, as the database
/// outage tells them, in an email written by `writer` and handed straight to `sender`, which is
/// whatever sends the site's email, without the queue. What serves the site hands it to the error
/// mapping ([`ErrorMapping`]) with the rest of what a failure is answered with.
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

/// What tells the administrator that the database cannot be reached (database_outage.rs), as
/// `server.ts` makes it: the administrator the settings name is told, from that same address, at
/// most once in each interval the settings say, in an email written by `writer` and handed
/// straight to `sender`, without the queue, which is in the database and so is down with it. What
/// serves the site hands it to the error mapping ([`ErrorMapping`]) beside the error report.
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

/// What the site is served with, besides its routes.
pub struct Serving {
    /// The one mediator, which each route reaches as the state of the router it is on.
    pub mediator: Arc<Mediator>,
    /// What every request is stamped from.
    pub clock: Clock,
    /// The languages the site offers, the first being the one it falls back to.
    pub languages: Vec<Language>,
    /// Who the reader of a request is.
    pub reader: Arc<dyn Reader>,
    /// The proxies whose word is taken for the host a request was sent to (trusted_proxy.rs).
    pub trusted_proxies: Vec<String>,
    /// What a failure is drawn with and told of.
    pub errors: ErrorMapping,
    /// The test control, on a site given a token, and nothing on any other (test_control.rs).
    pub test_control: Option<TestControl>,
}

/// The site as it is served: `routes`, each able to reach the mediator as the state of the router
/// it is on, and nothing else of the application, with an address nothing answers answered as not
/// there. Every request is stamped with the moment the clock read as it arrived
/// (requested_at.rs), placed on the website it was sent to (site.rs), spoken to in its language
/// (language.rs), read for its theme (theme.rs) and its reader (reader.rs); every failure is
/// answered as errors.rs says, over all of those, since an error page is drawn with them; and the
/// security headers are laid last over the whole of it (security_headers.rs).
///
/// The test control, where the site has one, is beneath the stamping and over the placing, as the
/// TypeScript site's hook runs after the one that stamps and before the one that places: so that
/// a call to it is stamped as any request is, and what the control sends the application, as it
/// will when it is given tournaments and accounts, is sent with the moment its call arrived, as a
/// page's is. Its failures are answered as any other's.
pub fn router(serving: Serving, routes: Router<Arc<Mediator>>) -> Router {
    // An address asked in a way nothing there answers is not there, as it is to Fastify: a
    // method an address does not take says nothing to a reader that "not found" does not.
    let routes = routes
        .fallback(|| async { not_there() })
        .method_not_allowed_fallback(|| async { not_there() })
        .with_state(serving.mediator);
    let read = read_themes(know_the_reader(routes, serving.reader));
    let placed = place_requests(
        speak_to_requests(read, serving.languages),
        &serving.trusted_proxies,
    );
    let controlled = match &serving.test_control {
        Some(control) => register_test_control(placed, control),
        None => placed,
    };
    let mapped = map_errors(controlled, serving.errors);
    register_security_headers(stamp_requests(mapped, serving.clock))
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
