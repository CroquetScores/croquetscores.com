//! Where a reader signs in with their email address and their password.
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
//! Where the site has been given Google's credentials, the page also offers signing in with
//! Google, at the top of the form, as the register page does (auth/google.rs). The offer carries
//! where the reader goes back to, so that coming in by Google goes back to the same page a password
//! would. A reader Google did not let in is brought back here and told why, by a code in the
//! address, which the page says only if it is one the way back sends.
//!
//! It needs no scripting and nobody signed in.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, SET_COOKIE, VARY};
use axum::http::{Extensions, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::operations::accounts::signing_in::sign_in::SignIn;
use croquetscores_application::ports::accounts::failed_sign_ins::{
    FailedSignIns, MostAnHour, SignInAttempt,
};
use croquetscores_application::ports::accounts::password_reset_askings::PasswordResetAskings;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Elsewhere, Field, Kind, Problems, render_dialog};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::{Frame, Shell, encoded_component, render};
use crate::page::theme::{safe_return_path, theme_of};
use crate::public::accounts::forgot_password::FORGOT_PASSWORD_PATH;
use crate::public::accounts::google_offer::{
    GOOGLE_PATH, SentFrom, refusal_from_google, with_google,
};
use crate::public::accounts::register::REGISTER_PATH;
use crate::public::{PublicPages, given_once};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::readers::session::start_session;
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::requests::trusted_proxy::{Believed, address_of};
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};

/// Where the page is.
pub const SIGN_IN_PATH: &str = "/account/sign-in";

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
/// both are written, and whose word is taken for where an attempt came from; and what asking for a
/// way back in when signing in will not do is counted in.
///
/// Its `Debug` writes out the proxies it believes, and leaves out the ports it asks, which have
/// nothing to show.
pub struct SigningIn {
    /// Where a session is started once the password is right.
    pub sessions: Arc<dyn Sessions>,
    /// Where each attempt is counted before the password is checked.
    pub failed_sign_ins: Arc<dyn FailedSignIns>,
    /// Where the counting and the starting are each done in a transaction of their own.
    pub transactions: Arc<dyn Transactions>,
    /// The proxies whose word is taken for the address an attempt came from (`requests/trusted_proxy.rs`).
    pub believed: Option<Believed>,
    /// Where each asking for a way back in is counted (`forgot_password.rs`).
    pub askings: Arc<dyn PasswordResetAskings>,
}

impl fmt::Debug for SigningIn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SigningIn")
            .field("believed", &self.believed)
            .finish_non_exhaustive()
    }
}

/// The email address as it is counted: trimmed, and in lower case.
#[must_use]
pub fn counted_as(typed: &str) -> String {
    EmailAddress::new(typed).map_or_else(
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
///
/// # Panics
///
/// Never in practice: only where the origin a return is resolved against is not a URL, which it is.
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
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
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
            let mut dialog = form_for(
                &speaking,
                &go_back_to(given_once(request.uri(), "return").as_deref()),
                &Typed::new(),
                shown.google_offered,
            );
            let refused = given_once(request.uri(), "refused");
            if let Some(refusal) = refusal_from_google(refused.as_deref()) {
                dialog.problems = Some(Problems {
                    messages: vec![said(&speaking, refusal)],
                    autofocus: false,
                });
            }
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

fn form_for(speaking: &Speaking<'_>, go_back: &str, typed: &Typed, google_offered: bool) -> Dialog {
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
        // Carrying where the reader goes back to, so that coming in by Google goes back to the
        // same page a password would.
        alternative: google_offered.then(|| {
            with_google(
                said(speaking, "signIn.withGoogle"),
                said(speaking, "signIn.or"),
                format!(
                    "{GOOGLE_PATH}?from={}&return={}",
                    SentFrom::SignIn.name(),
                    encoded_component(go_back)
                ),
                None,
            )
        }),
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
            stylesheet: None,
            current_path: Some(SIGN_IN_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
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
    let dialog = form_for(&speaking, &go_back, &typed, pages.google_offered);
    let signing_in = &pages.signing_in;
    let typed_address = typed.get("emailAddress").map_or("", String::as_str);
    let address = counted_as(typed_address);
    let from = address_of(&asked, signing_in.believed.as_ref()).map_err(Failed)?;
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
