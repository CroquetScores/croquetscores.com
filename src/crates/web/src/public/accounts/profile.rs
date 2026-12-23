//! Where a reader signed in sees their own account: what it is called, the email address it is
//! reached at, and the pages that change either, or the password, or forget the account. It
//! changes nothing itself, and it is not a form, so it is read on the panel rather than in a
//! dialog.
//!
//! A reader who is not signed in is sent to sign in and brought back. So is one whose account has
//! nothing to show, which is one forgotten since they signed in: the page treats that as nobody
//! signed in, which is what it has become.
//!
//! The name and the address are the account's own, not words of the reader's language, so they
//! are shown as they are, whatever language the page is in.
//!
//! It needs no scripting.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfile;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::speaking_of;
use crate::page::account_menu::{OfferedTo, offered_to};
use crate::page::layout::{Frame, Shell, encoded_component, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::accounts::sign_in::SIGN_IN_PATH;
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const PROFILE_PATH: &str = "/account/profile";

// The pages that change the account, in the order the account menu offers them, and in its words.
// The ones that ask for the password the account has now are offered only to an account that has
// one, and setting a password only to one that has none. Forgetting it comes last, and the menu
// does not offer it: what cannot be undone is not put a slip away from signing out.
const CHANGES: [(&str, &str, OfferedTo); 6] = [
    (
        "/account/change-name",
        "account.changeName",
        OfferedTo::Every,
    ),
    (
        "/account/change-email-address",
        "account.changeEmailAddress",
        OfferedTo::WithAPassword,
    ),
    (
        "/account/change-password",
        "account.changePassword",
        OfferedTo::WithAPassword,
    ),
    (
        "/account/set-password",
        "account.setPassword",
        OfferedTo::WithoutAPassword,
    ),
    ("/account/api-keys", "account.apiKeys", OfferedTo::Every),
    (
        "/account/forget-account",
        "account.forgetAccount",
        OfferedTo::Every,
    ),
];

/// Back to the address `asked` was made to once the reader has signed in.
#[must_use]
pub fn to_sign_in(asked: &Parts) -> Response {
    let url = asked
        .uri
        .path_and_query()
        .map_or_else(|| asked.uri.path(), |url| url.as_str());
    let to = format!("{SIGN_IN_PATH}?return={}", encoded_component(url));
    (StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response()
}

/// Whether `failure` says the account asking has been forgotten. Forgetting an account ends its
/// sessions afterwards, not with it, so a form sent in between comes from a reader signed in to
/// nothing, and is answered as though they were not signed in at all.
#[must_use]
pub fn account_forgotten(failure: &Failure) -> bool {
    failure.downcast_ref::<Refused>().map(Refused::code) == Some("Account.Forgotten")
}

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_profile_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        PROFILE_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                shown(&pages, &mediator, request).await
            },
        ),
    )
}

async fn shown(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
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
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let mut changes = String::new();
    for (href, words, offered) in CHANGES {
        if offered_to(offered, profile.has_password) {
            let _ = write!(
                changes,
                "\n            <li><a href=\"{href}\">{}</a></li>",
                escape(&say(words))
            );
        }
    }
    let title = say("profile.title");
    let body = format!(
        r#"          <h1>{}</h1>
          <dl class="profile">
            <dt id="profile-name-label">{}</dt>
            <dd class="profile-own" id="profile-name">{}</dd>
            <dt id="profile-email-address-label">{}</dt>
            <dd class="profile-own" id="profile-email-address">{}</dd>
          </dl>
          <ul class="profile-changes">{changes}
          </ul>"#,
        escape(&title),
        escape(&say("profile.name")),
        escape(&profile.name),
        escape(&say("profile.emailAddress")),
        escape(&profile.email_address),
    );
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(PROFILE_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: true,
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: PROFILE_PATH,
            frame: Frame::Panel,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    // Somebody's own, so kept for nobody else.
    Ok((
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response())
}
