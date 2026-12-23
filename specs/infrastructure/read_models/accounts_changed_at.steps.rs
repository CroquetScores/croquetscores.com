//! The steps of `accounts_changed_at.feature`, carried out against the accounts' four read models
//! over Postgres. They share the world of what keeps accounts, in
//! `infrastructure/support/postgres/keeping_accounts.rs`, over what keeps them, in
//! `infrastructure/support/postgres/kept_accounts.rs`, and the steps here are what this feature
//! adds: what is done to the account registered at an address, and when a row of each read model
//! says it last changed. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (AI.md section 1).
use crate::keeping_accounts;

use std::str::FromStr;

use croquetscores_domain::accounts::account::ApiKeyId;
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::{World, then, when};
use keeping_accounts::{KeepingAccounts, moment};

/// Links the Google account `subject` to the account last registered at `address`, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, or it cannot be read back, as
/// `KeepingAccounts::the_account_for` says; or where the account will not have the Google account
/// linked. Otherwise never in practice: only where `Account::link_google_account` does, and it says
/// why it does not.
#[when(expr = "the account for {string} has the Google account {string} linked")]
async fn has_the_google_account_linked(
    world: &mut KeepingAccounts,
    address: String,
    subject: String,
) {
    world.the_account_for(&address).await;
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

/// Gives the account last registered at `address` the role `role`, given by itself, and keeps it.
///
/// # Panics
///
/// Where `role` is not a role; where no account was registered at `address`, or it cannot be read
/// back, as `KeepingAccounts::the_account_for` says; or where the account will not take the role.
/// Otherwise never in practice: only where `Account::add_role` does, and it says why it does not.
#[when(expr = "the account for {string} is given the role {string}")]
async fn is_given_the_role(world: &mut KeepingAccounts, address: String, role: String) {
    let role = Role::from_str(&role).unwrap_or_else(|_| panic!("{role} is not a role."));
    world.the_account_for(&address).await;
    world
        .change(|account, at| {
            let by = account.id().clone();
            account.add_role(role, &by, at).expect("given");
        })
        .await;
}

/// Has the account last registered at `address` make an API key, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, or it cannot be read back, as
/// `KeepingAccounts::the_account_for` says; or where the account will not make the key. Otherwise
/// never in practice: only where `Account::create_api_key` does, and it says why it does not.
#[when(expr = "the account for {string} makes an API key")]
async fn makes_an_api_key(world: &mut KeepingAccounts, address: String) {
    let label = ApiKeyLabel::new("A key").expect("a label");
    world.the_account_for(&address).await;
    world
        .change(|account, at| {
            account
                .create_api_key(
                    &ApiKeyId::mint(),
                    "a hash of a key",
                    &label,
                    ApiKeyScope::Read,
                    None,
                    &ApiKeyLimits::usual(),
                    at,
                )
                .expect("made");
        })
        .await;
}

// What an account's read models keep of when a row changed is read straight from their tables,
// since nothing in the application asks it yet. Who is meant is said by the address the account
// was registered with, the last registered there, as the steps that change it mean. A row with no
// moment is not a row changed at the moment named, and fails the step.
/// Checks the row of the read model `which` for the account last registered at `address` says
/// it last changed at `written`.
///
/// # Panics
///
/// Where no account was registered at `address`; where the table cannot be read; where it holds no
/// row, or more than one, for the account; or where the row's moment is missing or is not
/// `written`, or `written` is not a moment.
#[then(
    regex = r#"^the (email address|Google account|role|API key) row of the account for "([^"]*)" was last changed at "([^"]*)"$"#
)]
async fn the_row_was_last_changed_at(
    world: &mut KeepingAccounts,
    which: String,
    address: String,
    written: String,
) {
    let id = world
        .registered_for(&address)
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("No account was registered for {address}."));
    let sql = match which.as_str() {
        "email address" => {
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from accounts_by_email_address where account_id = $1"
        }
        "Google account" => {
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from accounts_by_google_account where account_id = $1"
        }
        "role" => {
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from accounts_by_role where account_id = $1"
        }
        _ => {
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from accounts_by_api_key where account_id = $1"
        }
    };
    let rows: Vec<Option<i64>> = sqlx::query_scalar(sql)
        .bind(id.value())
        .fetch_all(&mut world.database().connect().await)
        .await
        .expect("the rows");
    assert_eq!(
        rows.len(),
        1,
        "The {which} table has {} rows for it.",
        rows.len()
    );
    assert_eq!(rows[0], Some(moment(&written).to_millis()));
}

/// What the runner carries out of these steps: `accounts_changed_at.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/read_models/accounts_changed_at.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = KeepingAccounts::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world
                                .and_then(|world| world.postgres.take().map(|kept| kept.0.database))
                            {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
