//! Accounts, as the test control makes and changes them: by the commands the site's own pages send,
//! with the sessions, the emails queued and the forgetting that a scenario asks for.

use axum::response::IntoResponse;
use croquetscores_domain::validation::Code;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::{Failure, as_refusal};
use croquetscores_application::operations::accounts::forgetting::ask_to_forget_account::AskToForgetAccount;
use croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccount;
use croquetscores_application::operations::accounts::passwords::reset_password::ResetPassword;
use croquetscores_application::operations::accounts::registering::confirm_email_address::ConfirmEmailAddress;
use croquetscores_application::operations::accounts::registering::register_account::RegisterAccount;
use croquetscores_application::operations::accounts::signing_in::sign_in_with_google::SignInWithGoogle;
use croquetscores_application::ports::accounts::password_hasher::PasswordCheck;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use jiff::SignedDuration;
use serde_json::Value;

use super::answering::{
    asked_in, body_of, by_the_machine, field_in, not_carried_out, refused, request_id, said_in,
    wrong_request,
};
use super::limits::{address_asked, not_an_address};
use super::routes::hand_on;
use crate::requests::requested_at::Clock;
use crate::serving::errors::Failed;

/// What the test control finds of accounts and their readers, which the composition root answers
/// from what the site keeps (server.rs), so that nothing here names where that is. The server's log
/// is among it.
#[async_trait]
pub trait AccountsToControl: Send + Sync + 'static {
    /// The account `address` belongs to, where it has one.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts.
    async fn account_at(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure>;

    /// The link in the newest email waiting to be sent to `address`, of the kind `kind` where one
    /// is named, where one carries a link and has not been given up.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the emails.
    async fn newest_link_to(
        &self,
        address: &EmailAddress,
        kind: Option<&str>,
    ) -> Result<Option<String>, Failure>;

    /// A new session for the account `address` belongs to, started at `at`, answered with the id
    /// its browser is to hold as its cookie, or nothing where the address has no account.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts or the sessions.
    async fn start_session(
        &self,
        address: &EmailAddress,
        at: ReadOnlyDate,
    ) -> Result<Option<String>, Failure>;

    /// The account the session a browser holds as the cookie `cookie` belongs to, where it is one
    /// the site keeps, however long ago it was last used.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn account_of_session(&self, cookie: &str) -> Result<Option<AccountId>, Failure>;

    /// Whether anything the site keeps of its sessions holds `cookie` as a browser holds it.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn sessions_hold(&self, cookie: &str) -> Result<bool, Failure>;

    /// How many sessions the site keeps for `account`, however long ago each was last used.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn sessions_of(&self, account: &AccountId) -> Result<u64, Failure>;

    /// The account `address` belongs to, as the site keeps it, where it has one.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts.
    async fn kept_at(&self, address: &EmailAddress) -> Result<Option<AccountAsKept>, Failure>;

    /// Gives the account `address` belongs to `role`, or takes it away, as `change` says, at `at`.
    ///
    /// # Errors
    ///
    /// A refusal where the address has no account, or the account refuses the change, as one
    /// that is forgotten, or not yet confirmed, refuses a role; and the failure of whatever keeps
    /// the accounts.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn change_role(
        &self,
        address: &EmailAddress,
        role: Role,
        change: RoleChange,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Links the account `address` belongs to to the Google account Google knows as `subject`, at
    /// `at`, as signing in with Google would have left it.
    ///
    /// # Errors
    ///
    /// A refusal where the address has no account, or the account refuses the link, as one that is
    /// forgotten, not yet confirmed, or linked to another Google account already refuses it; a
    /// refusal where the Google account is linked to another account already; and the failure of
    /// whatever keeps the accounts.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn link_google_account(
        &self,
        address: &EmailAddress,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Brings an account over for `address` as the import did, called `name`, with `password` as
    /// the import would have kept it, at `at`.
    ///
    /// # Errors
    ///
    /// A refusal where the site has no salt for the imported passwords, or the name breaks the
    /// rules for one; and the failure of whatever keeps the accounts, or of what hashes the
    /// password.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn bring_over(
        &self,
        address: &EmailAddress,
        name: &str,
        password: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Whether `password` is the one the account `address` belongs to has, and whether its hash was
    /// made some older way, or nothing where the address has no account. An account with no
    /// password matches none.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts, or of what checks the password.
    async fn check_password(
        &self,
        address: &EmailAddress,
        password: &str,
    ) -> Result<Option<PasswordCheck>, Failure>;

    /// Records that `times` emails of `kind` were written to `account` at `at`, as the site records
    /// one it writes, against its limit on how many it writes to an account in an hour.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the record of emails written.
    async fn write_emails(
        &self,
        account: &AccountId,
        kind: &str,
        times: u64,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Every email in the site's queue, oldest first, the ones given up included.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the emails.
    async fn emails_queued(&self) -> Result<Vec<EmailAsQueued>, Failure>;
}

/// What the test control tells of an email the site has queued, as a scenario that follows its
/// link reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAsQueued {
    /// The address it goes to, or nothing where it cannot be opened.
    pub to: Option<String>,
    /// Its kind, such as `Email.ConfirmAddress`.
    pub kind: String,
    /// The link it carries, where it carries one and can be opened.
    pub link: Option<String>,
    /// Whether the site has given up sending it.
    pub given_up: bool,
    /// What fills it, where it can be opened.
    pub fill: Option<BTreeMap<String, String>>,
}

