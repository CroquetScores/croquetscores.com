//! Where a reader signed in sees the keys an app acts for them with, in place of their password,
//! and revokes one. The page lists the keys they have made that have not been revoked, with a
//! trash can before each, and a button to add another.
//!
//! Adding one is a dialog over the list, asking for a label and whether the app may also write.
//! When the key is made the dialog is gone: the answer is the list again, with the new key above
//! it. So is revoking one, which the dialog asks about first, since it cannot be undone. Where
//! there is no scripting to lay a dialog over the list, the button and the trash can lead to pages
//! that ask the same, at `/account/api-keys/new` and `/account/api-keys/revoke`.
//!
//! A key is shown once, in the answer to the form that made it, and never again: the page that
//! shows it is not kept and is not a redirect, since a page reached by redirect could be reached
//! again, and the key is kept nowhere to show a second time. A reader who did not write it down
//! makes another. With scripting a button beside it copies it.
//!
//! A key's date is written in the reader's own region where there is scripting, since the server
//! does not know it, and as year, month and day without.
//!
//! A reader who is not signed in is sent to sign in and brought back, as they are from the
//! profile.

use std::collections::HashSet;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::accounts::api_keys::create_api_key::CreateApiKey;
use croquetscores_application::operations::accounts::api_keys::revoke_api_key::RevokeApiKey;
use croquetscores_domain::refused::Refused;
use serde_json::json;

use crate::languages::page_words::speaking_of;
use crate::page::dialog::{Dialog, Elsewhere, render_dialog};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::Frame;
use crate::public::accounts::profile::{account_forgotten, to_sign_in};
use crate::public::{PublicPages, given_once};
use crate::readers::reader::reader_of;
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;
use asked::{keys_of, tournament_said, tournaments_in, years_of};
use drawn::revoke_question;
use form::{form_for, said};
use shown::{Shown, send, show_dialog, show_keys};

/// Where the page is.
pub const API_KEYS_PATH: &str = "/account/api-keys";
/// Where a key is added without scripting, and where the form that adds one posts.
pub const ADD_API_KEY_PATH: &str = "/account/api-keys/new";
/// Where a key is revoked without scripting, and where the question that revokes one posts.
pub const REVOKE_API_KEY_PATH: &str = "/account/api-keys/revoke";
// A macro as well as a constant, so that the scripts can be written with it (`suggesting!`).
macro_rules! tournament_names_path {
    () => {
        "/account/api-keys/tournaments"
    };
}

/// Where the script asks what tournaments the site has, as the name is typed.
pub const TOURNAMENT_NAMES_PATH: &str = tournament_names_path!();

