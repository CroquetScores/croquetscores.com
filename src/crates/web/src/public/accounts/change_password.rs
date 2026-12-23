//! Where a reader signed in changes their password, by giving the one they have now and a new one
//! twice. A reader who does not know the one they have now is pointed to the forgot password page,
//! which sets one by a link instead. A reader whose account has none, having only ever signed in
//! with Google, finds no page here at all, opened or posted to: there is nothing to change, and
//! nothing they could give.
//!
//! Asking for the password makes this page a way to guess it, one guess to a submission, for
//! whoever holds a browser left signed in; and a password guessed here is one that moves the
//! account to another address. So each submission is counted toward the limits signing in is held
//! to, against the account's address and the IP address it came from, before the password is
//! checked, and counts for nothing once the password has matched. An address or IP address held by
//! either limit is told to try again later, with nothing checked and nothing changed.
//!
//! Once changed, every session the account has is ended, on every browser, and this browser is
//! given a new one: whoever else knew the password should not stay in on the strength of it, and
//! the reader who changed it should not be signed out for doing so. The reader is taken to their
//! profile.
//!
//! It needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, SET_COOKIE, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::accounts::passwords::change_password::ChangePassword;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfile;
use croquetscores_application::ports::accounts::failed_sign_ins::SignInAttempt;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Elsewhere, Field, Kind, Problems, render_dialog};
use crate::page::form::{refused_form, typed_in};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::accounts::forgot_password::FORGOT_PASSWORD_PATH;
use crate::public::accounts::profile::{PROFILE_PATH, to_sign_in};
use crate::public::accounts::sign_in::{MOST_AN_HOUR, SigningIn, counted_as};
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::readers::session::start_session;
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::requests::trusted_proxy::address_of;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::{served_as_of, site_name_of, website_of};

/// Where the page is.
pub const CHANGE_PASSWORD_PATH: &str = "/account/change-password";

/// What changing is refused with when the password given is not the account's.
const WRONG_PASSWORD: &str = "ChangePassword.WrongPassword";