/// Whether a role is given to an account or taken away from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleChange {
    /// The role is given.
    Given,
    /// The role is taken away.
    TakenAway,
}

/// What the test control tells of an account, as its events make it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountAsKept {
    /// The account.
    pub id: AccountId,
    /// What the account is called, or nothing until it is confirmed.
    pub name: Option<String>,
    /// Whether its email address has been shown to be somebody's.
    pub confirmed: bool,
}

// What an account is called, and the password it has, where the scenario has not said, the
// password being one that passes the site's rules for one.
const CALLED: &str = "Sam Someone";
const PASSWORD: &str = "correct horse battery staple";

// The language and the website an account is made from.
const LANGUAGE: &str = "en";
pub(super) const WEBSITE: &str = "croquetscores.com";

// An account, made as the site makes one: registered, and confirmed by the link the registering
// queued for it, with a name and a password, as `{"emailAddress": "…"}` says. It is called what
// `"name"` says, where that is written and not blank, and is left unconfirmed where `"confirmed"`
// is `false`. Sent as the site's own pages send the commands, to its mediator, so that the account
// is one the site could have: its events kept through the store, and what is personal in them
// sealed with the account's own key.
//
// Where `"imported"` is `true` it is brought over by the import instead, with the password
// `"password"` says where that is written and not blank, as the import brings one over, since no
// page of the site's makes such an account. It is confirmed whatever `"confirmed"` says, since
// the imported accounts all were. Where `"noPassword"` is `true` instead, it is made the one way
// the site makes an account with no password, by signing in with Google, with an address Google
// has verified.
//
// What else the body can say of an account (the password of one made the site's way, the roles
// it holds) comes with the rules that say it. An account the site refuses to make is refused
// with the reason, since a scenario that asked for one wrongly is told why. A fault of the
// site's, such as its database out of reach, is answered as one, so that it is not read as the
// scenario's mistake, as the counting of accounts answers a fault.
pub(super) async fn make_an_account(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let address = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .filter(|address| !address.trim().is_empty());
    let Some(address) = address else {
        return wrong_request("An email address is needed.");
    };
    let to_make = AccountToMake {
        address,
        name: said
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(CALLED),
        password: said
            .get("password")
            .and_then(Value::as_str)
            .filter(|password| !password.trim().is_empty())
            .unwrap_or(PASSWORD),
        confirmed: said.get("confirmed").and_then(Value::as_bool) != Some(false),
        imported: said.get("imported").and_then(Value::as_bool) == Some(true),
        no_password: said.get("noPassword").and_then(Value::as_bool) == Some(true),
    };
    match make(&mediator, accounts.as_ref(), &to_make).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What an account a scenario says is there is made as, of what the rules converted so far say.
struct AccountToMake<'a> {
    address: &'a str,
    name: &'a str,
    password: &'a str,
    confirmed: bool,
    imported: bool,
    no_password: bool,
}

