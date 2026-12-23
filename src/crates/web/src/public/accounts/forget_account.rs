//! Where a reader signed in has their account forgotten, asked for twice over because it cannot be
//! undone.
//!
//! The first asking is this page without a link: it emails a link to the account's own address,
//! so that whoever asks has to be able to read the account's email as well as be signed in to it.
//! The second is that link, which opens this page again.
//!
//! Following the link forgets nothing by itself. It shows what forgetting means, with a button
//! that does it: mail systems follow the links in an email to check them before anybody reads it,
//! and a link that forgot an account when it was followed would forget it before its owner had
//! seen the email. What the link is worth is asked before the button is shown, and forgetting asks
//! the same question of the same place, so the page and the answer cannot disagree.
//!
//! Every part of it needs somebody signed in, and a reader who is not is sent to sign in and
//! brought back, link and all. Forgetting ends every session the account has, on every device,
//! since nobody can sign in to it again.
//!
//! It needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, SET_COOKIE, VARY};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::forgetting::ask_to_forget_account::AskToForgetAccount;
use croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccount;
use croquetscores_application::operations::accounts::forgetting::what_a_forgetting_link_is_worth::{
    ForgettingLinkWorth, WhatAForgettingLinkIsWorth,
};
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, render_dialog};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::accounts::profile::to_sign_in;
use crate::public::{PublicPages, carried_in, link_followed};
use crate::readers::reader::{has_password, reader_known, reader_of, signed_in};
use crate::readers::session::{SESSION_GONE, end_session};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;
use crate::serving::site::{served_as_of, site_name_of, website_of};
use crate::writing::escape::escape;

/// Where the page is.
pub const FORGET_ACCOUNT_PATH: &str = "/account/forget-account";

/// What forgetting is refused with for the site's last administrator.
const LAST_ADMINISTRATOR: &str = "ForgetAccount.LastAdministrator";

/// What forgetting is refused with when the link no longer forgets anything.
const NO_LONGER_WORKS: &str = "Link.NoLongerWorks";

/// What a reader is told when there is nothing to press.
struct Said {
    title: String,
    explanation: String,
    /// Where to go next, besides home: where, and the words.
    onwards: Option<(&'static str, String)>,
}

fn asking_for(speaking: &Speaking<'_>) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("forgetAccount.title"),
        action: FORGET_ACCOUNT_PATH.to_owned(),
        fields: Vec::new(),
        submit: say("forgetAccount.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: Some(say("forgetAccount.explanation")),
        problems: None,
        alternative: None,
    }
}

// The link travels in the form's own address, as it does on the other pages a link opens: it is
// not a secret the page is keeping from the reader who followed it.
fn confirming_for(speaking: &Speaking<'_>, carried: &str) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("forgetAccount.confirm.title"),
        action: format!("{FORGET_ACCOUNT_PATH}?link={carried}"),
        fields: Vec::new(),
        submit: say("forgetAccount.confirm.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: Some(say("forgetAccount.confirm.explanation")),
        problems: None,
        alternative: None,
    }
}

fn no_longer_works(speaking: &Speaking<'_>) -> Said {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Said {
        title: say("forgetAccount.noLongerWorks.title"),
        explanation: say("forgetAccount.noLongerWorks.explanation"),
        onwards: Some((FORGET_ACCOUNT_PATH, say("forgetAccount.askAgain"))),
    }
}

// No way onwards but home: asking again would be refused the same way, until somebody else is
// given the role.
fn last_administrator(speaking: &Speaking<'_>) -> Said {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Said {
        title: say("forgetAccount.lastAdministrator.title"),
        explanation: say("forgetAccount.lastAdministrator.explanation"),
        onwards: None,
    }
}