// Every field is a password, and a password is never handed back to the form: a field of that kind
// has nowhere to hold one.
fn form_for(speaking: &Speaking<'_>) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let field = |name: &str, label: &str, autocomplete: &str| Field {
        name: name.to_owned(),
        label: say(label),
        kind: Kind::Password,
        autocomplete: autocomplete.to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    Dialog {
        title: say("changePassword.title"),
        action: CHANGE_PASSWORD_PATH.to_owned(),
        fields: vec![
            field(
                "currentPassword",
                "changePassword.currentPassword",
                "current-password",
            ),
            field("password", "changePassword.password", "new-password"),
            field(
                "passwordConfirmation",
                "changePassword.passwordConfirmation",
                "new-password",
            ),
        ],
        submit: say("changePassword.submit"),
        elsewhere: vec![Elsewhere {
            label: say("changePassword.forgotPassword"),
            href: FORGOT_PASSWORD_PATH.to_owned(),
        }],
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// `dialog` answered with `status`, for a reader signed in to an account with a password, which is
// the only reader it is drawn for. Somebody's own, so kept for nobody else.
fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    let body = render_dialog(dialog);
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &dialog.title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(CHANGE_PASSWORD_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: true,
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: CHANGE_PASSWORD_PATH,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    let kept = if status == StatusCode::OK {
        "private, no-cache"
    } else {
        "no-store"
    };
    (
        status,
        [
            (CACHE_CONTROL, kept),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

/// The router given, with the page on it: shown, and sent.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_change_password_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        CHANGE_PASSWORD_PATH,
        get(move |request: Request| async move {
            let (asked, _) = request.into_parts();
            let extensions = &asked.extensions;
            if reader_of(extensions).is_none() {
                return to_sign_in(&asked);
            }
            if !has_password(extensions) {
                return not_there();
            }
            show(
                &shown,
                extensions,
                &form_for(&speaking_of(extensions)),
                StatusCode::OK,
            )
        })
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                change(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn change(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    if !has_password(extensions) {
        return Ok(not_there());
    }
    // Counted by the account's address, which is what signing in counts by, so that guesses here
    // and at the sign in page share one limit.
    let Some(profile) = mediator
        .query(AccountProfile {
            account: account.value().to_owned(),
        })
        .await
        .map_err(Failed)?
    else {
        return Ok(to_sign_in(&asked));
    };

    let speaking = speaking_of(extensions);
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let dialog = form_for(&speaking);
    let signing_in = &pages.signing_in;
    let from = address_of(&asked, signing_in.believed.as_ref()).map_err(Failed)?;
    let at = requested_at.moment();

    let failed_sign_ins = &signing_in.failed_sign_ins;
    let attempt = attempt_counted(signing_in, &profile.email_address, &from, at).await?;
    let Some(SignInAttempt::Written(written)) = attempt else {
        let held = Dialog {
            problems: Some(Problems {
                messages: vec![speaking.say("signIn.tryAgainLater", &HashMap::new())],
                autofocus: false,
            }),
            ..dialog
        };
        return Ok(show(
            pages,
            extensions,
            &held,
            StatusCode::TOO_MANY_REQUESTS,
        ));
    };
    // A submission that never got as far as the password it gave, or whose password matched,
    // guessed at nothing, and counts for nothing.
    let forgiven = || async {
        signing_in
            .transactions
            .in_transaction(Box::pin(failed_sign_ins.it_worked(&written)))
            .await
    };

    let text = |name: &str| typed.get(name).cloned().unwrap_or_default();
    let changed = mediator
        .send(ChangePassword::new(
            account.value(),
            text("currentPassword"),
            text("password"),
            text("passwordConfirmation"),
            speaking.language.tag,
            served_as_of(extensions).host(),
            at,
        ))
        .await;
    let account = match changed {
        Ok(account) => account,
        Err(failure) => {
            // Failing is what leaves the attempt standing.
            if failure.downcast_ref::<Refused>().map(Refused::code) == Some(WRONG_PASSWORD) {
                let broken = [BrokenRule {
                    code: WRONG_PASSWORD,
                    fields: vec!["currentPassword".into()],
                }];
                let refused = refused_form(&dialog, &typed, &broken, &speaking);
                return Ok(show(
                    pages,
                    extensions,
                    &refused,
                    StatusCode::UNPROCESSABLE_ENTITY,
                ));
            }
            let Some(broken) = broken_by(&failure) else {
                return Err(Failed(failure));
            };
            let refused = refused_form(&dialog, &typed, broken, &speaking);
            forgiven().await?;
            return Ok(show(
                pages,
                extensions,
                &refused,
                StatusCode::UNPROCESSABLE_ENTITY,
            ));
        }
    };

    forgiven().await?;
    signed_in_again(signing_in, &asked, &account, at).await
}

// The attempt, counted against the account's address in a transaction of its own, so that a
// guess is counted whatever happens to the change after it; nothing where it was never made.
async fn attempt_counted(
    signing_in: &SigningIn,
    email_address: &str,
    from: &str,
    at: ReadOnlyDate,
) -> Result<Option<SignInAttempt>, Failed> {
    let address = counted_as(email_address);
    let mut attempt = None;
    signing_in
        .transactions
        .in_transaction(Box::pin(async {
            attempt = Some(
                signing_in
                    .failed_sign_ins
                    .attempt(&address, from, at, MOST_AN_HOUR)
                    .await?,
            );
            Ok(())
        }))
        .await?;
    Ok(attempt)
}

// Every session the account has, on every device, ended, and a new one started for this reader,
// in the one transaction, so that the password just chosen is the only way back in. The reader is
// sent to their profile.
async fn signed_in_again(
    signing_in: &SigningIn,
    asked: &Parts,
    account: &AccountId,
    at: ReadOnlyDate,
) -> Result<Response, Failed> {
    let sessions = signing_in.sessions.as_ref();
    let mut cookie = None;
    signing_in
        .transactions
        .in_transaction(Box::pin(async {
            sessions.end_every_one_for(account).await?;
            cookie = Some(start_session(sessions, &asked.headers, account, at).await?);
            Ok(())
        }))
        .await?;
    let cookie = HeaderValue::from_str(&cookie.unwrap_or_default())
        .map_err(|failure| Failed(Box::new(failure)))?;
    Ok((
        StatusCode::SEE_OTHER,
        [
            (LOCATION, HeaderValue::from_static(PROFILE_PATH)),
            (SET_COOKIE, cookie),
        ],
    )
        .into_response())
}
