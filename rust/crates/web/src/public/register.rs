//! Where somebody asks for an account, as `register.ts` is for the TypeScript site.
//!
//! It asks for an email address and nothing else, because registering takes nothing else: whoever
//! registers has not yet shown the address is theirs, so the name and the password are given by
//! whoever turns out to read mail at it, on the page the link opens (confirmEmailAddress.feature).
//!
//! Every registration ends at the welcome page, whoever the address belongs to. What differs,
//! whether an account is made and which email is sent, is registering's to decide, and only the
//! address's owner learns it. So nothing here looks at what registering did, and the address is
//! never put in an address a browser keeps: it goes in the body of a post and nowhere else.
//!
//! Registering is where a reader begins to be able to write, so they are asked to agree to the
//! terms of use for those who write, by ticking a box (terms_of_use.rs). A registration without it
//! is shown again with the box said to need ticking, and records nothing.
//!
//! The page is guarded by reCAPTCHA, which runs in the reader's browser and hands the form a
//! token. Registering asks for no password and hashes nothing, so this is all that stands between
//! a program and somebody's inbox: without it anybody could have the site email an address of
//! their choosing three times an hour. A reader whose browser did not run the script sends no
//! token, and is told the page needs scripting rather than refused, because nothing is wrong with
//! what they typed.
//!
//! The offer to register with Google, and what the page says when Google sent the reader back
//! refused, come with the way in by Google (google.feature), as they do for the sign in page: the
//! TypeScript site makes the offer only where it is given Google's credentials, which the Rust site
//! does not read yet, and the specs give it none. Until then the page is drawn as the TypeScript
//! site draws it without them, and an address saying why Google refused is the page as it opens.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::register_account::RegisterAccount;
use croquetscores_application::operations::accounts::report_unreachable_service::ReportUnreachableService;
use croquetscores_application::validation_behaviour::broken_by;
use uuid::Uuid;

use crate::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use crate::errors::Failed;
use crate::escape::escape;
use crate::form::{Typed, refused_form, typed_in};
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::java_script_required::JAVA_SCRIPT_REQUIRED_PATH;
use crate::public::registrations_suspended::REGISTRATIONS_SUSPENDED_PATH;
use crate::public::terms_of_use::{agreed, agreeing_to, not_agreed};
use crate::public::welcome::WELCOME_PATH;
use crate::public::{PublicPages, given_once};
use crate::reader::{has_password, reader_known, signed_in};
use crate::reader_check::Judgement;
use crate::request_body::said_in;
use crate::requested_at::RequestedAt;
use crate::site::{served_as_of, site_name_of, website_of};
use crate::theme::theme_of;

/// Where the page is.
pub const REGISTER_PATH: &str = "/account/register";

/// The field reCAPTCHA's script fills in, and the form sends back.
pub const TOKEN_FIELD: &str = "recaptchaToken";

/// The name reCAPTCHA is told to the administrator by, as their email says it.
const RECAPTCHA: &str = "reCAPTCHA";