// The page with `body` in it, drawn in `frame`. Who the reader was is read as the request arrives,
// and a reader whose sessions this request ended, `signed_out`, is not signed in to anything any
// more. Somebody's own, every answer of it, so none is kept for anybody else.
fn page(
    pages: &PublicPages,
    extensions: &Extensions,
    title: &str,
    body: &str,
    frame: Frame,
    signed_out: bool,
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
            current_path: Some(FORGET_ACCOUNT_PATH),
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
            path: FORGET_ACCOUNT_PATH,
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

fn showing(pages: &PublicPages, extensions: &Extensions, dialog: &Dialog) -> Response {
    page(
        pages,
        extensions,
        &dialog.title,
        &render_dialog(dialog),
        Frame::Bare,
        false,
    )
}

fn telling(
    pages: &PublicPages,
    extensions: &Extensions,
    said: &Said,
    signed_out: bool,
) -> Response {
    let home = speaking_of(extensions).say(
        "forgetAccount.home",
        &HashMap::from([("siteName", site_name_of(extensions))]),
    );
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
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>{onwards}
          <p><a href="/">{}</a></p>"#,
        escape(&said.title),
        escape(&said.explanation),
        escape(&home),
    );
    page(
        pages,
        extensions,
        &said.title,
        &body,
        Frame::Panel,
        signed_out,
    )
}

/// The router given, with the page on it: asked for, and confirmed.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_forget_account_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        FORGET_ACCOUNT_PATH,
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
    let speaking = speaking_of(extensions);
    let Some(carried) = carried_in(&asked.uri) else {
        return Ok(showing(pages, extensions, &asking_for(&speaking)));
    };
    let worth = mediator
        .query(WhatAForgettingLinkIsWorth {
            link: link_followed(&asked.uri),
            reader: reader.value().to_owned(),
            followed_at: requested_at.moment(),
        })
        .await
        .map_err(Failed)?;
    Ok(match worth {
        ForgettingLinkWorth::Works => {
            showing(pages, extensions, &confirming_for(&speaking, carried))
        }
        ForgettingLinkWorth::LastAdministrator => {
            telling(pages, extensions, &last_administrator(&speaking), false)
        }
        ForgettingLinkWorth::NoLongerWorks => {
            telling(pages, extensions, &no_longer_works(&speaking), false)
        }
    })
}

async fn sent(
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
    let speaking = speaking_of(extensions);
    let say = |key: &str| speaking.say(key, &HashMap::new());
    if carried_in(&asked.uri).is_none() {
        mediator
            .send(AskToForgetAccount::new(
                reader.value(),
                speaking.language.tag,
                served_as_of(extensions).host(),
                requested_at.moment(),
            ))
            .await
            .map_err(Failed)?;
        let said = Said {
            title: say("forgetAccount.sent.title"),
            explanation: say("forgetAccount.sent.explanation"),
            onwards: None,
        };
        return Ok(telling(pages, extensions, &said, false));
    }

    let forgetting = mediator
        .send(ForgetAccount::new(
            link_followed(&asked.uri),
            reader.value(),
            requested_at.moment(),
        ))
        .await;
    let forgotten = match forgetting {
        Ok(forgotten) => forgotten,
        Err(failure) => {
            return match failure.downcast_ref::<Refused>().map(Refused::code) {
                Some(LAST_ADMINISTRATOR) => Ok(telling(
                    pages,
                    extensions,
                    &last_administrator(&speaking),
                    false,
                )),
                Some(NO_LONGER_WORKS) => Ok(telling(
                    pages,
                    extensions,
                    &no_longer_works(&speaking),
                    false,
                )),
                _ => Err(Failed(failure)),
            };
        }
    };
    signed_out(pages, &asked, &speaking, &forgotten).await
}

// Every session the account has, on every device, including this one: nobody can sign in to it
// again, and a browser still holding a session for it should not look as though it were.
async fn signed_out(
    pages: &PublicPages,
    asked: &Parts,
    speaking: &Speaking<'_>,
    forgotten: &croquetscores_domain::accounts::account::AccountId,
) -> Result<Response, Failed> {
    let sessions = pages.signing_in.sessions.as_ref();
    pages
        .signing_in
        .transactions
        .in_transaction(Box::pin(async {
            sessions.end_every_one_for(forgotten).await?;
            end_session(sessions, &asked.headers).await
        }))
        .await?;
    let say = |key: &str| speaking.say(key, &HashMap::new());
    let said = Said {
        title: say("forgetAccount.forgotten.title"),
        explanation: say("forgetAccount.forgotten.explanation"),
        onwards: None,
    };
    let mut told = telling(pages, &asked.extensions, &said, true);
    told.headers_mut()
        .append(SET_COOKIE, HeaderValue::from_static(SESSION_GONE));
    Ok(told)
}
