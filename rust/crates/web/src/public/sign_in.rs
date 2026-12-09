//! Where a reader signs in with their email address and their password, as `signIn.ts` is for the
//! TypeScript site.
//!
//! A wrong password and an address nobody registered are refused alike, with one message above the
//! fields that does not say which it was: which addresses have accounts must not be found out from
//! this page. What was typed of the address is put back, and the password never is.
//!
//! Signing in is limited, so that the page cannot be used to guess passwords. An email address
//! that has failed often enough is held for the rest of the hour, and so is an IP address,
//! whichever address it gives. Both are held even against the right password, since a limit that
//! let the right password through would stop nobody guessing, and both are counted whether or not
//! the address has an account, so that being held says nothing either.
//!
//! Once signed in, the reader goes back to the page that sent them here, and only if that is a
//! path on this site: an address naming another site would let a link to this page send a reader
//! anywhere, looking as though this site had sent them.
//!
//! The offer to sign in with Google, and what the page says when Google sent the reader back
//! refused, come with the way in by Google (signingInWithGoogle.feature); the TypeScript site makes
//! the offer only where it is given Google's credentials, which the Rust site does not read yet,
//! and the specs give it none.
//!
//! It needs no scripting and nobody signed in.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, SET_COOKIE, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::broken_rule::BrokenRule;
use croquetscores_application::failed_sign_ins::{FailedSignIns, MostAnHour, SignInAttempt};
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::sign_in::SignIn;
use croquetscores_application::sessions::Sessions;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::refused::Refused;

use crate::dialog::{Dialog, Elsewhere, Field, Kind, Problems, render_dialog};
use crate::errors::Failed;
use crate::form::{Typed, refused_form, typed_in};
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::register::REGISTER_PATH;
use crate::public::{PublicPages, given_once};
use crate::reader::{has_password, reader_known, signed_in};
use crate::request_body::said_in;
use crate::requested_at::RequestedAt;
use crate::session::start_session;
use crate::site::{site_name_of, website_of};
use crate::theme::{safe_return_path, theme_of};
use crate::trusted_proxy::{Believed, counted_from};

/// Where the page is.
pub const SIGN_IN_PATH: &str = "/account/sign-in";

const FORGOT_PASSWORD_PATH: &str = "/account/forgot-password";

const HOME: &str = "/";
const ADMIN: &str = "/admin/";

/// How many times an email address, and one IP address, may fail in an hour.
pub const MOST_AN_HOUR: MostAnHour = MostAnHour {
    by_email_address: 10,
    by_ip_address: 30,
};

/// What signing in is refused with, whichever of its reasons it was.
const SIGN_IN_FAILED: &str = "SignIn.Failed";

/// What signing in keeps besides the account: the sessions it starts, the attempts it counts, where
/// both are written, and whose word is taken for where an attempt came from.
pub struct SigningIn {
    /// Where a session is started once the password is right.
    pub sessions: Arc<dyn Sessions>,
    /// Where each attempt is counted before the password is checked.
    pub failed_sign_ins: Arc<dyn FailedSignIns>,
    /// Where the counting and the starting are each done in a transaction of their own.
    pub transactions: Arc<dyn Transactions>,
    /// The proxies whose word is taken for the address an attempt came from (trusted_proxy.rs).
    pub believed: Option<Believed>,
}

/// The email address as it is counted: trimmed, and in lower case.
#[must_use]
pub fn counted_as(typed: &str) -> String {
    EmailAddress::from(typed).map_or_else(
        // Not an address at all. Counted as what was typed, trimmed and lowered, so that the same
        // nonsense typed again counts with it.
        |_| typed.trim().to_lowercase(),
        |address| address.comparable(),
    )
}

/// Where to go once signed in: the path that sent the reader here, when it is one of ours, and
/// the admin otherwise. A reader who came to sign in of their own accord came to use the site,
/// and the admin is where that is done.
///
/// Judged by the one guard the site has for this ([`safe_return_path`]), which answers a refusal
/// with the home page. That is right for the pages that share it and wrong here, so an answer of
/// the home page for anything but the home page itself is taken as the refusal it is, and goes to
/// the admin with every other value that names no page.
///
/// Two things are asked of a value before it is handed over, and a reader is sent to the admin
/// rather than either being tidied up. It must begin with a slash, because every page of ours that
/// sends somebody here sends a path, and one that did not was written by somebody else. And it
/// must hold no control character: a browser strips those before reading an address, so a slash,
/// a tab and a slash reach it as two slashes, and what the guard would resolve is not what the
/// browser would follow.
#[must_use]
pub fn go_back_to(given: Option<&str>) -> String {
    let Some(given) = given else {
        return ADMIN.to_owned();
    };
    if !given.starts_with('/') || given.chars().any(|character| character.is_ascii_control()) {
        return ADMIN.to_owned();
    }
    let resolved = safe_return_path(Some(given));
    if resolved == HOME && given != HOME {
        ADMIN.to_owned()
    } else {
        resolved
    }
}

