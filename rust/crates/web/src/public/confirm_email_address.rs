//! Where the link registering emails is followed, and where the account gets its name and its
//! password, as `confirmEmailAddress.ts` is for the TypeScript site.
//!
//! Following the link confirms nothing. Mail systems follow the links in an email to check them
//! before anybody reads it, and a link that confirmed when it was followed would confirm an
//! address whose owner never saw the email, and anybody can register with somebody else's address.
//! So the link opens a form, and submitting it is what confirms.
//!
//! The form asks for a name and a password because registering asks for neither: whoever
//! registers has not yet shown the address is theirs, so an account is named, and given its
//! password, by whoever turns out to read mail at the address. That is confirming's decision
//! rather than this page's; the page is the two ends of it.
//!
//! What the link is worth is asked before the form is shown, and the answer decides which page
//! arrives. A reader whose link expired while the email sat unread is owed that on arrival rather
//! than after filling in a name and a password that were never going to be kept. Asking and
//! confirming ask the same question of the same place, so the page a reader was shown and the
//! answer their submission gets cannot disagree.
//!
//! It needs no scripting and nobody signed in, and confirming signs nobody in: the link is often
//! opened on another device from the one registered on, and whoever follows it has shown only that
//! they read mail at the address.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::confirm_email_address::ConfirmEmailAddress;
use croquetscores_application::operations::accounts::confirmation_links::ConfirmationLinkWorth;
use croquetscores_application::operations::accounts::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorth;
use croquetscores_domain::refused::Refused;
use uuid::Uuid;

use crate::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use crate::errors::Failed;
use crate::escape::escape;
use crate::form::{Form, Submitted, Typed, submit_form, typed_in};
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::sign_in::SIGN_IN_PATH;
use crate::public::{PublicPages, carried_in, given_once, report_unreachable};
use crate::reader::{has_password, reader_known, signed_in};
use crate::request_body::said_in;
use crate::requested_at::RequestedAt;
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;

/// Where the page is.
pub const CONFIRM_EMAIL_ADDRESS_PATH: &str = "/account/confirm-email-address";

/// Where a reader whose link has expired is offered a new one. The page itself comes with
/// newConfirmationLink.feature.
pub const NEW_CONFIRMATION_LINK_PATH: &str = "/account/new-confirmation-link";

/// The name Have I Been Pwned is told to the administrator by, as their email says it.
const HAVE_I_BEEN_PWNED: &str = "Have I Been Pwned";

/// What confirming is refused with when nobody could say whether the password has been breached.
const BREACHED_PASSWORDS_UNREACHABLE: &str = "BreachedPasswords.Unreachable";

/// What a reader is told when the link is worth nothing to fill in.
struct Said {
    title: String,
    explanation: String,
    /// Where to go next, when there is somewhere worth going: where, and the words.
    onwards: Option<(String, String)>,
}

// What a reader is told of a link worth `worth`, which is anything but working, or nothing where
// it works.
fn said_for(worth: ConfirmationLinkWorth, speaking: &Speaking<'_>, carried: &str) -> Option<Said> {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Some(match worth {
        ConfirmationLinkWorth::Works => return None,
        // The one refusal that is not the end of it: an expired link still shows which account it
        // was sent for, and can be traded for a new one.
        ConfirmationLinkWorth::Expired => Said {
            title: say("confirmEmailAddress.expired.title"),
            explanation: say("confirmEmailAddress.expired.explanation"),
            // Carrying the link, which is what says which account a new one is for: the page it
            // leads to has nothing else to go on.
            onwards: Some((
                format!("{NEW_CONFIRMATION_LINK_PATH}?link={carried}"),
                say("confirmEmailAddress.expired.newLink"),
            )),
        },
        ConfirmationLinkWorth::AlreadyConfirmed => Said {
            title: say("confirmEmailAddress.alreadyConfirmed.title"),
            explanation: say("confirmEmailAddress.alreadyConfirmed.explanation"),
            onwards: Some((SIGN_IN_PATH.to_owned(), say("confirmEmailAddress.signIn"))),
        },
        // Nothing is offered, because there is nothing to be had: a link that was altered, or made
        // up, or is for an account that has been forgotten, names nothing anybody can trade it
        // for. Offering a new one would be offering to send an email to an account this cannot
        // name.
        ConfirmationLinkWorth::NoLongerWorks => Said {
            title: say("confirmEmailAddress.noLongerWorks.title"),
            explanation: say("confirmEmailAddress.noLongerWorks.explanation"),
            onwards: None,
        },
    })
}