async fn make(
    mediator: &Mediator,
    accounts: &dyn AccountsToControl,
    to_make: &AccountToMake<'_>,
) -> Result<(), Failure> {
    let address = to_make.address;
    if to_make.imported {
        // An address that is not one is the scenario's mistake, refused with its code, and not
        // a fault of the site's. Registering has no such need, since the mediator refuses it by
        // the command's own rules before it is handled.
        return accounts
            .bring_over(
                &EmailAddress::new(address).map_err(as_refusal)?,
                to_make.name,
                to_make.password,
                by_the_machine()?,
            )
            .await;
    }
    if to_make.no_password {
        mediator
            .send(SignInWithGoogle::new(
                format!("google-{address}"),
                address,
                true,
                Some(to_make.name),
                by_the_machine()?,
            ))
            .await?;
        return Ok(());
    }
    mediator
        .send(RegisterAccount::new(
            &request_id(),
            address,
            LANGUAGE,
            WEBSITE,
            by_the_machine()?,
        )?)
        .await?;
    if !to_make.confirmed {
        return Ok(());
    }
    let link = accounts
        .newest_link_to(&EmailAddress::new(address)?, None)
        .await?
        .ok_or_else(|| {
            Refused::new(
                "TestControl.NoLinkQueued",
                format!("No email carrying a link is queued for {address}."),
            )
        })?;
    mediator
        .send(ConfirmEmailAddress::new(
            &request_id(),
            &link,
            to_make.name,
            PASSWORD,
            PASSWORD,
            by_the_machine()?,
        )?)
        .await
}

