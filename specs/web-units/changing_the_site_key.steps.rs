//! The steps of `changing_the_site_key.feature`, carried out against the composition root
//! (`rust/crates/web/src/server.rs`), which changes the key with the account keys of the
//! infrastructure (`account_keys.rs`) in one transaction, built with the site's own events over
//! Postgres. Not a harness of cargo's: cucumber reads the feature and calls these, and there are
//! no tests besides (`AI.md` section 1).
//!
//! No step opens a page, so no browser is started and nothing is served: the site is built as the
//! composition root builds it, and asked by what the maintenance script would ask of it. The keys
//! a scenario changes from and to are its own, never a real site's, and are changed only in the
//! scenario's own database.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Included under names the steps beneath never use themselves, as server.steps.rs does, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's, wherever its file is.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;

use std::collections::HashMap;
use std::sync::Arc;

use application::Built;
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::failure::Failure;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::account_keys::AccountKeys;
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_web::server::ApplicationEventStore;
use cucumber::{World, given, then, when};

/// The key a change is to, which is not the one the site has. Written out rather than made at
/// random, so that a scenario that fails can be run again, as the TypeScript steps write theirs.
const A_NEW_KEY: &str = "a-new-site-key-for-the-scenarios";

type Accounts = AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>;

/// The site the scenario built, the accounts it gave, and what came of changing the site's key.
#[derive(World, Default)]
struct Changing {
    built: Option<Built<SiteEvents>>,
    /// Each account the scenario gave, by its email address.
    accounts: HashMap<String, AccountId>,
    // What the scenario changed the key to, and the code it was refused with, if it was.
    new_key: Option<String>,
    refused_with: Option<Result<String, String>>,
}

impl std::fmt::Debug for Changing {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Changing")
            .field("new_key", &self.new_key)
            .field("refused_with", &self.refused_with)
            .finish_non_exhaustive()
    }
}

/// The code of a refusal, or what the failure said where it was not one, so that a failure of
/// another kind fails the scenario saying what it was rather than passing for a refusal.
fn code_of(failure: &Failure) -> Result<String, String> {
    failure
        .downcast_ref::<Refused>()
        .map(|refused| refused.code().to_owned())
        .ok_or_else(|| failure.to_string())
}

impl Changing {
    /// The site the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn built(&self) -> &Built<SiteEvents> {
        self.built
            .as_ref()
            .expect("This scenario has not built the application.")
    }

    /// The moment the application's clock reads, which an account is registered and confirmed at.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the moment its clock reads cannot be
    /// kept as a moment.
    fn now(&self) -> ReadOnlyDate {
        let reading = (self.built().application().clock)();
        ReadOnlyDate::from_millis(reading.timestamp().as_millisecond()).expect("a moment")
    }

    /// The accounts the application keeps, read back from its events.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn accounts(&self) -> Accounts {
        AggregateRepository::new(
            Arc::clone(&self.built().application().event_store),
            |id: AccountId, events: &[Event]| {
                Account::from_stream(id, events).map_err(|failure| failure.code().into())
            },
        )
    }

    /// Has the application change the site's key to `new_key`, and keeps the key and the code the
    /// change was refused with, if it was.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    async fn change_to(&mut self, new_key: &str) {
        let changed = self.built().application().change_site_key(new_key).await;
        self.new_key = Some(new_key.to_owned());
        self.refused_with = changed.err().map(|failure| code_of(&failure));
    }

    /// The key the scenario changed the site's to.
    ///
    /// # Panics
    ///
    /// Where the site's key was not changed.
    fn new_key(&self) -> &str {
        self.new_key
            .as_deref()
            .expect("The site's key was not changed.")
    }

    /// The key the site was started with.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn old_key(&self) -> String {
        self.built()
            .application()
            .config
            .account_encryption_key
            .clone()
    }

    /// Whether `site_key` reads the key of the account for `address`, asked of a store of account
    /// keys made with it, as the site started with that key would ask.
    ///
    /// # Panics
    ///
    /// Where no account was given for `address`, or the scenario has not built the application.
    async fn asks_with(&self, address: &str, site_key: &str) -> Result<bool, Failure> {
        let id = self
            .accounts
            .get(address)
            .unwrap_or_else(|| panic!("No account is found for {address}."));
        let unit_of_work = Arc::clone(&self.built().application().unit_of_work);
        let keys = AccountKeys::new(Arc::clone(&unit_of_work), Some(site_key))?;
        unit_of_work
            .in_read_only_transaction(|| keys.is_in_use(id.value()))
            .await
    }

    /// Checks `site_key` is refused with `code` where it reads the key of the account for
    /// `address`.
    ///
    /// # Panics
    ///
    /// As `asks_with` does: where no account was given for `address` or the scenario has not built
    /// the application; or where the key is read, or is refused with another code, or fails some
    /// other way.
    async fn refused_with(&self, address: &str, site_key: &str, code: &str) {
        match self.asks_with(address, site_key).await {
            Ok(_) => panic!("The key was not refused."),
            Err(failure) => assert_eq!(code_of(&failure), Ok(code.to_owned())),
        }
    }
}

// The site and its accounts ------------------------------------------------------------------

/// Built as the site is, with its own events and read models, over a database of the scenario's
/// own. The website it is served as is nothing a key change asks of it, since no step asks the
/// site anything as a reader would.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the scenario's settings are refused, or the
/// site cannot be built from them.
// The host is matched and not captured, since nothing here asks it.
#[given(regex = r#"^a site served as (?:"[^"]*"|'[^']*')$"#)]
async fn a_site_served_as(world: &mut Changing) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

