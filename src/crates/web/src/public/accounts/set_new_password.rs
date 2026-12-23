//! Where the link a reader was emailed to get back in opens, and where they choose a new password.
//!
//! What the link is worth is asked before the form is shown, so that a reader whose link has
//! expired, or has already been used, is told so on arrival rather than after choosing a password
//! that was never going to be kept. Setting the password asks the same question of the same place,
//! so the page a reader was shown and the answer their submission gets cannot disagree.
//!
//! Setting a new password ends every session the account has, on every device: a reader may be
//! setting one because somebody else got in, and somebody else would otherwise stay in. The reader
//! who set it is signed out with the rest, and pointed to sign in with what they have just chosen.
//!
//! It needs no scripting and nobody signed in.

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
use croquetscores_application::operations::accounts::passwords::set_new_password::{
    NewPasswordSet, SetNewPassword,
};
use croquetscores_application::operations::accounts::passwords::set_new_password_links::SetNewPasswordLinkWorth;
use croquetscores_application::operations::accounts::passwords::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorth;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use crate::page::form::{Form, Submitted, Typed, submit_form, typed_in};
use crate::page::layout::{Frame, Shell, encoded_component, render};
use crate::page::theme::theme_of;
use crate::public::accounts::forgot_password::FORGOT_PASSWORD_PATH;
use crate::public::accounts::sign_in::SIGN_IN_PATH;
use crate::public::{
    PublicPages, carried_in, link_followed, minted_request_id, report_unreachable, request_id_from,
};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::readers::session::{SESSION_GONE, end_session};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const SET_NEW_PASSWORD_PATH: &str = "/account/set-new-password";

/// The name Have I Been Pwned is told to the administrator by, as their email says it.
const HAVE_I_BEEN_PWNED: &str = "Have I Been Pwned";

/// What setting is refused with when nobody could say whether the password has been breached.
const BREACHED_PASSWORDS_UNREACHABLE: &str = "BreachedPasswords.Unreachable";

/// What a reader is told when there is nothing to fill in.
struct Said {
    title: String,
    explanation: String,
    /// Where to go next: where, and the words.
    onwards: (&'static str, String),
}

// What a reader is told of a link worth `worth`, which is anything but working, or nothing where
// it works. Either way the way on is to ask again: an expired link can be traded for a new one,
// which is what the forgot password page is for, and one that no longer works can be replaced.
fn said_for(worth: SetNewPasswordLinkWorth, speaking: &Speaking<'_>) -> Option<Said> {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let (title, explanation) = match worth {
        SetNewPasswordLinkWorth::Works => return None,
        SetNewPasswordLinkWorth::Expired => (
            "setNewPassword.expired.title",
            "setNewPassword.expired.explanation",
        ),
        SetNewPasswordLinkWorth::NoLongerWorks => (
            "setNewPassword.noLongerWorks.title",
            "setNewPassword.noLongerWorks.explanation",
        ),
    };
    Some(Said {
        title: say(title),
        explanation: say(explanation),
        onwards: (FORGOT_PASSWORD_PATH, say("setNewPassword.askAgain")),
    })
}

// The worth a setting was refused for, by the code it was refused with, or nothing for a refusal
// that is not about the link.
fn refused_for(failure: &Refused) -> Option<SetNewPasswordLinkWorth> {
    [
        SetNewPasswordLinkWorth::Expired,
        SetNewPasswordLinkWorth::NoLongerWorks,
    ]
    .into_iter()
    .find(|worth| worth.code() == failure.code())
}

