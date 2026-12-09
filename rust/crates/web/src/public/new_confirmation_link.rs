//! Where a reader whose link to confirm their email address has expired asks for another, as
//! `newConfirmationLink.ts` is for the TypeScript site.
//!
//! The expired link is what says which account the new one is for. Its signature still shows the
//! site made it for that account however old it is, so the reader types nothing, and nothing they
//! could type or change sends the new link anywhere but the account's own address: what the page
//! carries is the link, judged as it was on the page it came from, and the account is taken out of
//! it only once it has been found sound.
//!
//! Sending takes the button, not just opening the page, as confirming does, so that nothing is
//! sent by a mail system or a browser fetching the page ahead of the reader.
//!
//! It needs no scripting and nobody signed in.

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
use croquetscores_application::operations::accounts::confirmation_links::ConfirmationLinkWorth;
use croquetscores_application::operations::accounts::send_confirmation_link_again::SendConfirmationLinkAgain;
use croquetscores_application::operations::accounts::what_a_confirmation_link_is_worth::WhatAConfirmationLinkIsWorth;
use croquetscores_domain::refused::Refused;
use uuid::Uuid;

use crate::errors::Failed;
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::sign_in::SIGN_IN_PATH;
use crate::public::{PublicPages, carried_in, given_once, link_followed};
use crate::reader::{has_password, reader_known, signed_in};
use crate::requested_at::RequestedAt;
use crate::site::{served_as_of, site_name_of, website_of};
use crate::theme::theme_of;

/// Where the page is.
pub const NEW_CONFIRMATION_LINK_PATH: &str = "/account/new-confirmation-link";

/// What sending the link again is refused with when the account has been written to as often as
/// it is to be this hour.
const TOO_MANY_LATELY: &str = "EmailsWritten.TooManyLately";

/// The codes sending the link again is refused with, which the page answers with a page of its
/// own. Anything else it is refused with is the site's own failure.
const SENDING_REFUSED: [&str; 4] = [
    "Account.NotFound",
    "Account.Forgotten",
    "Account.AlreadyConfirmed",
    TOO_MANY_LATELY,
];

/// What the page says, and what it offers when it offers anything.
struct Said {
    title: String,
    explanation: String,
    /// Whether the button that sends a new link is on it.
    offers_a_link: bool,
    /// Where to go next, when there is somewhere worth going: where, and the words.
    onwards: Option<(&'static str, String)>,
}

fn said_for(worth: ConfirmationLinkWorth, speaking: &Speaking<'_>) -> Said {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    match worth {
        // A link that still works is traded as readily as one that has expired: whoever holds it
        // is whoever the account's email reached, and asking for another is not something to be
        // refused for asking early.
        ConfirmationLinkWorth::Works | ConfirmationLinkWorth::Expired => Said {
            title: say("newConfirmationLink.title"),
            explanation: say("newConfirmationLink.explanation"),
            offers_a_link: true,
            onwards: None,
        },
        ConfirmationLinkWorth::AlreadyConfirmed => Said {
            title: say("newConfirmationLink.alreadyConfirmed.title"),
            explanation: say("newConfirmationLink.alreadyConfirmed.explanation"),
            offers_a_link: false,
            onwards: Some((SIGN_IN_PATH, say("newConfirmationLink.signIn"))),
        },
        ConfirmationLinkWorth::NoLongerWorks => Said {
            title: say("newConfirmationLink.noLongerWorks.title"),
            explanation: say("newConfirmationLink.noLongerWorks.explanation"),
            offers_a_link: false,
            onwards: None,
        },
    }
}

// The link and the request id travel in the form's own address, as they do on the page the reader
// came from: neither is a secret the page is keeping. The id is minted when the button is drawn,
// so that a double press, or a retry after an answer was lost, asks once and sends one email. The
// id is spelled for an address and the link is not: what reads a link takes the part it signed out
// of the address by name and would find the spelling changed, where an id spelled as it came would
// be a different id on the way back the moment it held an & or a #.
fn asking(carried: &str, request_id: &str, speaking: &Speaking<'_>) -> String {
    let action = format!(
        "{NEW_CONFIRMATION_LINK_PATH}?link={carried}&request={}",
        encoded_component(request_id)
    );
    format!(
        r#"          <form class="asking" method="post" action="{}">
            <button class="button button-submit" type="submit">{}</button>
          </form>"#,
        escape(&action),
        escape(&speaking.say("newConfirmationLink.send", &HashMap::new())),
    )
}

