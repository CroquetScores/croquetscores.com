//! What stands behind the application's features about accounts and tournaments, in
//! `support/postgres/postgres_accounts.rs`: each part of the application about registering, signing
//! in and changing what an account is, stood up as the site stands it up.

use super::wrapped::{Interrupting, Paired, Refusing, WatchedAddress, WatchedGoogle};
use crate::accounts::Accounts;
use croquetscores_application::operations::accounts::email_address::ask_to_change_email_address::{
    AskToChangeEmailAddressHandler, AskToChangeEmailAddressValidator, AskingToMoveWith,
};
use croquetscores_application::operations::accounts::passwords::ask_to_set_password::{
    AskToSetPasswordHandler, AskingToSetPasswordWith,
};
use croquetscores_application::operations::accounts::email_address::change_email_address::{
    ChangeEmailAddressHandler, MovingWith,
};
use croquetscores_application::operations::accounts::profile::change_name::{
    ChangeNameHandler, ChangeNameValidator,
};
use croquetscores_application::operations::accounts::passwords::change_password::{
    ChangePasswordHandler, ChangePasswordValidator, ChangingWith,
};
use croquetscores_application::operations::accounts::registering::confirm_email_address::{
    ConfirmEmailAddressHandler, ConfirmEmailAddressValidator, ConfirmingWith,
};
use croquetscores_application::operations::accounts::registering::register_account::{
    RegisterAccountHandler, RegisterAccountValidator, RegisteringWith,
};
use croquetscores_application::operations::accounts::passwords::reset_password::{
    ResetPasswordHandler, ResetPasswordValidator, ResettingWith,
};
use croquetscores_application::operations::accounts::registering::send_confirmation_link_again::{
    SendConfirmationLinkAgainHandler, SendingAgainWith,
};
use croquetscores_application::operations::accounts::passwords::set_new_password::{
    SetNewPasswordHandler, SetNewPasswordValidator, SettingWith,
};
use croquetscores_application::operations::accounts::signing_in::sign_in::SignInHandler;
use croquetscores_application::operations::accounts::signing_in::sign_in_with_google::{
    SignInWithGoogleHandler, SigningInWithGoogleWith,
};
use croquetscores_application::operations::accounts::registering::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorthHandler;
use croquetscores_application::operations::accounts::email_address::what_a_moving_link_is_worth::WhatAMovingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::passwords::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorthHandler;
use croquetscores_application::ports::accounts::password_hasher::PasswordHasher;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::passwords::argon2_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::passwords::argon2id::Argon2id;
use cucumber::given;
use std::sync::Arc;

use super::{PostgresAccounts, a_mediator, mediator, stood_up, the_application_hasher, validation};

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
