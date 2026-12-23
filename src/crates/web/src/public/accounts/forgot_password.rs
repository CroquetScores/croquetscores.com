//! Where a reader who cannot sign in asks for a way back in.
//!
//! It asks for an email address, and answers everybody the same: an email is on its way. What is
//! sent depends on whom the address belongs to, and only its owner reads it, so nothing here looks
//! at what was sent, and the address never goes into an address a browser keeps.
//!
//! Asking is limited by the address it came from, so that the page cannot be used to try address
//! after address: past the limit the reader is told to try again later. How often an address is
//! written to is limited too, but that is the operation's, and past it the page says what it always
//! says.
//!
//! It needs no scripting and nobody signed in.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::passwords::reset_password::ResetPassword;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use crate::page::form::{Form, Submitted, Typed, submit_form, typed_in};
use crate::page::layout::{Frame, Shell, encoded_component, render};
use crate::page::theme::theme_of;
use crate::public::{PublicPages, minted_request_id, request_id_from};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::requests::trusted_proxy::address_of;
use crate::serving::errors::Failed;
use crate::serving::site::{served_as_of, site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const FORGOT_PASSWORD_PATH: &str = "/account/forgot-password";

/// How many times one IP address may ask, per hour.
const ASKINGS_AN_HOUR: u32 = 10;

// The request id travels in the form's own address, minted when the form is shown, so that a form
// sent twice, pressed twice or gone back to and pressed again, asks once.
fn form_for(speaking: &Speaking<'_>, request_id: &str, typed: &Typed) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("forgotPassword.title"),
        action: format!(
            "{FORGOT_PASSWORD_PATH}?request={}",
            encoded_component(request_id)
        ),
        fields: vec![Field {
            name: "emailAddress".to_owned(),
            label: say("forgotPassword.emailAddress"),
            kind: Kind::EmailAddress {
                value: typed.get("emailAddress").cloned(),
                suggestions: None,
            },
            autocomplete: "email".to_owned(),
            messages: Vec::new(),
            invalid: false,
            autofocus: false,
            only_when: None,
        }],
        submit: say("forgotPassword.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// The page with `body` in it, drawn in `frame`: the dialog brings its own frame, and what is said
// once it is sent is read on the panel.
fn page_of(pages: &PublicPages, extensions: &Extensions, body: &str, frame: Frame) -> String {
    let speaking = speaking_of(extensions);
    let title = speaking.say("forgotPassword.title", &HashMap::new());
    render(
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
            current_path: Some(FORGOT_PASSWORD_PATH),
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
            path: FORGOT_PASSWORD_PATH,
            frame,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    )
}

// `drawn` answered with `status`. A page holding what a reader typed is kept by nothing in between.
fn sent(status: StatusCode, drawn: String) -> Response {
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
pub fn register_forgot_password_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        FORGOT_PASSWORD_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let dialog = form_for(&speaking, &minted_request_id(), &Typed::new());
            sent(
                StatusCode::OK,
                page_of(&shown, extensions, &render_dialog(&dialog), Frame::Bare),
            )
        })
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                ask(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn ask(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    // An id that is not one the page made is nobody's retry, and the asking gets an id of its
    // own (`request_id_from` says why).
    let request_id = request_id_from(&asked.uri);
    let dialog = form_for(&speaking, &request_id, &typed);
    let signing_in = &pages.signing_in;
    let from = address_of(&asked, signing_in.believed.as_ref()).map_err(Failed)?;
    let at = requested_at.moment();

    // Counted before anything is sent, and written down as it is made, so that askings sent all at
    // once are counted one after another.
    let askings = &signing_in.askings;
    let mut let_through = false;
    signing_in
        .transactions
        .in_transaction(Box::pin(async {
            let_through = askings.ask(&from, at, ASKINGS_AN_HOUR).await?;
            Ok(())
        }))
        .await?;
    if !let_through {
        let held = Dialog {
            problems: Some(Problems {
                messages: vec![speaking.say("forgotPassword.tryAgainLater", &HashMap::new())],
                autofocus: true,
            }),
            ..dialog
        };
        return Ok(sent(
            StatusCode::TOO_MANY_REQUESTS,
            page_of(pages, extensions, &render_dialog(&held), Frame::Bare),
        ));
    }

    let command = ResetPassword::new(
        &request_id,
        typed.get("emailAddress").cloned().unwrap_or_default(),
        speaking.language.tag,
        served_as_of(extensions).host(),
        at,
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    let show = |shown: &Dialog| page_of(pages, extensions, &render_dialog(shown), Frame::Bare);
    let submitted = submit_form(
        Form {
            dialog,
            typed,
            show: &show,
        },
        &speaking,
        mediator.send(command),
    )
    .await
    .map_err(Failed)?;
    if let Submitted::Refused(refused) = submitted {
        return Ok(refused);
    }

    // The same words whoever the address belongs to, and nothing of the address on the page or in
    // the address it is reached at.
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let home = speaking.say(
        "forgotPassword.home",
        &HashMap::from([("siteName", site_name_of(extensions))]),
    );
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="/">{}</a></p>"#,
        escape(&say("forgotPassword.sent.title")),
        escape(&say("forgotPassword.sent.explanation")),
        escape(&home),
    );
    Ok(sent(
        StatusCode::OK,
        page_of(pages, extensions, &body, Frame::Panel),
    ))
}