// The link and the request id travel in the form's own address, as they do on the page a
// confirmation link opens: neither is a secret the page is keeping, and the id is minted when the
// form is shown so that a submission sent twice sets one password. Every field is a password, and
// a password is never handed back to the form: a field of that kind has nowhere to hold one.
fn form_for(speaking: &Speaking<'_>, carried: &str, request_id: &str) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let field = |name: &str, label: &str| Field {
        name: name.to_owned(),
        label: say(label),
        kind: Kind::Password,
        autocomplete: "new-password".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    Dialog {
        title: say("setNewPassword.title"),
        action: format!(
            "{SET_NEW_PASSWORD_PATH}?link={carried}&request={}",
            encoded_component(request_id)
        ),
        fields: vec![
            field("password", "setNewPassword.password"),
            field("passwordConfirmation", "setNewPassword.confirmPassword"),
        ],
        submit: say("setNewPassword.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// Every page here is the shell with a body in it. Who the reader was is read as the request
// arrives, and a reader whose sessions this request ended, `signed_out`, is not signed in to
// anything any more.
fn page_of(
    pages: &PublicPages,
    extensions: &Extensions,
    body: &str,
    title: &str,
    frame: Frame,
    signed_out: bool,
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
            stylesheet: None,
            current_path: Some(SET_NEW_PASSWORD_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: !signed_out && signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: SET_NEW_PASSWORD_PATH,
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

fn telling(
    pages: &PublicPages,
    extensions: &Extensions,
    said: &Said,
    signed_out: bool,
) -> Response {
    let (href, label) = &said.onwards;
    let home = speaking_of(extensions).say(
        "setNewPassword.home",
        &HashMap::from([("siteName", site_name_of(extensions))]),
    );
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="{}">{}</a></p>
          <p><a href="/">{}</a></p>"#,
        escape(&said.title),
        escape(&said.explanation),
        escape(href),
        escape(label),
        escape(&home),
    );
    sent(
        StatusCode::OK,
        page_of(
            pages,
            extensions,
            &body,
            &said.title,
            Frame::Panel,
            signed_out,
        ),
    )
}

// A reader with no link has not come from an email, and there is nothing here for them: the way
// on is to ask for one.
fn to_ask() -> Response {
    (StatusCode::SEE_OTHER, [(LOCATION, FORGOT_PASSWORD_PATH)]).into_response()
}

/// The router given, with the page on it: shown, and sent.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_set_new_password_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        SET_NEW_PASSWORD_PATH,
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
                set(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn show(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    asked: &Parts,
) -> Result<Response, Failed> {
    let Some(carried) = carried_in(&asked.uri) else {
        return Ok(to_ask());
    };
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    let worth = mediator
        .query(WhatASetNewPasswordLinkIsWorth {
            link: link_followed(&asked.uri),
            followed_at: requested_at.moment(),
        })
        .await?;
    if let Some(said) = said_for(worth, &speaking) {
        return Ok(telling(pages, extensions, &said, false));
    }
    let dialog = form_for(&speaking, carried, &minted_request_id());
    Ok(sent(
        StatusCode::OK,
        page_of(
            pages,
            extensions,
            &render_dialog(&dialog),
            &dialog.title,
            Frame::Bare,
            false,
        ),
    ))
}

async fn set(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let Some(carried) = carried_in(&asked.uri) else {
        return Ok(to_ask());
    };
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    // An id that is not one the page made is nobody's retry, and the setting gets an id of its
    // own (`request_id_from` says why).
    let request_id = request_id_from(&asked.uri);
    let dialog = form_for(&speaking, carried, &request_id);
    let show = |shown: &Dialog| {
        page_of(
            pages,
            extensions,
            &render_dialog(shown),
            &shown.title,
            Frame::Bare,
            false,
        )
    };

    let text = |name: &str| typed.get(name).map_or("", String::as_str);
    let command = SetNewPassword::new(
        &request_id,
        link_followed(&asked.uri),
        text("password"),
        text("passwordConfirmation"),
        requested_at.moment(),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    let submitted = submit_form(
        Form {
            dialog: dialog.clone(),
            typed: Typed::new(),
            show: &show,
        },
        &speaking,
        mediator.send(command),
    )
    .await;
    let failure = match submitted {
        Ok(Submitted::Sent(set)) => {
            return signed_out(pages, &asked, &speaking, &set).await;
        }
        // Refused for a broken rule: the form is shown again, with each rule beneath the field it
        // is about.
        Ok(Submitted::Refused(refused)) => return Ok(refused),
        Err(failure) => failure,
    };
    let Some(refused) = failure.downcast_ref::<Refused>() else {
        return Err(Failed(failure));
    };
    // Nobody could say whether the password has been breached, so it is not set, and the reader is
    // told so above the fields. The link is not spent by it, so trying again later needs no new
    // one.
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
    let Some(worth) = refused_for(refused) else {
        return Err(Failed(failure));
    };
    let said = said_for(worth, &speaking).expect("A link refused is not one that works.");
    Ok(telling(pages, extensions, &said, false))
}

// Every session the account has, on every device, including whichever this reader was in: they
// sign in with what they have just chosen. Where setting it revoked the account's keys, they are
// told so too, since an app using one has stopped; an account that had none is told nothing of
// keys, which most have never heard of (forgot_password.feature).
async fn signed_out(
    pages: &PublicPages,
    asked: &Parts,
    speaking: &Speaking<'_>,
    set: &NewPasswordSet,
) -> Result<Response, Failed> {
    let account = &set.account;
    let sessions = pages.signing_in.sessions.as_ref();
    pages
        .signing_in
        .transactions
        .in_transaction(Box::pin(async {
            sessions.end_every_one_for(account).await?;
            end_session(sessions, &asked.headers).await
        }))
        .await?;
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let said = Said {
        title: say("setNewPassword.changed.title"),
        explanation: say(if set.keys_revoked > 0 {
            "setNewPassword.changed.explanationKeysRevoked"
        } else {
            "setNewPassword.changed.explanation"
        }),
        onwards: (SIGN_IN_PATH, say("setNewPassword.signIn")),
    };
    let mut told = telling(pages, &asked.extensions, &said, true);
    told.headers_mut()
        .append(SET_COOKIE, HeaderValue::from_static(SESSION_GONE));
    Ok(told)
}