// Whether the site has an account for the address `?emailAddress=…` names, as `{"count": 1}` or
// `{"count": 0}`. An address that breaks the rules for one never had an account, and is counted as
// none. A failure to read the accounts is a failure: a fault answered as nothing being there would
// let a scenario that asks whether an account is gone pass on a site that could not tell.
pub(super) async fn count_accounts(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let found = match EmailAddress::new(&address_asked(&request)) {
        Ok(address) => accounts.account_at(&address).await,
        Err(_) => Ok(None),
    };
    match found {
        Ok(found) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": usize::from(found.is_some()) }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// What the account for the address `?emailAddress=…` names is called, and whether it is confirmed,
// as `{"id": "…", "name": "…", "confirmed": true}`, with a name of `null` for an account not yet
// confirmed. An address that breaks the rules for one is the scenario's mistake, answered as the
// request being wrong, and one with no account is answered as not found, with the reason. A failure
// to read the account is a failure.
pub(super) async fn name_an_account(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let asked = address_asked(&request);
    let address = match EmailAddress::new(&asked) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    match accounts.kept_at(&address).await {
        Ok(Some(account)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({
                "id": account.id.value(),
                "name": account.name,
                "confirmed": account.confirmed,
            })
            .to_string(),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "message": format!("No account for {asked}.") }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// Gives the account for `{"emailAddress": "…"}` the role `"role"` names, as a role is kept, or
// takes it away where `"taken"` is `true`, and answers with nothing once it is done. A name that is
// no role is refused before the address is read, and so is an address that breaks the rules for
// one, one with no account, and an account that refuses the change, each with the reason.
//
// Through the account itself, and not by the command an administrator gives a role with, since
// that command is asked by an administrator and the control has none to ask it: the change is
// recorded as made by an account minted for it, which no account is. At the machine's time, as an
// account is made.
pub(super) async fn change_a_role(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let named = said.get("role").and_then(Value::as_str);
    let Some(role) = named.and_then(|named| named.parse::<Role>().ok()) else {
        return wrong_request(&format!("{} is no role.", named.unwrap_or("Nothing")));
    };
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let change = if said.get("taken").and_then(Value::as_bool) == Some(true) {
        RoleChange::TakenAway
    } else {
        RoleChange::Given
    };
    let changed = match by_the_machine() {
        Ok(at) => accounts.change_role(&address, role, change, at).await,
        Err(failure) => Err(failure),
    };
    match changed {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Links the account for `{"emailAddress": "…"}` to the Google account Google knows as `"subject"`,
// as signing in with Google would have left it, and answers with nothing once it is done. An
// address that breaks the rules for one, one with no account, and an account that refuses the link
// are each refused with the reason, so that a scenario that links a second Google account is told
// the account refused it. A subject that is not written, or is blank, is read as nothing: what the
// control is told to link is the scenario's to say.
//
// Through the account itself, and not by the command signing in with Google sends, since that
// command asks for what Google said of the reader, which the control has none of. At the machine's
// time, as a role is changed.
pub(super) async fn link_a_google_account(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let subject = said
        .get("subject")
        .and_then(Value::as_str)
        .filter(|subject| !subject.trim().is_empty())
        .unwrap_or_default();
    let linked = match by_the_machine() {
        Ok(at) => accounts.link_google_account(&address, subject, at).await,
        Err(failure) => Err(failure),
    };
    match linked {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Asks the account for `{"emailAddress": "…"}` to forget itself, as the page for forgetting an
// account asks it, so that the link to confirm it is emailed, and answers with nothing once it is
// asked. An address that breaks the rules for one, and one with no account, are refused with the
// reason. A refusal of the command's is answered the same way, and a fault of the site's as one,
// as an account is made.
//
// Found by its address first, and then asked by the command the site's own page sends, to the
// mediator, since the command is of the account a reader is signed in to and names it by its
// id. At the machine's time, as an account is made.
pub(super) async fn ask_to_forget(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let id = match accounts.account_at(&address).await {
        Ok(Some(id)) => id,
        Ok(None) => return wrong_request(&format!("No account for {written}.")),
        Err(failure) => return Failed(failure).into_response(),
    };
    let asked = async {
        mediator
            .send(AskToForgetAccount::new(
                id.value(),
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            ))
            .await
    };
    match asked.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Forgets the account for `{"emailAddress": "…"}`, as forgetting one is done: asked for, and
// confirmed with the link the asking emailed, and answers with nothing once it is forgotten. An
// address that breaks the rules for one, one with no account, and a forgetting the account refuses,
// as the site's last administrator refuses it, are refused with the reason; a fault of the site's
// is answered as one, as an account is made.
//
// Found by its address first, and then asked and confirmed by the commands the site's own pages
// send, to the mediator, with the link of the newest email asking to confirm the forgetting,
// and not merely the newest email. At the machine's time, as an account is made, so that the
// link is not stale to a scenario that has set the site's clock into the past.
pub(super) async fn forget_an_account(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let forgotten = async {
        let id = accounts.account_at(&address).await?.ok_or_else(|| {
            Refused::new(
                "TestControl.NoAccount",
                format!("No account for {written}."),
            )
        })?;
        mediator
            .send(AskToForgetAccount::new(
                id.value(),
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            ))
            .await?;
        let link = accounts
            .newest_link_to(&address, Some(CONFIRM_FORGETTING))
            .await?
            .ok_or_else(|| {
                Refused::new(
                    "TestControl.NoLinkQueued",
                    format!("No email carrying a link is queued for {written}."),
                )
            })?;
        mediator
            .send(ForgetAccount::new(&link, id.value(), by_the_machine()?))
            .await
    };
    match forgotten.await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The kind of the email that asks for an account's forgetting to be confirmed.
const CONFIRM_FORGETTING: &str = "Email.ConfirmForgetting";

// A session for the account for `{"emailAddress": "…"}`, which a browser holds as its cookie,
// answered as `{"session": "…"}` once it is started. Started at the site's time, and not the
// machine's: a session is used by the site's clock, and one started by another would be stale, or
// not yet started, to a scenario that has set it.
//
// An address with no account is answered as an address that is not there. The answer is handed on
// to the rest of the site instead, so that it is the site's own page for an address that is not
// there, since the step that says so here holds the answer to the whole of that page
// (test_control.steps.rs), and not to its status alone. An address that breaks the rules for one
// has no account either, and is answered the same way; a fault of the site's is answered as one.
pub(super) async fn start_a_session(
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let started = match EmailAddress::new(written) {
        Ok(address) => match ReadOnlyDate::from_millis(clock().timestamp().as_millisecond()) {
            Ok(at) => accounts.start_session(&address, at).await,
            Err(failure) => Err(failure.into()),
        },
        Err(_) => Ok(None),
    };
    match started {
        Ok(Some(session)) => (
            StatusCode::CREATED,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "session": session }).to_string(),
        )
            .into_response(),
        Ok(None) => hand_on(Request::from_parts(parts, Body::empty())).await,
        Err(failure) => Failed(failure).into_response(),
    }
}

// How many sessions an account has, as `{"count": 0}`, as a scenario about signing out asks. The
// account is named by `?accountId=…` where that field is given, even empty, since a forgotten
// account still has its id when its address no longer finds it; and otherwise by `?emailAddress=…`.
// An address with no account is answered as not found, with `TestControl.NoAccount`, and an id with
// no account has no sessions, and is counted as none. An address or an id that cannot be read as
// one is the scenario's mistake, answered as the request being wrong, with the rule it broke, as
// counting the failures to sign in answers an address. A failure to read the accounts or the
// sessions is a failure.
pub(super) async fn count_sessions(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let account = if let Some(id) = field_in(&request, "accountId") {
        match AccountId::from_str(&id) {
            Ok(account) => account,
            Err(broken) => return not_an_address(broken.code()),
        }
    } else {
        let address = match EmailAddress::new(&address_asked(&request)) {
            Ok(address) => address,
            Err(broken) => return not_an_address(broken.code().as_str()),
        };
        match accounts.account_at(&address).await {
            Ok(Some(account)) => account,
            Ok(None) => return no_account(),
            Err(failure) => return Failed(failure).into_response(),
        }
    };
    match accounts.sessions_of(&account).await {
        Ok(count) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": count }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

pub(super) async fn whether_sessions_hold(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let cookie = asked_in(&request, "cookie");
    match accounts.sessions_hold(&cookie).await {
        Ok(holds) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "holds": holds }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// The account the session the cookie `?cookie=…` names belongs to, as the browser holds it, as
// `{"accountId": "…"}`, or `{"accountId": null}` where it is no session the site keeps. A
// failure to read the sessions is a failure.
pub(super) async fn account_of_a_session(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let cookie = asked_in(&request, "cookie");
    match accounts.account_of_session(&cookie).await {
        Ok(account) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "accountId": account.as_ref().map(AccountId::value) }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// Asks for a way back in to the account for `{"emailAddress": "…"}`, as the page for a forgotten
// password asks for one, so that the link to set a new password is emailed, and answers with
// nothing once it is asked. The address is sent as it was written, as the page sends what was
// typed, so an address that breaks the rules for one is refused by the command, with the reason;
// and one with no account is answered as the page answers it, by an email that says so, which is
// the command's to write. A fault of the site's is answered as one, as an account is made.
//
// At the machine's time, as an account is made, so that the link is not stale to a scenario that
// has set the site's clock into the past.
pub(super) async fn ask_for_a_way_back_in(mediator: Arc<Mediator>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let asked = async {
        mediator
            .send(ResetPassword::new(
                &request_id(),
                written,
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            )?)
            .await
    };
    match asked.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Whether `{"password": "…"}` is the password of the account for `{"emailAddress": "…"}`, and
// whether its hash was made some older way and is to be made again, as `{"matches": true, "remake":
// false}`. An address with no account, or a call that names no password, is answered as not found.
// So is an address that breaks the rules for one, which has no account. A failure to read the
// account, or to check the password, is a failure.
pub(super) async fn check_a_password(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (Ok(address), Some(password)) = (
        EmailAddress::new(written),
        said.get("password").and_then(Value::as_str),
    ) else {
        return no_account();
    };
    match accounts.check_password(&address, password).await {
        Ok(Some(checked)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "matches": checked.matches, "remake": checked.remake }).to_string(),
        )
            .into_response(),
        Ok(None) => no_account(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// A call about an account there is none of, answered with the code alone.
fn no_account() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": "TestControl.NoAccount" }).to_string(),
    )
        .into_response()
}

// Emails said to have been written to the account for `{"emailAddress": "…"}`, which the site
// counts against its limit on how many it writes to an account in an hour: `{"kind": "…", "times":
// 3, "minutesAgo": 5}` records that many of that kind, that many minutes before the time the site
// believes it is, so that a scenario about the limit need not have that many written first. They
// are recorded as the site records an email it writes to the account, by what the site keeps them
// with, so that the limit counts them as it counts those.
//
// An address with no account, and a call that does not say what kind, how many, or how long ago,
// are refused as one nothing can be written of. So is an address that breaks the rules for one,
// with the rule it broke beside. How many and how long ago are whole numbers, and how many is not
// below none, as of the sign ins that failed. A failure to find the account, or to record the
// emails, is a failure.
pub(super) async fn write_emails(
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let (Some(kind), Some(times), Some(minutes_ago)) = (
        said.get("kind").and_then(Value::as_str),
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago
        .checked_mul(-60)
        .and_then(|seconds| {
            clock()
                .timestamp()
                .checked_add(SignedDuration::from_secs(seconds))
                .ok()
        })
        .and_then(|at| ReadOnlyDate::from_millis(at.as_millisecond()).ok())
    else {
        return refused("TestControl.NotWritable");
    };
    let account = match accounts.account_at(&address).await {
        Ok(Some(account)) => account,
        Ok(None) => return refused("TestControl.NotWritable"),
        Err(failure) => return Failed(failure).into_response(),
    };
    match accounts.write_emails(&account, kind, times, at).await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// What the site has queued, oldest first, as `{"emails": [{"to": "…", "kind": "…", "link": "…",
// "givenUp": false, "fill": {…}}]}`, with what an email does not have left out. Only those to the
// address `?to=…` names, written as it was queued, where the call names one, and every one where
// it does not. A failure to read the queue is a failure.
pub(super) async fn emails_queued(
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let to = request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == "to")
            .map(|(_, address)| address.into_owned())
    });
    let queued = match accounts.emails_queued().await {
        Ok(queued) => queued,
        Err(failure) => return Failed(failure).into_response(),
    };
    let emails: Vec<Value> = queued
        .into_iter()
        .filter(|email| to.is_none() || email.to == to)
        .map(|email| {
            let mut told = serde_json::Map::new();
            if let Some(to) = email.to {
                told.insert("to".to_owned(), Value::String(to));
            }
            told.insert("kind".to_owned(), Value::String(email.kind));
            if let Some(link) = email.link {
                told.insert("link".to_owned(), Value::String(link));
            }
            told.insert("givenUp".to_owned(), Value::Bool(email.given_up));
            if let Some(fill) = email.fill {
                let fill = fill
                    .into_iter()
                    .map(|(name, value)| (name, Value::String(value)));
                told.insert("fill".to_owned(), Value::Object(fill.collect()));
            }
            Value::Object(told)
        })
        .collect();
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "emails": emails }).to_string(),
    )
        .into_response()
}
