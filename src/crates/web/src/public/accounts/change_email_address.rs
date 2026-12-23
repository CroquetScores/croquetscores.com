//! Where a reader signed in moves their account to another email address, asked for and then
//! confirmed.
//!
//! The asking is this page without a link: the address to move to, and the password the account
//! has now, since a browser left signed in would otherwise let whoever picked it up move the
//! account to an address of their own. It sends a link to the new address and says to check their
//! email there, and says the same whoever the address belongs to. A reader whose account has no
//! password, having only ever signed in with Google, has none to give, and finds no page here at
//! all, opened or posted to.
//!
//! The confirming is the link, which opens this page again. Following it moves nothing by itself:
//! it says where the account will move to, with a button that moves it, since mail systems follow
//! the links in an email to check them before anybody reads it. What the link is worth is asked
//! before the button is shown, and moving asks the same question of the same place, so the page
//! and the answer cannot disagree.
//!
//! Asking for the password makes the asking a way to guess it, so each asking is counted toward
//! the limits signing in is held to, as changing the password counts it: were it counted on that
//! page and not this one, guessing would simply move here. It is counted before the password is
//! checked, and counts for nothing once the password has matched or was never reached.
//!
//! Every part of it needs somebody signed in, and a reader who is not is sent to sign in and
//! brought back, link and all. It needs no scripting.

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
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::accounts::email_address::ask_to_change_email_address::AskToChangeEmailAddress;
use croquetscores_application::operations::accounts::email_address::change_email_address::ChangeEmailAddress;
use croquetscores_application::operations::accounts::email_address::what_a_moving_link_is_worth::{
    MovingLinkWorth, WhatAMovingLinkIsWorth,
};
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfile;
use croquetscores_application::ports::accounts::failed_sign_ins::SignInAttempt;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::accounts::profile::{PROFILE_PATH, to_sign_in};
use crate::public::accounts::sign_in::{MOST_AN_HOUR, counted_as};
use crate::public::{PublicPages, carried_in, link_followed};
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::requests::trusted_proxy::address_of;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::{served_as_of, site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const CHANGE_EMAIL_ADDRESS_PATH: &str = "/account/change-email-address";

/// What asking is refused with when the password given is not the account's.
const WRONG_PASSWORD: &str = "ChangeEmailAddress.WrongPassword";

/// What asking is refused with when the address is the one the account has already.
const UNCHANGED: &str = "ChangeEmailAddress.Unchanged";

/// What moving is refused with when the address was given to another account since the asking.
const TAKEN: &str = "ChangeEmailAddress.Taken";

/// What moving is refused with when the link no longer moves anything.
const NO_LONGER_WORKS: &str = "Link.NoLongerWorks";

/// What a reader is told when there is nothing to press.
struct Said {
    title: String,
    explanation: String,
}

fn asking_for(speaking: &Speaking<'_>, typed: &Typed) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("changeEmailAddress.title"),
        action: CHANGE_EMAIL_ADDRESS_PATH.to_owned(),
        fields: vec![
            Field {
                name: "emailAddress".to_owned(),
                label: say("changeEmailAddress.emailAddress"),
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
            Field {
                name: "currentPassword".to_owned(),
                label: say("changeEmailAddress.currentPassword"),
                kind: Kind::Password,
                autocomplete: "current-password".to_owned(),
                messages: Vec::new(),
                invalid: false,
                autofocus: false,
                only_when: None,
            },
        ],
        submit: say("changeEmailAddress.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// The link travels in the form's own address, as it does on the other pages a link opens: it is
// not a secret the page is keeping from the reader who followed it, and it names no address.
fn confirming_for(speaking: &Speaking<'_>, carried: &str, email_address: &str) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("changeEmailAddress.confirm.title"),
        action: format!("{CHANGE_EMAIL_ADDRESS_PATH}?link={carried}"),
        fields: Vec::new(),
        submit: say("changeEmailAddress.confirm.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: Some(speaking.say(
            "changeEmailAddress.confirm.explanation",
            &HashMap::from([("emailAddress", email_address)]),
        )),
        problems: None,
        alternative: None,
    }
}

fn no_longer_works(speaking: &Speaking<'_>) -> Said {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Said {
        title: say("changeEmailAddress.noLongerWorks.title"),
        explanation: say("changeEmailAddress.noLongerWorks.explanation"),
    }
}

// The page with `body` in it, drawn in `frame`, answered with `status`, for a reader signed in to
// an account with a password, which is the only reader it is drawn for. Somebody's own, every
// answer of it, so none is kept for anybody else.
fn page(
    pages: &PublicPages,
    extensions: &Extensions,
    title: &str,
    body: &str,
    frame: Frame,
    status: StatusCode,
) -> Response {
    let drawn = render(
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
            current_path: Some(CHANGE_EMAIL_ADDRESS_PATH),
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
            path: CHANGE_EMAIL_ADDRESS_PATH,
            frame,
            body,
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

fn showing(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    page(
        pages,
        extensions,
        &dialog.title,
        &render_dialog(dialog),
        Frame::Bare,
        status,
    )
}

fn telling(pages: &PublicPages, extensions: &Extensions, said: &Said) -> Response {
    let profile = speaking_of(extensions).say("changeEmailAddress.profile", &HashMap::new());
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="{PROFILE_PATH}">{}</a></p>"#,
        escape(&said.title),
        escape(&said.explanation),
        escape(&profile),
    );
    page(
        pages,
        extensions,
        &said.title,
        &body,
        Frame::Panel,
        StatusCode::OK,
    )
}

/// The router given, with the page on it: asked for, and confirmed.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_change_email_address_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        CHANGE_EMAIL_ADDRESS_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                opened(&shown, &mediator, requested_at, request).await
            },
        )
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                sent(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn opened(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(reader) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    if !has_password(extensions) {
        return Ok(not_there());
    }
    let speaking = speaking_of(extensions);
    let Some(carried) = carried_in(&asked.uri) else {
        return Ok(showing(
            pages,
            extensions,
            &asking_for(&speaking, &Typed::new()),
            StatusCode::OK,
        ));
    };
    let worth = mediator
        .query(WhatAMovingLinkIsWorth {
            link: link_followed(&asked.uri),
            reader: reader.value().to_owned(),
            followed_at: requested_at.moment(),
        })
        .await
        .map_err(Failed)?;
    Ok(match worth {
        MovingLinkWorth::Works(email_address) => showing(
            pages,
            extensions,
            &confirming_for(&speaking, carried, &email_address),
            StatusCode::OK,
        ),
        MovingLinkWorth::NoLongerWorks => telling(pages, extensions, &no_longer_works(&speaking)),
    })
}

async fn sent(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(reader) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    if !has_password(extensions) {
        return Ok(not_there());
    }
    if carried_in(&asked.uri).is_none() {
        let typed = typed_in(&said_in(&asked.headers, body).await?);
        return ask(pages, mediator, requested_at, &asked, &reader, typed).await;
    }

    let speaking = speaking_of(extensions);
    let moved = mediator
        .send(ChangeEmailAddress::new(
            link_followed(&asked.uri),
            reader.value(),
            speaking.language.tag,
            served_as_of(extensions).host(),
            requested_at.moment(),
        ))
        .await;
    let Err(failure) = moved else {
        return Ok((StatusCode::SEE_OTHER, [(LOCATION, PROFILE_PATH)]).into_response());
    };
    match failure.downcast_ref::<Refused>().map(Refused::code) {
        Some(TAKEN) => {
            let said = Said {
                title: speaking.say("changeEmailAddress.taken.title", &HashMap::new()),
                explanation: speaking.say(TAKEN, &HashMap::new()),
            };
            Ok(telling(pages, extensions, &said))
        }
        Some(NO_LONGER_WORKS) => Ok(telling(pages, extensions, &no_longer_works(&speaking))),
        _ => Err(Failed(failure)),
    }
}

// Asking to move, which is the page posted to with no link.
async fn ask(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    asked: &Parts,
    reader: &AccountId,
    typed: Typed,
) -> Result<Response, Failed> {
    let extensions = &asked.extensions;
    // Counted by the account's address, which is what signing in counts by, so that guesses here
    // and at the other pages share one limit.
    let Some(profile) = mediator
        .query(AccountProfile {
            account: reader.value().to_owned(),
        })
        .await
        .map_err(Failed)?
    else {
        return Ok(to_sign_in(asked));
    };
    let speaking = speaking_of(extensions);
    let dialog = asking_for(&speaking, &typed);
    let signing_in = &pages.signing_in;
    let from = address_of(asked, signing_in.believed.as_ref()).map_err(Failed)?;
    let at = requested_at.moment();

    let failed_sign_ins = &signing_in.failed_sign_ins;
    let address = counted_as(&profile.email_address);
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
        let held = Dialog {
            problems: Some(Problems {
                messages: vec![speaking.say("signIn.tryAgainLater", &HashMap::new())],
                autofocus: false,
            }),
            ..dialog
        };
        return Ok(showing(
            pages,
            extensions,
            &held,
            StatusCode::TOO_MANY_REQUESTS,
        ));
    };
    // An asking that never got as far as the password it gave, or whose password matched,
    // guessed at nothing, and counts for nothing.
    let forgiven = || async {
        signing_in
            .transactions
            .in_transaction(Box::pin(failed_sign_ins.it_worked(&written)))
            .await
    };

    let text = |name: &str| typed.get(name).cloned().unwrap_or_default();
    let asking = mediator
        .send(AskToChangeEmailAddress::new(
            reader.value(),
            text("emailAddress"),
            text("currentPassword"),
            speaking.language.tag,
            served_as_of(extensions).host(),
            at,
        ))
        .await;
    if let Err(failure) = asking {
        let code = failure.downcast_ref::<Refused>().map(Refused::code);
        // Each said beneath the field it is about: a wrong password beneath the password, and the
        // account's own address beneath the address.
        let about = match code {
            Some(WRONG_PASSWORD) => Some((WRONG_PASSWORD, "currentPassword")),
            Some(UNCHANGED) => Some((UNCHANGED, "emailAddress")),
            _ => None,
        };
        let refused = if let Some((code, field)) = about {
            // Failing on the password is what leaves the attempt standing.
            if code != WRONG_PASSWORD {
                forgiven().await?;
            }
            let broken = [BrokenRule {
                code,
                fields: vec![field.into()],
            }];
            refused_form(&dialog, &typed, &broken, &speaking)
        } else {
            let Some(broken) = broken_by(&failure) else {
                return Err(Failed(failure));
            };
            let refused = refused_form(&dialog, &typed, broken, &speaking);
            forgiven().await?;
            refused
        };
        return Ok(showing(
            pages,
            extensions,
            &refused,
            StatusCode::UNPROCESSABLE_ENTITY,
        ));
    }
    forgiven().await?;
    let said = Said {
        title: speaking.say("changeEmailAddress.sent.title", &HashMap::new()),
        explanation: speaking.say("changeEmailAddress.sent.explanation", &HashMap::new()),
    };
    Ok(telling(pages, extensions, &said))
}