/// Registered and confirmed as the site keeps an account, so that it is given its key as the site
/// gives one, sealed with the key the site is using.
///
/// # Panics
///
/// Where the scenario has not built the application, where `address` is not an email address or
/// `name` is not a name, or where the account cannot be confirmed or kept. Otherwise never in
/// practice: only where `Account::confirm` or `Account::register` does, and each says why it does
/// not.
#[given(expr = "{string} has an account, confirmed, called {string}")]
async fn has_an_account_confirmed_called(world: &mut Changing, address: String, name: String) {
    let at = world.now();
    let id = AccountId::mint();
    let mut account = Account::register(
        id.clone(),
        &EmailAddress::new(&address).expect("an email address"),
        &format!("a hash of {address}"),
        at,
    );
    account
        .confirm(
            &PersonName::new(&name).expect("a name"),
            Some("a password hash"),
            at,
        )
        .expect("confirmed");
    let unit_of_work = Arc::clone(&world.built().application().unit_of_work);
    let accounts = world.accounts();
    unit_of_work
        .in_transaction(|| accounts.save(&mut account))
        .await
        .expect("the account kept");
    world.accounts.insert(address, id);
}

/// Not an encryption anything made, so reading it with the site's key is refused as having been
/// changed. Put straight into the scenario's own database, as the TypeScript steps put it.
///
/// # Panics
///
/// Where the scenario has not built the application, or its database cannot be reached or will not
/// keep the email.
#[given(expr = "an email waiting with no account is altered where it is kept")]
async fn an_email_is_altered(world: &mut Changing) {
    let mut connection = world.built().database().connect().await;
    sqlx::query(
        "insert into email_queue (id, account_id, kind, language, sealed, due_at)
         values ('queued-by-the-scenario', null, 'Email.RegisterInstead', 'en',
                 'v1.bm90IGVuY3J5cHRlZA==', now())",
    )
    .execute(&mut connection)
    .await
    .expect("the email kept");
}

// Changing the key ---------------------------------------------------------------------------

/// Has the application change the site's key to the scenarios' new one.
///
/// # Panics
///
/// As `change_to` does: where the scenario has not built the application.
#[when(expr = "the application changes the site's key to a new one")]
async fn changes_to_a_new_one(world: &mut Changing) {
    world.change_to(A_NEW_KEY).await;
}

/// Has the application change the site's key to nothing.
///
/// # Panics
///
/// As `change_to` does: where the scenario has not built the application.
#[when(expr = "the application changes the site's key to nothing")]
async fn changes_to_nothing(world: &mut Changing) {
    world.change_to("").await;
}

/// Checks the change of the site's key was refused with `code`.
///
/// # Panics
///
/// Where the change was not refused, or was refused with another code, or failed some other way.
#[then(expr = "the change is refused with {string}")]
fn the_change_is_refused_with(world: &mut Changing, code: String) {
    let refused = world
        .refused_with
        .clone()
        .expect("Expected a refusal, and got none.");
    assert_eq!(refused, Ok(code));
}

// What each key reads ------------------------------------------------------------------------

/// Checks the key the site was changed to reads the key of the account for `address`.
///
/// # Panics
///
/// Where the site's key was not changed or no account was given for `address`, or where asking with
/// the new key fails or answers that it does not read the account's key.
#[then(expr = "the account for {string} has a key that the new site's key reads")]
async fn the_new_key_reads(world: &mut Changing, address: String) {
    let new_key = world.new_key().to_owned();
    assert!(
        world
            .asks_with(&address, &new_key)
            .await
            .expect("the account's key read")
    );
}

/// Checks the key the site was started with reads the key of the account for `address`.
///
/// # Panics
///
/// Where the scenario has not built the application or no account was given for `address`, or where
/// asking with the old key fails or answers that it does not read the account's key.
#[then(expr = "the account for {string} has a key that the old site's key reads")]
async fn the_old_key_reads(world: &mut Changing, address: String) {
    let old_key = world.old_key();
    assert!(
        world
            .asks_with(&address, &old_key)
            .await
            .expect("the account's key read")
    );
}

/// Checks the key the site was started with is refused with `code` where it reads the key of the
/// account for `address`.
///
/// # Panics
///
/// As `refused_with` does: where the scenario has not built the application or no account was given
/// for `address`; or where the old key reads the account's key, or is refused with another code, or
/// fails some other way.
#[then(expr = "the account for {string} has a key that the old site's key refuses with {string}")]
async fn the_old_key_refuses(world: &mut Changing, address: String, code: String) {
    let old_key = world.old_key();
    world.refused_with(&address, &old_key, &code).await;
}

/// Checks the key the site was changed to is refused with `code` where it reads the key of the
/// account for `address`.
///
/// # Panics
///
/// Where the site's key was not changed; or, as `refused_with` does, where no account was given for
/// `address`, or where the new key reads the account's key, or is refused with another code, or
/// fails some other way.
#[then(expr = "the account for {string} has a key that the new site's key refuses with {string}")]
async fn the_new_key_refuses(world: &mut Changing, address: String, code: String) {
    let new_key = world.new_key().to_owned();
    world.refused_with(&address, &new_key, &code).await;
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Changing::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(built) = world.and_then(|world| world.built.take()) {
                    built.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/changing_the_site_key.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