// The name is finished from the tournaments the site has for the year and sport chosen, asked of
// the site as the reader types and whenever either is changed, and the answer replaces the
// browser's list. Asked for the dialog found by `inside`, which is the one over the list or the
// page of its own. Without scripting nothing asks, the list stays empty, and the name is checked
// only when the key is made. What is typed is held back a moment, so that a word is asked once and
// not at every letter, and an answer that arrives after a later question was asked is not drawn
// over it. Written without arrow functions, const or template strings, like the other scripts on
// the page, for the older tablets the site is still read on.
macro_rules! suggesting {
    ($inside:literal) => {
        concat!(
            r#"
              var asking = document.querySelector('"#,
            $inside,
            r#"');
              if (asking && window.fetch) {
                var yearList = asking.querySelector('select[name="year"]');
                var sportList = asking.querySelector('select[name="sport"]');
                var nameBox = asking.querySelector('input[name="tournamentName"]');
                var names = asking.querySelector("datalist");
                if (yearList && sportList && nameBox && names) {
                  var latest = 0;
                  var waiting;
                  var suggest = function () {
                    latest += 1;
                    var mine = latest;
                    var address = ""#,
            tournament_names_path!(),
            r#"?year=" + encodeURIComponent(yearList.value) +
                      "&sport=" + encodeURIComponent(sportList.value) +
                      "&typed=" + encodeURIComponent(nameBox.value);
                    fetch(address, { headers: { accept: "application/json" }, credentials: "same-origin" })
                      .then(function (response) { return response.ok ? response.json() : { names: [] }; })
                      .then(function (answer) {
                        if (mine !== latest) return;
                        names.textContent = "";
                        for (var at = 0; at < answer.names.length; at += 1) {
                          var option = document.createElement("option");
                          option.value = answer.names[at];
                          names.appendChild(option);
                        }
                      })
                      .catch(function () {});
                  };
                  nameBox.addEventListener("input", function () {
                    window.clearTimeout(waiting);
                    waiting = window.setTimeout(suggest, 150);
                  });
                  nameBox.addEventListener("focus", suggest);
                  yearList.addEventListener("change", suggest);
                  sportList.addEventListener("change", suggest);
                  suggest();
                }
              }"#
        )
    };
}

// What the pages draw, script and ask, each in a module of its own, beside the routes here.
mod asked;
mod drawn;
mod form;
mod scripts;
mod shown;

pub(crate) use scripts::{DIALOG_SCRIPT, LIST_SCRIPT};

// The trash can's path.
const TRASH_CAN_PATH: &str =
    "M6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12ZM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4Z";

// The most names the site suggests at once: a year has some hundreds, and no reader looks through
// more than a few.
const NAMES_SUGGESTED: usize = 20;

// The years a tournament can start in, as `TournamentsInYear` asks of a year, so that one outside
// them is asked of nobody and answers none, as anything typed may be.
const EARLIEST_YEAR: f64 = 1000.0;
const LATEST_YEAR: f64 = 9999.0;

/// The router given, with the page on it, the pages that add and revoke a key without scripting,
/// and what the script asks the site's tournaments' names of.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_api_keys_page(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let listing = Arc::clone(pages);
    let opening = Arc::clone(pages);
    let adding = Arc::clone(pages);
    let asking = Arc::clone(pages);
    router
        .route(
            API_KEYS_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    listed(&listing, &mediator, request).await
                },
            ),
        )
        .route(
            ADD_API_KEY_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    add_opened(&opening, &mediator, request).await
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      request: Request| async move {
                    add(&adding, &mediator, requested_at, request).await
                },
            ),
        )
        .route(
            REVOKE_API_KEY_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    revoke_asked(&asking, &mediator, request).await
                },
            )
            .post(
                |State(mediator): State<Arc<Mediator>>,
                 requested_at: RequestedAt,
                 request: Request| async move {
                    revoke(&mediator, requested_at, request).await
                },
            ),
        )
        .route(
            TOURNAMENT_NAMES_PATH,
            get(
                |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                    names(&mediator, request).await
                },
            ),
        )
}

async fn listed(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let Some(account) = reader_of(&asked.extensions) else {
        return Ok(to_sign_in(&asked));
    };
    show_keys(
        pages,
        mediator,
        &asked.extensions,
        account.value(),
        Shown::default(),
        StatusCode::OK,
    )
    .await
}

async fn add_opened(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    if reader_of(extensions).is_none() {
        return Ok(to_sign_in(&asked));
    }
    let years = years_of(mediator, extensions).await?;
    let dialog = form_for(&speaking_of(extensions), &Typed::new(), false, &years);
    Ok(show_dialog(
        pages,
        extensions,
        &dialog,
        !years.is_empty(),
        StatusCode::OK,
    ))
}

