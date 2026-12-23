//! The accounts' part of the composition root: what registering, signing in by password and by
//! Google, a password and an email address changed, and the API keys page send, and what they are
//! kept and signed with.

use std::sync::Arc;

use async_trait::async_trait;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfileHandler;
use croquetscores_application::operations::accounts::api_keys::api_keys_of_account::ApiKeysOfAccountHandler;
use croquetscores_application::operations::accounts::email_address::ask_to_change_email_address::{
    AskToChangeEmailAddressHandler, AskToChangeEmailAddressValidator, AskingToMoveWith,
};
use croquetscores_application::operations::accounts::forgetting::ask_to_forget_account::AskToForgetAccountHandler;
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
use croquetscores_application::operations::accounts::api_keys::create_api_key::{
    CreateApiKeyHandler, CreateApiKeyValidator,
};
use croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccountHandler;
use croquetscores_application::operations::accounts::registering::register_account::{
    RegisterAccountHandler, RegisterAccountValidator, RegisteringWith,
};
use croquetscores_application::operations::accounts::registering::report_unreachable_service::ReportUnreachableServiceHandler;
use croquetscores_application::operations::accounts::passwords::reset_password::{
    ResetPasswordHandler, ResetPasswordValidator, ResettingWith,
};
use croquetscores_application::operations::accounts::api_keys::revoke_api_key::{
    RevokeApiKeyHandler, RevokeApiKeyValidator,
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
use croquetscores_application::operations::accounts::signing_in::signed_in_account::SignedInAccountHandler;
use croquetscores_application::operations::accounts::registering::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorthHandler;
use croquetscores_application::operations::accounts::forgetting::what_a_forgetting_link_is_worth::WhatAForgettingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::email_address::what_a_moving_link_is_worth::WhatAMovingLinkIsWorthHandler;
use croquetscores_application::operations::accounts::passwords::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorthHandler;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYearsHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYearHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentsNamedHandler;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::config::Config;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::keys::signed_links::SignedLinks;
use croquetscores_infrastructure::outside::google_open_id_connect::{
    Asking as GoogleAsking, GoogleOpenIdConnect, Returned as GoogleReturned,
};
use croquetscores_infrastructure::passwords::imported_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres::failed_sign_ins::PostgresFailedSignIns;
use croquetscores_infrastructure::postgres::handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::postgres::password_reset_askings::PostgresPasswordResetAskings;
use croquetscores_infrastructure::postgres::sessions::PostgresSessions;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;

use super::operations::{accounts_of, passwords_of, tournaments_of};
use super::{Application, ApplicationEventStore};
use crate::auth::google::{Asking, GoogleIdentity, GoogleRoutes, GoogleSignIn, Returned};
use crate::public::accounts::sign_in::SigningIn;
use crate::requests::trusted_proxy::Believed;
use crate::test_control::TestControl;

/// The handled requests, on the connection of the request `unit_of_work` is serving. On a site with
/// `control`, a scenario that says time has passed sets the clock requests are stamped by ahead of
/// the database's, and a request stamped by it is not from a clock gone wrong, so the database's
/// now is moved on with it.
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

/// Gives the pages of accounts what they send: signing in, with a password and with Google, and an
/// account's profile and what every page asks of the reader of a session, registering and
/// confirming, asking for a way back in and setting a new password, with their validators, asking
/// for a link to set a password on an account with none, changing one, changing the name, and
/// asking to move to another address, each with its validator, moving there and what a link to move
/// is worth, asking to forget the account, forgetting it and what a link to forget is worth, what a
/// confirmation link and a link to set a new password are worth, sending the link again, and
/// telling the administrator that a service a page needed could not be reached, registered with the
/// application's mediator over its event store, the links signed with the site's token signing key,
/// and the email queue, which seals with the accounts' keys and would write with `writer` and send
/// with `sender`, and with the passwords hashed as the control's are, and whether one has been
/// breached asked of what the application was built with ([`Application::breached_passwords`]). On
/// every site, since the pages are on every site; the test control of a site given a token
/// registers and confirms an account, and asks for a way back in to one, by sending the same
/// commands ([`super::control::give_the_control_accounts`]). The rest of an account's operations
/// come here from the control's as the pages that send them arrive (#1178).
///
/// What a registration queues is sent by the sending of the queue, which whatever serves the site
/// starts on a site given no token ([`super::the_email_queue_to_send`]).
///
/// # Errors
///
/// When any of the fifteen commands or the six queries already has a handler, or any of the seven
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

// An account's profile, what every page needs to know of the one signed in to, and its password and
// name: resetting, setting and changing them.
fn give_the_passwords_their_operations(
    application: &mut Application,
    parts: &AccountParts,
) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(AccountProfileHandler::new(Arc::clone(&parts.accounts)))?;
    application
        .mediator
        .handle_query(SignedInAccountHandler::new(Arc::new(
            ConfirmedAccounts::new(Arc::clone(&application.unit_of_work)),
        )))?;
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

/// Gives the API keys page (`public/accounts/api_keys.rs`) what it sends: a reader's own keys,
/// making one and revoking one, registered with the application's mediator over the accounts' event
/// store, with the validators of the two commands; the years and the tournaments of a year that a
/// key can be limited to one of, over the tournaments of each website; and the names of the
/// tournaments the keys are limited to, read from their own streams. On every site, since the page
/// is on every site.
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

/// The links the site emails, signed and read with the token signing key the settings give: what
/// the pages a link opens read the account it is for out of, and what the operations that send one
/// make it with.
#[must_use]
pub fn signed_links(config: &Config) -> Arc<SignedLinks> {
    Arc::new(SignedLinks::new(&config.token_signing_key))
}