/// The router given, with the page on it: shown, and signed in with.
pub fn register_sign_in_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        SIGN_IN_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let dialog = form_for(
                &speaking,
                &go_back_to(given_once(request.uri(), "return").as_deref()),
                &Typed::new(),
            );
            show(&shown, extensions, &dialog, StatusCode::OK)
        })
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                sign_in(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

fn said(speaking: &Speaking<'_>, key: &str) -> String {
    speaking.say(key, &HashMap::new())
}

fn form_for(speaking: &Speaking<'_>, go_back: &str, typed: &Typed) -> Dialog {
    let field = |name: &str, label: &str, kind: Kind, autocomplete: &str| Field {
        name: name.to_owned(),
        label: said(speaking, label),
        kind,
        autocomplete: autocomplete.to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    Dialog {
        title: said(speaking, "signIn.title"),
        action: format!("{SIGN_IN_PATH}?return={}", encoded_component(go_back)),
        fields: vec![
            field(
                "emailAddress",
                "signIn.emailAddress",
                Kind::EmailAddress {
                    value: typed.get("emailAddress").cloned(),
                    suggestions: None,
                },
                "email",
            ),
            field(
                "password",
                "signIn.password",
                Kind::Password,
                "current-password",
            ),
        ],
        submit: said(speaking, "signIn.submit"),
        // Beneath signing in, the way back in first, for a reader whose password does not come,
        // and then the way to make an account, for a reader who has none.
        elsewhere: vec![
            Elsewhere {
                label: said(speaking, "signIn.forgotPassword"),
                href: FORGOT_PASSWORD_PATH.to_owned(),
            },
            Elsewhere {
                label: said(speaking, "signIn.register"),
                href: REGISTER_PATH.to_owned(),
            },
        ],
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// The page with `dialog` on it, answered with `status`. A page holding what a reader typed is kept
// by nothing in between; one holding nothing of theirs is theirs alone all the same.
fn show(
    page: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    let speaking = speaking_of(extensions);
    let title = said(&speaking, "signIn.title");
    let body = render_dialog(dialog);
    let drawn = render(
        &page.assets,
        &Shell {
            title: &title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: Some(SIGN_IN_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: SIGN_IN_PATH,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: &page.administrator_email_address,
            version: page.version,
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

// The address the attempt is counted as coming from: the connection's, or, behind a proxy the site
// believes, the one it says it forwarded for (trusted_proxy.rs).
fn ip_address_of(asked: &Parts, believed: Option<&Believed>) -> Result<String, Failed> {
    // A request without the address of its connection is a server put together wrongly, and is
    // refused, so that it is noticed: counted as though from one address, every reader would
    // share one reader's allowance.
    let Some(ConnectInfo(connection)) = asked.extensions.get::<ConnectInfo<SocketAddr>>() else {
        return Err(Failed(Failure::from(
            "Signing in was asked for over a connection with no address.",
        )));
    };
    let forwarded: Vec<&str> = asked
        .headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|written| written.to_str().ok())
        .collect();
    Ok(counted_from(connection.ip(), &forwarded, believed))
}

async fn sign_in(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    let go_back = go_back_to(given_once(&asked.uri, "return").as_deref());
    let dialog = form_for(&speaking, &go_back, &typed);
    let signing_in = &pages.signing_in;
    let typed_address = typed.get("emailAddress").map_or("", String::as_str);
    let address = counted_as(typed_address);
    let from = ip_address_of(&asked, signing_in.believed.as_ref())?;
    let at = requested_at.moment();

    // Counted and written down before the password is checked: being held then costs no hash, the
    // answer comes back in the same time whoever is held, and attempts sent all at once are counted
    // one after another rather than every one of them finding room.
    let failed_sign_ins = &signing_in.failed_sign_ins;
    let mut attempt = None;
    signing_in
        .transactions
        .in_transaction(Box::pin(async {
            attempt = Some(
                failed_sign_ins
                    .attempt(&address, &from, at, MOST_AN_HOUR)
                    .await?,
            );
            Ok(())
        }))
        .await?;
    let Some(SignInAttempt::Written(written)) = attempt else {
        let mut held = dialog;
        held.problems = Some(Problems {
            messages: vec![said(&speaking, "signIn.tryAgainLater")],
            autofocus: false,
        });
        return Ok(show(
            pages,
            extensions,
            &held,
            StatusCode::TOO_MANY_REQUESTS,
        ));
    };

    let password = typed.get("password").map_or("", String::as_str);
    let account = match mediator
        .send(SignIn::new(typed_address, password, at))
        .await
    {
        Ok(account) => account,
        Err(failure) => {
            if failure.downcast_ref::<Refused>().map(Refused::code) != Some(SIGN_IN_FAILED) {
                return Err(Failed(failure));
            }
            // Nothing to write: the attempt was written down before it was tried, and failing is
            // what leaves it standing. Said above the fields rather than beneath one of them:
            // which of the two it was is exactly what is not being said.
            let refused = refused_form(
                &dialog,
                &typed,
                &[BrokenRule {
                    code: SIGN_IN_FAILED,
                    fields: Vec::new(),
                }],
                &speaking,
            );
            return Ok(show(
                pages,
                extensions,
                &refused,
                StatusCode::UNPROCESSABLE_ENTITY,
            ));
        }
    };

    let sessions = &signing_in.sessions;
    let mut cookie = None;
    signing_in
        .transactions
        .in_transaction(Box::pin(async {
            cookie = Some(start_session(sessions.as_ref(), &asked.headers, &account, at).await?);
            // It worked, so it counts against nothing: a reader who comes back often is not
            // somebody guessing.
            failed_sign_ins.it_worked(&written).await
        }))
        .await?;
    let cookie = HeaderValue::from_str(&cookie.unwrap_or_default())
        .map_err(|failure| Failed(Box::new(failure)))?;
    // Resolved as a browser resolves an address, which escapes whatever a header cannot hold, so
    // the admin is only a guard against what cannot happen.
    let back = HeaderValue::from_str(&go_back).unwrap_or(HeaderValue::from_static(ADMIN));
    // Nothing of what was typed is left in an address: an email address in a URL ends up in logs
    // and in the browser's history.
    Ok((
        StatusCode::SEE_OTHER,
        [(LOCATION, back), (SET_COOKIE, cookie)],
    )
        .into_response())
}
