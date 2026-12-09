//! Where a reader signed in to an account with no password, having only ever signed in with
//! Google, asks for a link to set one, as `setPassword.ts` is for the TypeScript site.
//!
//! It asks for nothing. It says which address the link will go to, and a button sends it, to the
//! account's own address: a link rather than a form, because being signed in is not enough, and
//! whoever asks has to read the account's mail as well (AskToSetPassword.feature). The link opens
//! the page the forgot password email's link opens, and sets the password there.
//!
//! A reader whose account has a password finds no page here at all, opened or posted to: what they
//! want is the change password page.
//!
//! It needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::account_profile::AccountProfile;
use croquetscores_application::operations::accounts::ask_to_set_password::AskToSetPassword;
use croquetscores_domain::refused::Refused;
use uuid::Uuid;

use crate::dialog::{Dialog, render_dialog};
use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::sign_in::SIGN_IN_PATH;
use crate::public::{PublicPages, given_once};
use crate::reader::{has_password, reader_known, reader_of};
use crate::requested_at::RequestedAt;
use crate::site::{served_as_of, site_name_of, website_of};
use crate::theme::theme_of;

/// Where the page is.
pub const SET_PASSWORD_PATH: &str = "/account/set-password";

/// Where a reader's own account is shown, which the page points back to once the link is sent.
pub const PROFILE_PATH: &str = "/account/profile";

/// What asking is refused with for an account that has a password.
const HAS_PASSWORD: &str = "AskToSetPassword.HasPassword";

// The request id travels in the form's own address, minted when the form is shown, so that a form
// sent twice, pressed twice or gone back to and pressed again, asks once.
fn form_for(speaking: &Speaking<'_>, request_id: &str, email_address: &str) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("setPassword.title"),
        action: format!(
            "{SET_PASSWORD_PATH}?request={}",
            encoded_component(request_id)
        ),
        fields: Vec::new(),
        submit: say("setPassword.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: Some(speaking.say(
            "setPassword.explanation",
            &HashMap::from([("emailAddress", email_address)]),
        )),
        problems: None,
        alternative: None,
    }
}

// The page with `body` in it, drawn in `frame`, for a reader signed in to an account with no
// password, which is the only reader it is drawn for: the dialog brings its own frame, and what is
// said once it is sent is read on the panel. Somebody's own, so kept for nobody else.
fn sent(pages: &PublicPages, extensions: &Extensions, body: &str, frame: Frame) -> Response {
    let speaking = speaking_of(extensions);
    let title = speaking.say("setPassword.title", &HashMap::new());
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
            styles: None,
            current_path: Some(SET_PASSWORD_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: true,
            has_password: false,
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: SET_PASSWORD_PATH,
            frame,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    (
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

/// Back to the address `asked` was made to once the reader has signed in, as `toSignIn` in
/// `profile.ts` sends a reader.
fn to_sign_in(asked: &Parts) -> Response {
    let url = asked
        .uri
        .path_and_query()
        .map_or_else(|| asked.uri.path(), |url| url.as_str());
    let to = format!("{SIGN_IN_PATH}?return={}", encoded_component(url));
    (StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response()
}

/// The router given, with the page on it: shown, and sent.
pub fn register_set_password_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        SET_PASSWORD_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                show(&shown, &mediator, request).await
            },
        )
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                ask(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn show(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    if has_password(extensions) {
        return Ok(not_there());
    }
    // Nobody to send it to: an account forgotten since its reader signed in.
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
    let dialog = form_for(
        &speaking,
        &Uuid::new_v4().to_string(),
        &profile.email_address,
    );
    Ok(sent(
        pages,
        extensions,
        &render_dialog(&dialog),
        Frame::Bare,
    ))
}

async fn ask(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let speaking = speaking_of(extensions);
    // An id given blank, or twice, is not one the form minted; an asking without one is nobody's
    // retry, and gets an id of its own.
    let request_id = given_once(&asked.uri, "request")
        .filter(|given| !given.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let command = AskToSetPassword::new(
        &request_id,
        account.value(),
        speaking.language.tag,
        served_as_of(extensions).host(),
        requested_at.moment(),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    if let Err(failure) = mediator.send(command).await {
        // The page is not there for an account that has a password, and the asking is what says
        // whether it has one, as it stands now.
        if failure.downcast_ref::<Refused>().map(Refused::code) == Some(HAS_PASSWORD) {
            return Ok(not_there());
        }
        return Err(Failed(failure));
    }

    let say = |key: &str| speaking.say(key, &HashMap::new());
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="{PROFILE_PATH}">{}</a></p>"#,
        escape(&say("setPassword.sent.title")),
        escape(&say("setPassword.sent.explanation")),
        escape(&say("setPassword.profile")),
    );
    Ok(sent(pages, extensions, &body, Frame::Panel))
}