// What the site has for a year and a sport, as the name is typed: the names that hold what was
// typed, each once, at most so many. Public, as the tournaments are, but asked only by a reader
// signed in to a page that asks.
async fn names(mediator: &Mediator, request: Request) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    if reader_of(&asked.extensions).is_none() {
        return Ok((
            StatusCode::UNAUTHORIZED,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            json!({ "names": [] }).to_string(),
        )
            .into_response());
    }
    let typed = given_once(&asked.uri, "typed").map_or_default(|typed| typed.trim().to_lowercase());
    let found = tournaments_in(
        mediator,
        &asked.extensions,
        given_once(&asked.uri, "year").as_deref(),
        given_once(&asked.uri, "sport").as_deref(),
    )
    .await?;
    let mut seen = HashSet::new();
    let names: Vec<String> = found
        .into_iter()
        .map(|each| each.name)
        .filter(|name| seen.insert(name.clone()))
        .filter(|name| name.to_lowercase().contains(&typed))
        .take(NAMES_SUGGESTED)
        .collect();
    Ok((
        [
            (CACHE_CONTROL, "no-store"),
            (VARY, "Cookie"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        json!({ "names": names }).to_string(),
    )
        .into_response())
}

async fn revoke_asked(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let wanted = given_once(&asked.uri, "keyId");
    let key = keys_of(mediator, account.value())
        .await?
        .into_iter()
        .find(|each| Some(&each.id) == wanted.as_ref());
    // Not one of this reader's, or already revoked: nothing to ask about, and nothing said of
    // whose it is.
    let Some(key) = key else {
        return Ok(back_to_the_list());
    };
    let speaking = speaking_of(extensions);
    let title = said(&speaking, "apiKeys.revoke.title");
    let question = render_dialog(&Dialog {
        title: title.clone(),
        action: REVOKE_API_KEY_PATH.to_owned(),
        fields: Vec::new(),
        submit: said(&speaking, "apiKeys.revoke.confirm"),
        elsewhere: vec![Elsewhere {
            label: said(&speaking, "admin.modal.cancel"),
            href: API_KEYS_PATH.to_owned(),
        }],
        hidden: vec![("keyId".to_owned(), key.id.clone())],
        notice: Some(revoke_question(&speaking, &key.label)),
        problems: None,
        alternative: None,
    });
    Ok(send(
        pages,
        extensions,
        &title,
        REVOKE_API_KEY_PATH,
        &question,
        Frame::Bare,
        StatusCode::OK,
    ))
}

fn back_to_the_list() -> Response {
    (StatusCode::SEE_OTHER, [(LOCATION, API_KEYS_PATH)]).into_response()
}

async fn add(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let Some(account) = reader_of(&asked.extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    adding(
        pages,
        mediator,
        requested_at,
        &asked,
        account.value(),
        &typed,
    )
    .await
}

async fn adding(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    asked: &Parts,
    account: &str,
    typed: &Typed,
) -> Result<Response, Failed> {
    let extensions = &asked.extensions;
    let speaking = speaking_of(extensions);
    let over_list = typed.get("over").map(String::as_str) == Some("list");
    let years = years_of(mediator, extensions).await?;
    let refusing = async |broken: &[BrokenRule]| -> Result<Response, Failed> {
        let refused = refused_form(
            &form_for(&speaking, typed, over_list, &years),
            typed,
            broken,
            &speaking,
        );
        if over_list {
            show_keys(
                pages,
                mediator,
                extensions,
                account,
                Shown {
                    made: None,
                    adding: Some(refused),
                },
                StatusCode::UNPROCESSABLE_ENTITY,
            )
            .await
        } else {
            Ok(show_dialog(
                pages,
                extensions,
                &refused,
                !years.is_empty(),
                StatusCode::UNPROCESSABLE_ENTITY,
            ))
        }
    };
    // One tournament is meant where the form says so, and has to exist for the year and sport
    // chosen: a key limited to a tournament made up would open nothing, and a reader who mistyped
    // would not know.
    let limiting = typed.get("limit").map(String::as_str) == Some("one");
    let limited = if limiting {
        tournament_said(mediator, extensions, typed).await?
    } else {
        None
    };
    if limiting && limited.is_none() {
        return refusing(&[BrokenRule {
            code: "ApiKeyTournament.NotFound",
            fields: vec!["tournamentName".into()],
        }])
        .await;
    }
    let scope = if typed.contains_key("write") {
        "read-and-write"
    } else {
        "read"
    };
    let made = mediator
        .send(CreateApiKey::new(
            account,
            typed.get("label").cloned().unwrap_or_default(),
            scope,
            limited.as_ref().map(|tournament| tournament.id.as_str()),
            requested_at.moment(),
        ))
        .await;
    let made = match made {
        Ok(made) => made,
        // Forgetting an account ends its sessions afterwards, not with it, so a form sent in
        // between comes from a reader signed in to nothing.
        Err(failure) if account_forgotten(&failure) => return Ok(to_sign_in(asked)),
        Err(failure) => {
            let Some(broken) = broken_by(&failure) else {
                return Err(Failed(failure));
            };
            return refusing(broken).await;
        }
    };
    // The dialog is gone, and the list is what is left, with the key above it.
    show_keys(
        pages,
        mediator,
        extensions,
        account,
        Shown {
            made: Some(made.key),
            adding: None,
        },
        StatusCode::OK,
    )
    .await
}

async fn revoke(
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let Some(account) = reader_of(&asked.extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let revoked = mediator
        .send(RevokeApiKey::new(
            account.value(),
            typed.get("keyId").cloned().unwrap_or_default(),
            requested_at.moment(),
        ))
        .await;
    if let Err(failure) = revoked {
        if account_forgotten(&failure) {
            return Ok(to_sign_in(&asked));
        }
        // A key that is not there, or not a key at all, is revoked as far as anybody can tell: the
        // list shows what there is, and says no more of which keys other accounts have.
        let not_there = broken_by(&failure).is_some()
            || failure.downcast_ref::<Refused>().map(Refused::code) == Some("Account.NoSuchApiKey");
        if !not_there {
            return Err(Failed(failure));
        }
    }
    Ok(back_to_the_list())
}