/// The router given, with the page on it: shown, and sent.
pub fn register_register_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        REGISTER_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let dialog = form_for(&speaking, &minted(), &Typed::new());
            show(&shown, extensions, &dialog, StatusCode::OK)
        })
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                send(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

// An id made afresh, in the shape the form is given one.
fn minted() -> String {
    Uuid::new_v4().to_string()
}

// Whether `given` is in the shape of an id the form was given: hexadecimal digits in groups of
// eight, four, four, four and twelve, joined by hyphens, in either case. The shape the TypeScript
// site holds it to, and no more, so that a brace or a prefix a reader of UUIDs would take is not.
fn is_minted(given: &str) -> bool {
    let groups: Vec<&str> = given.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
            group.len() == length && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

// The request id travels in the form's own address, minted when the form is shown, so that a form
// sent twice, pressed twice or gone back to and sent again, registers once.
fn form_for(speaking: &Speaking<'_>, request_id: &str, typed: &Typed) -> Dialog {
    let nothing = HashMap::new();
    Dialog {
        title: speaking.say("register.title", &nothing),
        action: format!("{REGISTER_PATH}?request={}", encoded_component(request_id)),
        fields: vec![
            Field {
                name: "emailAddress".to_owned(),
                label: speaking.say("register.emailAddress", &nothing),
                kind: Kind::EmailAddress {
                    value: typed.get("emailAddress").cloned(),
                    suggestions: None,
                },
                autocomplete: "email".to_owned(),
                messages: Vec::new(),
                invalid: false,
                autofocus: false,
                only_when: None,
            },
            agreeing_to(speaking, typed),
        ],
        submit: speaking.say("register.submit", &nothing),
        elsewhere: Vec::new(),
        // Empty until the script fills it in, and sent empty by a browser that has no script to
        // fill it: what arrives with nothing in it is a reader nobody judged, which is not the
        // same as one judged not to be a person.
        hidden: vec![(TOKEN_FIELD.to_owned(), String::new())],
        notice: None,
        problems: None,
        alternative: None,
    }
}

// Google's script, asked for by the page when there is a key to ask it with. It is the one script
// the public side loads, and the page works without it in every way but this: a reader who does
// not run it is told so.
//
// The token is asked for as the form is sent, not as the page opens. A token lasts two minutes and
// is good once, so one asked for on arrival would be stale for a reader who took their time, and
// missing for one who sent the form before it came. A browser in which Google's script never
// arrived sends the form as it is, with no token, and is told the page needs scripting.
//
// The form is held while the token is asked for, and a second press in that time does nothing:
// sending it again would ask for a second token.
fn script(site_key: Option<&str>) -> String {
    let Some(site_key) = site_key else {
        return String::new();
    };
    // Written into the script as JSON writes text, as the TypeScript site writes them.
    let quoted = |text: &str| serde_json::Value::from(text).to_string();
    format!(
        r#"
    <script src="https://www.google.com/recaptcha/api.js?render={}"></script>
    <script>
      (function () {{
        var token = document.getElementsByName({})[0];
        var form = token.form;
        var asking = false;
        form.addEventListener("submit", function (event) {{
          if (typeof grecaptcha === "undefined") return;
          event.preventDefault();
          if (asking) return;
          asking = true;
          grecaptcha.ready(function () {{
            grecaptcha
              .execute({}, {{ action: "register" }})
              .then(
                function (made) {{ token.value = made; }},
                function () {{ token.value = ""; }},
              )
              .then(function () {{
                asking = false;
                form.submit();
              }});
          }});
        }});
      }})();
    </script>"#,
        escape(site_key),
        quoted(TOKEN_FIELD),
        quoted(site_key),
    )
}

// The page with `dialog` on it, answered with `status`. A page holding what a reader typed, which
// every page but the one first shown is, is kept by nothing in between.
fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    let speaking = speaking_of(extensions);
    let title = speaking.say("register.title", &HashMap::new());
    // The token the script fills in travels as a field of the form, which is how reCAPTCHA is
    // meant to be sent: the dialog draws it with the fields, and the script is written beside it.
    let body = format!(
        "{}{}",
        render_dialog(dialog),
        script(pages.reader_check.site_key())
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
            styles: None,
            current_path: Some(REGISTER_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: REGISTER_PATH,
            frame: Frame::Bare,
            body: &body,
            // A reader without scripting cannot be judged, so they are told before they fill
            // anything in rather than after.
            without_scripting: Some(JAVA_SCRIPT_REQUIRED_PATH),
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

fn see_other(path: &'static str) -> Response {
    (StatusCode::SEE_OTHER, [(LOCATION, path)]).into_response()
}

async fn send(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let typed = typed_in(&said_in(&parts.headers, body).await?);
    let extensions = &parts.extensions;
    let speaking = speaking_of(extensions);
    // An id that is not one the form minted, given blank or given twice, is nobody's retry, and
    // gets an id of its own. Held to the form's shape so that what is kept against it is bounded
    // and cannot be made to collide with another page's id.
    let request_id = given_once(&parts.uri, "request")
        .filter(|given| is_minted(given))
        .unwrap_or_else(minted);
    let dialog = form_for(&speaking, &request_id, &typed);
    let website = served_as_of(extensions).host();

    let Ok(judgement) = pages
        .reader_check
        .judge(typed.get(TOKEN_FIELD).map(String::as_str))
        .await
    else {
        // Nobody judged, and a registration nobody judged is the thing the check is there to
        // stop. Nothing is recorded, the administrator is told, and the reader is told that
        // registering is suspended for now rather than that they did anything wrong.
        report_unreachable(mediator, website, requested_at).await;
        return Ok(see_other(REGISTRATIONS_SUSPENDED_PATH));
    };
    match judgement {
        // No token at all is a browser that did not run the script, which is not the same as a
        // reader Google will not stand behind.
        Judgement::NoJudgement => return Ok(see_other(JAVA_SCRIPT_REQUIRED_PATH)),
        Judgement::NotAPerson => {
            let refused = Dialog {
                problems: Some(Problems {
                    messages: vec![speaking.say("Registration.NotAPerson", &HashMap::new())],
                    autofocus: true,
                }),
                ..dialog
            };
            return Ok(show(
                pages,
                extensions,
                &refused,
                StatusCode::UNPROCESSABLE_ENTITY,
            ));
        }
        Judgement::APerson => {}
    }

    if !agreed(&typed) {
        let refused = refused_form(&dialog, &typed, &[not_agreed()], &speaking);
        return Ok(show(
            pages,
            extensions,
            &refused,
            StatusCode::UNPROCESSABLE_ENTITY,
        ));
    }

    let command = RegisterAccount::new(
        &request_id,
        typed.get("emailAddress").cloned().unwrap_or_default(),
        speaking.language.tag,
        website,
        requested_at.moment(),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    if let Err(failure) = mediator.send(command).await {
        let Some(broken) = broken_by(&failure) else {
            return Err(Failed(failure));
        };
        let refused = refused_form(&dialog, &typed, broken, &speaking);
        return Ok(show(
            pages,
            extensions,
            &refused,
            StatusCode::UNPROCESSABLE_ENTITY,
        ));
    }

    // The same page whoever the address belongs to, and nothing of the address in the address it
    // is reached at.
    Ok(see_other(WELCOME_PATH))
}

// Tells the administrator that reCAPTCHA could not be reached, as `reportUnreachable` does for
// the TypeScript site: its own request to the application, in its own transaction, because the
// registration that found the service down was refused and recorded nothing. Whatever goes wrong
// with the telling is logged and not shown: the reader is owed the answer to what they asked,
// which is that it cannot be done just now, and not an error page about an email they will never
// see.
async fn report_unreachable(mediator: &Mediator, website: &str, requested_at: RequestedAt) {
    let report = ReportUnreachableService::new(RECAPTCHA, website, requested_at.moment());
    if let Err(failure) = mediator.send(report).await {
        tracing::error!("Could not report {RECAPTCHA} unreachable: {failure}");
    }
}