// The page saying `said`, sent as every public page is.
fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    said: &Said,
    carried: &str,
    request_id: &str,
) -> Response {
    let speaking = speaking_of(extensions);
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
    let button = if said.offers_a_link {
        format!("\n{}", asking(carried, request_id, &speaking))
    } else {
        String::new()
    };
    let home = speaking.say(
        "newConfirmationLink.home",
        &HashMap::from([("siteName", site_name_of(extensions))]),
    );
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>{button}{onwards}
          <p><a href="/">{}</a></p>"#,
        escape(&said.title),
        escape(&said.explanation),
        escape(&home),
    );
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &said.title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: Some(NEW_CONFIRMATION_LINK_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: NEW_CONFIRMATION_LINK_PATH,
            frame: Frame::Panel,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    (
        StatusCode::OK,
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

fn to_sign_in() -> Response {
    (StatusCode::SEE_OTHER, [(LOCATION, SIGN_IN_PATH)]).into_response()
}

async fn worth_of(
    mediator: &Mediator,
    asked: &Parts,
    requested_at: RequestedAt,
) -> Result<ConfirmationLinkWorth, Failed> {
    Ok(mediator
        .query(WhatAConfirmationLinkIsWorth {
            link: link_followed(&asked.uri),
            followed_at: requested_at.moment(),
        })
        .await?)
}

/// The router given, with the page on it: shown, and its button pressed.
pub fn register_new_confirmation_link_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        NEW_CONFIRMATION_LINK_PATH,
        // Only the address and the extensions are read, and a request whose body is kept cannot
        // be held across waiting, since the body cannot be shared between threads.
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                let (asked, _) = request.into_parts();
                // A reader with no link has not come from one, and there is nothing here for them
                // to trade.
                let Some(carried) = carried_in(&asked.uri) else {
                    return Ok(to_sign_in());
                };
                let worth = worth_of(&mediator, &asked, requested_at).await?;
                let speaking = speaking_of(&asked.extensions);
                Ok::<_, Failed>(show(
                    &shown,
                    &asked.extensions,
                    &said_for(worth, &speaking),
                    carried,
                    &Uuid::new_v4().to_string(),
                ))
            },
        )
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                let (asked, _) = request.into_parts();
                send(&pages, &mediator, requested_at, &asked).await
            },
        ),
    )
}

async fn send(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    asked: &Parts,
) -> Result<Response, Failed> {
    let Some(carried) = carried_in(&asked.uri) else {
        return Ok(to_sign_in());
    };
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    // A submission that arrived without the id the button was drawn with did not come from the
    // button. It is not refused for that, but it gets an id of its own, and so is nobody's retry. A
    // blank one is no id either: the command refuses that where it is made, and a refusal made
    // there is the site's own code breaking rather than an answer the reader was owed.
    let request_id = given_once(&asked.uri, "request")
        .filter(|given| !given.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let shown = |said: &Said| show(pages, extensions, said, carried, &request_id);
    // Judged again, and by the same question the page asked when it drew the button: what arrives
    // here is whatever was posted, and a link altered between the two is not the link the button
    // was drawn for.
    let worth = worth_of(mediator, asked, requested_at).await?;
    if !matches!(
        worth,
        ConfirmationLinkWorth::Works | ConfirmationLinkWorth::Expired
    ) {
        return Ok(shown(&said_for(worth, &speaking)));
    }

    // Taken out of the link only now that the link is known to be one of ours, unaltered, and for
    // an account that could still be confirmed.
    let Some(carrying) = pages.links.read(&link_followed(&asked.uri)) else {
        return Ok(shown(&said_for(
            ConfirmationLinkWorth::NoLongerWorks,
            &speaking,
        )));
    };

    let command = SendConfirmationLinkAgain::new(
        &request_id,
        carrying.account.value(),
        speaking.language.tag,
        served_as_of(extensions).host(),
        requested_at.moment(),
    )
    .map_err(|refused| Failed(Box::new(refused)))?;
    if let Err(failure) = mediator.send(command).await {
        let Some(code) = failure
            .downcast_ref::<Refused>()
            .map(Refused::code)
            .filter(|code| SENDING_REFUSED.contains(code))
        else {
            return Err(Failed(failure));
        };
        // Told to try later only for the limit; anything else is what the link turned out to be
        // worth, said the way the page says it.
        let said = if code == TOO_MANY_LATELY {
            let say = |key: &str| speaking.say(key, &HashMap::new());
            Said {
                title: say("newConfirmationLink.tooMany.title"),
                explanation: say("newConfirmationLink.tooMany.explanation"),
                offers_a_link: false,
                onwards: None,
            }
        } else if code == ConfirmationLinkWorth::AlreadyConfirmed.code() {
            said_for(ConfirmationLinkWorth::AlreadyConfirmed, &speaking)
        } else {
            said_for(ConfirmationLinkWorth::NoLongerWorks, &speaking)
        };
        return Ok(shown(&said));
    }

    // Nothing of the address on the page or in its address: it says an email is on its way, and
    // says it to everybody alike.
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Ok(shown(&Said {
        title: say("newConfirmationLink.sent.title"),
        explanation: say("newConfirmationLink.sent.explanation"),
        offers_a_link: false,
        onwards: None,
    }))
}
