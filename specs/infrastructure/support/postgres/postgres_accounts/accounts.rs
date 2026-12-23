//! What stands behind the application's features about accounts and tournaments, in
//! `support/postgres/postgres_accounts.rs`: each part of the application about finding accounts,
//! their API keys, forgetting them and the administrator's own, stood up as the site stands it up.

use super::wrapped::WatchedAddress;
use crate::accounts::Accounts;
use croquetscores_application::operations::accounts::api_keys::api_keys_of_account::ApiKeysOfAccountHandler;
use croquetscores_application::operations::accounts::api_keys::api_keys_of_every_account::ApiKeysOfEveryAccountHandler;
use croquetscores_application::operations::accounts::api_keys::change_api_key_limits::{
    ChangeApiKeyLimitsHandler, ChangeApiKeyLimitsValidator,
};
use croquetscores_application::operations::accounts::api_keys::create_api_key::{
    CreateApiKeyHandler, CreateApiKeyValidator,
};
use croquetscores_application::operations::accounts::api_keys::identify_api_key::IdentifyApiKeyHandler;
use croquetscores_application::operations::accounts::api_keys::revoke_api_key::{
    RevokeApiKeyHandler, RevokeApiKeyValidator,
};
use croquetscores_application::operations::accounts::forgetting::ask_to_forget_account::AskToForgetAccountHandler;
use croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccountHandler;
use croquetscores_application::operations::accounts::forgetting::what_a_forgetting_link_is_worth::WhatAForgettingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfileHandler;
use croquetscores_application::operations::accounts::registering::report_unreachable_service::ReportUnreachableServiceHandler;
use croquetscores_application::operations::accounts::roles::accounts_with_role::AccountsWithRoleHandler;
use croquetscores_application::operations::accounts::roles::add_role::{
    AddRoleHandler, AddRoleValidator,
};
use croquetscores_application::operations::accounts::roles::remove_role::RemoveRoleHandler;
use croquetscores_application::operations::accounts::signing_in::signed_in_account::SignedInAccountHandler;
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccessHandler;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgainHandler;
use croquetscores_application::operations::logs::log_entries::LogEntriesHandler;
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::logs::journal_server_log::JournalServerLog;
use cucumber::given;
use std::sync::Arc;

use super::{PostgresAccounts, a_mediator, mediator, stood_up, the_application_hasher, validation};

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

/// Finding what every page needs to know of the account signed in to, asked in a read-only
/// transaction, as every query is, with the application's password hasher beside it, for the
/// accounts given a password.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; where Argon2 fails
/// while the application's hasher is made ready; or where the mediator already has a handler for
/// what it stands up.
#[given(expr = "the application's finding of signed in accounts")]
async fn the_applications_finding_of_signed_in_accounts(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    the_application_hasher(world).await;
    let handler = SignedInAccountHandler::new(Arc::clone(&postgres.kept.confirmed) as _);
    let mediator = a_mediator(world, &postgres);
    mediator.add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(
        &postgres.kept.unit_of_work,
    )));
    mediator.handle_query(handler).expect("registered");
}

// The table put out of reach rather than a store that refuses, so that the events are refused to
// whatever reads them, by the store or by a statement of its own.
/// Refuses every reading of the events from now on, by taking their table away.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says, or the table is not
/// there to be taken.
#[given(expr = "the events refuse to be read")]
async fn the_events_refuse_to_be_read(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    sqlx::query("alter table events rename to events_out_of_reach")
        .execute(&mut postgres.kept.database.connect().await)
        .await
        .expect("taken away");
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
    // Put in the mediator already there where something has stood one up, as registering is, so
    // that a scenario about another part can give an account a key; the queries' transaction is
    // added only to a mediator this stands up, since one already there has its own or asks none.
    if world.mediator.is_none() {
        a_mediator(world, &postgres).add_query_behaviour(ReadOnlyTransactionBehaviour::new(
            Arc::clone(&postgres.kept.unit_of_work),
        ));
    }
    let mediator = mediator(world, "making a key");
    mediator.handle_command(making).expect("registered");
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

/// Reading the server's log, over the accounts that say who is an administrator and a journal of
/// the scenario's own, asked in a read-only transaction, as every query is. What is in the journal
/// is put there by the scenario's own steps, as the logger would have written it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `stood_up` says; or where the
/// mediator already has a handler for what it stands up.
#[given(expr = "the application's server log")]
async fn the_applications_server_log(world: &mut Accounts) {
    let postgres = stood_up(world).await;
    let accounts = PostgresAccounts::accounts(postgres.projecting());
    let log = Arc::new(JournalServerLog::new(postgres.journal().program()));
    let mediator = a_mediator(world, &postgres);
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