// The worth a confirmation was refused for, by the code it was refused with, or nothing for a
// refusal that is not about the link.
fn refused_for(failure: &Refused) -> Option<ConfirmationLinkWorth> {
    [
        ConfirmationLinkWorth::Expired,
        ConfirmationLinkWorth::NoLongerWorks,
        ConfirmationLinkWorth::AlreadyConfirmed,
    ]
    .into_iter()
    .find(|worth| worth.code() == failure.code())
}

// Every page here is the shell with a body in it, drawn as each public page is.
fn page_of(
    pages: &PublicPages,
    extensions: &Extensions,
    body: &str,
    title: &str,
    frame: Frame,
) -> String {
    render(
        &pages.assets,
        &Shell {
            title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: Some(CONFIRM_EMAIL_ADDRESS_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: CONFIRM_EMAIL_ADDRESS_PATH,
            frame,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    )
}

// `drawn` answered with `status`. Every page here depends on the theme and language cookies and
// the languages the browser asks for, as each public page does; one holding what a reader typed
// is kept by nothing in between.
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

fn telling(pages: &PublicPages, extensions: &Extensions, said: &Said) -> Response {
    let onwards = said
        .onwards
        .as_ref()
        .map_or_else(String::new, |(href, label)| {
            format!(
                "\n          <p><a href=\"{}\">{}</a></p>",
                escape(href),
                escape(label)
            )
        });
    let home = speaking_of(extensions).say(
        "confirmEmailAddress.home",
        &HashMap::from([("siteName", site_name_of(extensions))]),
    );
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>{onwards}
          <p><a href="/">{}</a></p>"#,
        escape(&said.title),
        escape(&said.explanation),
        escape(&home),
    );
    sent(
        StatusCode::OK,
        page_of(pages, extensions, &body, &said.title, Frame::Panel),
    )
}

// The link and the request id travel in the form's own address rather than in hidden fields,
// since neither is a secret the page is keeping: the link is already in the address the reader
// followed. The id is minted when the form is shown, so a submission sent twice, a double press or
// a retry, carries the one id and confirms once.
//
// What is carried over is the link's own characters, exactly as they arrived, so that the
// submission's address is another address carrying that link rather than an address with an
// address inside it: what reads a link takes the part it signed out of the address by name, and
// would find the spelling changed.
fn form_for(speaking: &Speaking<'_>, carried: &str, request_id: &str, typed: &Typed) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let field = |name: &str, label: &str, kind: Kind, autocomplete: &str| Field {
        name: name.to_owned(),
        label: say(label),
        kind,
        autocomplete: autocomplete.to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    Dialog {
        title: say("confirmEmailAddress.title"),
        action: format!(
            "{CONFIRM_EMAIL_ADDRESS_PATH}?link={carried}&request={}",
            encoded_component(request_id)
        ),
        fields: vec![
            field(
                "name",
                "confirmEmailAddress.name",
                Kind::Text {
                    value: typed.get("name").cloned(),
                    suggestions: None,
                },
                "name",
            ),
            // A password being made rather than one being given back, so that a password manager
            // offers to make one instead of offering the last one it kept.
            field(
                "password",
                "confirmEmailAddress.password",
                Kind::Password,
                "new-password",
            ),
            field(
                "passwordConfirmation",
                "confirmEmailAddress.confirmPassword",
                Kind::Password,
                "new-password",
            ),
        ],
        submit: say("confirmEmailAddress.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// What the reader followed, as it reached the site. The whole address rather than the link's own
// characters, because what reads a link takes the part it signed out of the address by name, and
// is the only thing that knows how.
fn link_followed(address: &Uri) -> String {
    address
        .path_and_query()
        .map_or_else(|| address.path().to_owned(), ToString::to_string)
}

/// The router given, with the page on it: shown, and sent.
pub fn register_confirm_email_address_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        CONFIRM_EMAIL_ADDRESS_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                // Only the address and the extensions are read, and a request whose body is kept
                // cannot be held across waiting, since the body cannot be shared between threads.
                show(&shown, &mediator, requested_at, &request.into_parts().0).await
            },
        )
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                send(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn show(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    // A reader with no link is one who has not come from an email. Where signing in sends a reader
    // whose address is not yet confirmed is specified with this page and not built, and until it
    // is, the way on from here is the way in.
    let Some(carried) = carried_in(&request.uri) else {
        return Ok((StatusCode::SEE_OTHER, [(LOCATION, SIGN_IN_PATH)]).into_response());
    };
    let extensions = &request.extensions;
    let speaking = speaking_of(extensions);
    let worth = mediator
        .query(WhatAConfirmationLinkIsWorth {
            link: link_followed(&request.uri),
            followed_at: requested_at.moment(),
        })
        .await?;
    if let Some(said) = said_for(worth, &speaking, carried) {
        return Ok(telling(pages, extensions, &said));
    }
    let dialog = form_for(
        &speaking,
        carried,
        &Uuid::new_v4().to_string(),
        &Typed::new(),
    );
    let title = speaking.say("confirmEmailAddress.title", &HashMap::new());
    Ok(sent(
        StatusCode::OK,
        page_of(
            pages,
            extensions,
            &render_dialog(&dialog),
            &title,
            Frame::Bare,
        ),
    ))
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
    let link = link_followed(&parts.uri);
    let carried = carried_in(&parts.uri).unwrap_or_default();
    // A submission that arrived without the id the form was shown with is one that did not come
    // from the form. It is not refused for that, since there is nothing wrong with what was typed,
    // but it gets an id of its own, and so is nobody's retry. An id given twice is not an id
    // either, and neither is a blank one: the command refuses that where it is made, and a refusal
    // made there is the site's own code breaking rather than an answer the reader was owed.
    let request_id = given_once(&parts.uri, "request")
        .filter(|given| !given.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let dialog = form_for(&speaking, carried, &request_id, &typed);
    let title = speaking.say("confirmEmailAddress.title", &HashMap::new());
    let show = |shown: &Dialog| {
        page_of(
            pages,
            extensions,
            &render_dialog(shown),
            &title,
            Frame::Bare,
        )
    };

    let text = |name: &str| typed.get(name).cloned().unwrap_or_default();
    let command = ConfirmEmailAddress::new(
        &request_id,
        link,
        text("name"),
        text("password"),
        text("passwordConfirmation"),
        requested_at.moment(),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    let submitted = submit_form(
        Form {
            dialog: dialog.clone(),
            typed: typed.clone(),
            show: &show,
        },
        &speaking,
        mediator.send(command),
    )
    .await;
    let failure = match submitted {
        // Confirmed. The reader is told so and pointed to sign in, rather than signed in: they have
        // shown they read mail at the address, which is not the same as knowing the password, and
        // the device they read their mail on is often not the one they registered on.
        Ok(Submitted::Sent(())) => {
            let say = |key: &str| speaking.say(key, &HashMap::new());
            let said = Said {
                title: say("confirmEmailAddress.confirmed.title"),
                explanation: say("confirmEmailAddress.confirmed.explanation"),
                onwards: Some((SIGN_IN_PATH.to_owned(), say("confirmEmailAddress.signIn"))),
            };
            return Ok(telling(pages, extensions, &said));
        }
        // Refused for a broken rule: the form is shown again, with each rule beneath the field it
        // is about, and there is nothing to add.
        Ok(Submitted::Refused(refused)) => return Ok(refused),
        Err(failure) => failure,
    };
    let Some(refused) = failure.downcast_ref::<Refused>() else {
        return Err(Failed(failure));
    };
    // Nobody could say whether the password has been breached, so the address is not confirmed,
    // the administrator is told, and the reader is shown their form again saying so above the
    // fields. The link is not spent by it, so trying again later needs no new one.
    if refused.code() == BREACHED_PASSWORDS_UNREACHABLE {
        report_unreachable(mediator, HAVE_I_BEEN_PWNED, extensions, requested_at).await;
        let shown = Dialog {
            problems: Some(Problems {
                messages: vec![speaking.say(refused.code(), &HashMap::new())],
                autofocus: true,
            }),
            ..dialog
        };
        return Ok(sent(StatusCode::SERVICE_UNAVAILABLE, show(&shown)));
    }
    let Some(said) = refused_for(refused).and_then(|worth| said_for(worth, &speaking, carried))
    else {
        return Err(Failed(failure));
    };
    Ok(telling(pages, extensions, &said))
}
