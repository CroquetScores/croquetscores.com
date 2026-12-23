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

use std::collections::{HashMap, HashSet};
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
use croquetscores_application::operations::accounts::api_keys_of_account::{
    ApiKeyShown, ApiKeysOfAccount,
};
use croquetscores_application::operations::accounts::create_api_key::CreateApiKey;
use croquetscores_application::operations::accounts::revoke_api_key::RevokeApiKey;
use croquetscores_application::operations::tournaments::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::tournaments_in_year::TournamentsInYear;
use croquetscores_application::operations::tournaments::tournaments_named::{
    TournamentNamed, TournamentsNamed,
};
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use serde_json::json;

use crate::errors::Failed;
use crate::languages::language::{Speaking, speaking_of};
use crate::page::dialog::{
    Dialog, Elsewhere, Field, Kind, Modal, OnlyWhen, SelectOption, render_dialog,
    render_modal_dialog,
};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::{Frame, Shell, encoded_component, render};
use crate::page::theme::theme_of;
use crate::public::profile::{account_forgotten, to_sign_in};
use crate::public::{PublicPages, given_once};
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::site::{site_name_of, website_of};
use crate::writing::escape::escape;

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

fn said(speaking: &Speaking<'_>, key: &str) -> String {
    speaking.say(key, &HashMap::new())
}

// A tournament as a key's row names it: its year tells those of one name apart.
fn tournament_words(each: &TournamentNamed) -> String {
    format!("{} ({})", each.name, each.year)
}

fn field(name: &str, label: String, kind: Kind, only_when: Option<OnlyWhen>) -> Field {
    Field {
        name: name.to_owned(),
        label,
        kind,
        autocomplete: "off".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when,
    }
}

// What a key is limited to is said in four steps, each narrowing the last: all tournaments or one,
// and of one its year, its sport and then its name. The name is finished from the tournaments the
// site has for that year and sport, asked of it as the reader types (`suggesting`), and has to be
// the name of one when the key is made: it is how a reader finds a tournament among many, and not
// an id they would never know.
fn limit_fields(speaking: &Speaking<'_>, typed: &Typed, years: &[i32]) -> Vec<Field> {
    // Where the site has no tournament there is nothing to limit a key to, and a choice of all or
    // one, where there is only all, is a question with one answer.
    let Some(newest) = years.first() else {
        return Vec::new();
    };
    let only_when = || {
        Some(OnlyWhen {
            field: "limit".to_owned(),
            value: "one".to_owned(),
        })
    };
    let option = |value: &str, label: String| SelectOption {
        value: value.to_owned(),
        label,
    };
    vec![
        field(
            "limit",
            said(speaking, "apiKeys.new.limit"),
            Kind::Radio {
                options: vec![
                    option("all", said(speaking, "apiKeys.new.limitAll")),
                    option("one", said(speaking, "apiKeys.new.limitOne")),
                ],
                value: Some(
                    typed
                        .get("limit")
                        .cloned()
                        .unwrap_or_else(|| "all".to_owned()),
                ),
            },
            None,
        ),
        field(
            "year",
            said(speaking, "apiKeys.new.year"),
            Kind::Select {
                options: years
                    .iter()
                    .map(|year| option(&year.to_string(), year.to_string()))
                    .collect(),
                // The newest year is what is chosen at first, as the first sport is.
                value: Some(
                    typed
                        .get("year")
                        .cloned()
                        .unwrap_or_else(|| newest.to_string()),
                ),
            },
            only_when(),
        ),
        field(
            "sport",
            said(speaking, "apiKeys.new.sport"),
            Kind::Select {
                options: Sport::ALL
                    .iter()
                    .map(|sport| {
                        let words = format!("sport.{}", sport.code());
                        let label = if speaking.knows(&words) {
                            said(speaking, &words)
                        } else {
                            sport.code().to_owned()
                        };
                        option(sport.code(), label)
                    })
                    .collect(),
                value: typed
                    .get("sport")
                    .cloned()
                    .or_else(|| Sport::ALL.first().map(|sport| sport.code().to_owned())),
            },
            only_when(),
        ),
        field(
            "tournamentName",
            said(speaking, "apiKeys.new.tournamentName"),
            Kind::Text {
                value: typed.get("tournamentName").cloned(),
                // Empty where the page is drawn: the script fills it from the site as the reader
                // types.
                suggestions: Some(Vec::new()),
            },
            only_when(),
        ),
    ]
}

// Over the list, the form says so, so that a refusal is answered over the list again and not by a
// page of its own that the reader never asked for.
fn form_for(speaking: &Speaking<'_>, typed: &Typed, over_list: bool, years: &[i32]) -> Dialog {
    let mut fields = vec![
        field(
            "label",
            said(speaking, "apiKeys.new.label"),
            Kind::Text {
                value: typed.get("label").cloned(),
                suggestions: None,
            },
            None,
        ),
        field(
            "write",
            said(speaking, "apiKeys.new.write"),
            Kind::Checkbox {
                checked: typed.contains_key("write"),
                link: None,
            },
            None,
        ),
    ];
    // The three that say which tournament are shown only where one is chosen.
    fields.extend(limit_fields(speaking, typed, years));
    Dialog {
        title: said(speaking, "apiKeys.new.title"),
        action: ADD_API_KEY_PATH.to_owned(),
        fields,
        submit: said(speaking, "apiKeys.new.submit"),
        elsewhere: Vec::new(),
        hidden: if over_list {
            vec![("over".to_owned(), "list".to_owned())]
        } else {
            Vec::new()
        },
        notice: None,
        problems: None,
        alternative: None,
    }
}

fn revoke_url(key: &ApiKeyShown) -> String {
    format!("{REVOKE_API_KEY_PATH}?keyId={}", encoded_component(&key.id))
}

// One key as its owner sees it: a trash can that asks to revoke it, then what it is called, what
// it may do and when it was made. Never the key, which the list does not have. The trash can is a
// link to the page that asks, which the page's script turns into the dialog over the list. It is
// drawn here rather than fetched, and hidden from anyone reading the page aloud, since the link
// says in words what it is for.
fn key_shown(
    speaking: &Speaking<'_>,
    key: &ApiKeyShown,
    at: usize,
    named: &[TournamentNamed],
) -> String {
    // A key limited to a tournament says so, by name, and as one tournament where the tournament
    // has gone, which is all that is known of it.
    let limit = key
        .tournament
        .as_ref()
        .map_or_else(String::new, |tournament| {
            let words = named
                .iter()
                .find(|each| &each.id == tournament)
                .map_or_else(
                    || said(speaking, "apiKeys.limitedToOne"),
                    |found| {
                        let name = tournament_words(found);
                        speaking.say(
                            "apiKeys.limitedTo",
                            &HashMap::from([("name", name.as_str())]),
                        )
                    },
                );
            format!(
                "\n              <span class=\"api-key-limit\">{}</span>",
                escape(&words)
            )
        });
    let revoke = escape(&said(speaking, "apiKeys.revoke"));
    let scope = if key.may_write {
        "apiKeys.mayReadAndWrite"
    } else {
        "apiKeys.mayRead"
    };
    let day: String = key.made_at.chars().take(10).collect();
    format!(
        r#"            <li class="api-key" id="api-key-{}">
              <a class="api-key-revoke" href="{}" data-key="{}" aria-label="{revoke}" title="{revoke}"><svg class="icon icon-trash-can" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="{TRASH_CAN_PATH}" /></svg></a>
              <span class="api-key-label">{}</span>
              <span class="api-key-scope">{}</span>{limit}
              <span class="api-key-made">{} <time datetime="{}">{}</time></span>
            </li>"#,
        at + 1,
        escape(&revoke_url(key)),
        escape(&key.id),
        escape(&key.label),
        escape(&said(speaking, scope)),
        escape(&said(speaking, "apiKeys.made")),
        escape(&key.made_at),
        escape(&day),
    )
}

// What the reader is asked before a key is revoked, in words a page and the dialog share.
fn revoke_question(speaking: &Speaking<'_>, label: &str) -> String {
    speaking.say(
        "apiKeys.revoke.question",
        &HashMap::from([("label", label)]),
    )
}

// The label's place in the question is marked, so that the dialog can have the key's label
// written into it by the script as it opens.
const LABEL_MARK: &str = "\u{0}";

fn revoke_dialog(speaking: &Speaking<'_>) -> String {
    let question = revoke_question(speaking, LABEL_MARK);
    let (before, after) = question.split_once(LABEL_MARK).unwrap_or((&question, ""));
    format!(
        r#"
        <dialog class="modal-dialog dialog" id="api-key-revoke-dialog" aria-labelledby="api-key-revoke-dialog-title">
          <h2 class="dialog-title" id="api-key-revoke-dialog-title">{}</h2>
          <form class="dialog-form" method="post" action="{REVOKE_API_KEY_PATH}">
            <div class="dialog-content stack">
              <p>{}<strong class="api-key-revoking"></strong>{}</p>
            </div>
            <div class="dialog-buttons">
              <button class="button button-submit" type="submit">{}</button>
              <button class="button dialog-cancel" type="button">{}</button>
            </div>
            <input type="hidden" name="keyId" value="">
          </form>
        </dialog>"#,
        escape(&said(speaking, "apiKeys.revoke.title")),
        escape(before),
        escape(after),
        escape(&said(speaking, "apiKeys.revoke.confirm")),
        escape(&said(speaking, "admin.modal.cancel")),
    )
}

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

// What scripting adds to the list. The copy button is there only where scripting is, since it does
// nothing without; where the clipboard refuses, the key is selected so that the reader's own copy
// finishes it. The two dialogs are laid over the list where there is a <dialog> to lay; where there
// is not, the links they replace lead to pages that ask the same. Focus goes back to whatever
// opened one when it closes. The same on every page, so that the policy for what a page may run
// can name it by its hash (requests/security_headers.rs): the words, and whether there is a key to copy and
// names to suggest, are given beside it, on its element.
pub(crate) const LIST_SCRIPT: &str = concat!(
    r#"
            (function () {
              // What differs from page to page and reader to reader is given beside the script, on
              // its element, so that the script is the same on every page and the policy can name it.
              var given = document.currentScript.dataset;
              var times = document.querySelectorAll("time[datetime]");
              for (var each = 0; each < times.length; each += 1) {
                var moment = new Date(times[each].getAttribute("datetime"));
                if (!isNaN(moment.getTime())) {
                  times[each].textContent = moment.toLocaleDateString();
                }
              }
              if (given.copy !== undefined) {
              var button = document.getElementById("api-key-copy");
              var key = document.getElementById("api-key-new");
              if (button && key) {
                button.hidden = false;
                var said = function (words) {
                  button.textContent = words;
                  window.setTimeout(function () {
                    button.textContent = given.copy;
                  }, 2000);
                };
                var select = function () {
                  var range = document.createRange();
                  range.selectNodeContents(key);
                  var selection = window.getSelection();
                  selection.removeAllRanges();
                  selection.addRange(range);
                  said(given.copyManually);
                };
                button.addEventListener("click", function () {
                  if (!navigator.clipboard || !navigator.clipboard.writeText) {
                    select();
                    return;
                  }
                  navigator.clipboard.writeText(key.textContent).then(
                    function () {
                      said(given.copied);
                    },
                    select,
                  );
                });
              }
              }
              var adding = document.getElementById("api-key-dialog");
              var revoking = document.getElementById("api-key-revoke-dialog");
              var opener;
              var wire = function (dialog) {
                dialog.querySelector(".dialog-cancel").addEventListener("click", function () {
                  dialog.close();
                });
                dialog.addEventListener("close", function () {
                  if (opener) opener.focus();
                });
              };
              if (given.suggest !== undefined) {"#,
    suggesting!("#api-key-dialog"),
    r#"
              }
              if (adding && typeof adding.showModal === "function") {
                wire(adding);
                document.getElementById("api-keys-add").addEventListener("click", function (event) {
                  event.preventDefault();
                  opener = event.currentTarget;
                  adding.showModal();
                });
                if (adding.hasAttribute("data-reopen")) adding.showModal();
              }
              if (revoking && typeof revoking.showModal === "function") {
                wire(revoking);
                document.addEventListener("click", function (event) {
                  var trash = event.target.closest && event.target.closest(".api-key-revoke");
                  if (!trash) return;
                  event.preventDefault();
                  opener = trash;
                  revoking.querySelector('input[name="keyId"]').value = trash.getAttribute("data-key");
                  revoking.querySelector(".api-key-revoking").textContent =
                    trash.closest(".api-key").querySelector(".api-key-label").textContent;
                  revoking.showModal();
                });
              }
            })();
          "#
);

// The script of the list, with what it is to do on this page given on its element.
fn scripting(speaking: &Speaking<'_>, has_new_key: bool, has_limit: bool) -> String {
    let copying = if has_new_key {
        format!(
            r#" data-copy="{}" data-copy-manually="{}" data-copied="{}""#,
            escape(&said(speaking, "apiKeys.copy")),
            escape(&said(speaking, "apiKeys.copyManually")),
            escape(&said(speaking, "apiKeys.copied")),
        )
    } else {
        String::new()
    };
    let names = if has_limit {
        " data-suggest".to_owned()
    } else {
        String::new()
    };
    format!(
        r"
          <script{copying}{names}>{LIST_SCRIPT}</script>"
    )
}

// `body` under `title` at `path`, drawn in `frame` for a reader signed in, which is the only reader
// the pages are drawn for, and answered with `status`. Somebody's own, and where a key is shown,
// shown once: kept for nobody, and not for this reader again.
fn send(
    pages: &PublicPages,
    extensions: &Extensions,
    title: &str,
    path: &str,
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
            current_path: Some(path),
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
            path,
            frame,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    (
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

// The years the website the reader is on has tournaments in, the newest first, which are the years
// a key can be limited to a tournament of.
async fn years_of(mediator: &Mediator, extensions: &Extensions) -> Result<Vec<i32>, Failed> {
    mediator
        .query(TournamentYears {
            website: website_of(extensions).host().to_owned(),
            sport: None,
        })
        .await
        .map_err(Failed)
}

// The tournaments of a year and a sport on the website the reader is on. Asked of a year that is
// none, or a sport that is none, as anything typed may be, it answers none. So does a sport the
// website does not offer, which the form offers all the same, since every sport is offered on
// every site: the website has no tournament of it, and asking would be refused rather than
// answered. A year is read as a number in decimal, with the spaces around it ignored.
async fn tournaments_in(
    mediator: &Mediator,
    extensions: &Extensions,
    year: Option<&str>,
    sport: Option<&str>,
) -> Result<Vec<TournamentOfWebsite>, Failed> {
    let asked = year.and_then(|year| year.trim().parse::<f64>().ok());
    let Some(asked) = asked.filter(|asked| {
        asked.is_finite() && asked.fract() == 0.0 && (EARLIEST_YEAR..=LATEST_YEAR).contains(asked)
    }) else {
        return Ok(Vec::new());
    };
    let website = website_of(extensions);
    let Some(sport) = sport.filter(|sport| {
        sports_offered(website.site())
            .iter()
            .any(|each| each.code() == *sport)
    }) else {
        return Ok(Vec::new());
    };
    mediator
        .query(TournamentsInYear {
            website: website.host().to_owned(),
            year: asked,
            chose: FilterChosen {
                sport: Some(sport.to_owned()),
                ..FilterChosen::default()
            },
            month: None,
        })
        .await
        .map_err(Failed)
}

// The tournament the form says, where it says one, found by the year, the sport and the name as
// typed, which is compared as a reader would, without regard to capitals or the spaces around it.
// Where two have the one name, the one that starts first is the one meant.
async fn tournament_said(
    mediator: &Mediator,
    extensions: &Extensions,
    typed: &Typed,
) -> Result<Option<TournamentOfWebsite>, Failed> {
    let name = typed
        .get("tournamentName")
        .map_or_default(|name| name.trim().to_lowercase());
    if name.is_empty() {
        return Ok(None);
    }
    let found = tournaments_in(
        mediator,
        extensions,
        typed.get("year").map(String::as_str),
        typed.get("sport").map(String::as_str),
    )
    .await?;
    Ok(found
        .into_iter()
        .find(|each| each.name.trim().to_lowercase() == name))
}

// The keys of `account` that have not been revoked. A key revoked is not shown: it is as good as
// gone to its owner, who can do nothing more with it.
async fn keys_of(mediator: &Mediator, account: &str) -> Result<Vec<ApiKeyShown>, Failed> {
    Ok(mediator
        .query(ApiKeysOfAccount {
            account: account.to_owned(),
        })
        .await
        .map_err(Failed)?
        .into_iter()
        .filter(|key| !key.revoked)
        .collect())
}

/// What the list is shown with besides the keys.
#[derive(Default)]
struct Shown {
    /// The key just made, to be shown once.
    made: Option<String>,
    /// The dialog to add a key, as it is to be, and with it, that it is open.
    adding: Option<Dialog>,
}

async fn show_keys(
    pages: &PublicPages,
    mediator: &Mediator,
    extensions: &Extensions,
    account: &str,
    shown: Shown,
    status: StatusCode,
) -> Result<Response, Failed> {
    let speaking = speaking_of(extensions);
    let keys = keys_of(mediator, account).await?;
    let years = years_of(mediator, extensions).await?;
    // What the keys name, by name, for their rows.
    let named = mediator
        .query(TournamentsNamed {
            tournaments: keys
                .iter()
                .filter_map(|key| key.tournament.clone())
                .collect(),
        })
        .await
        .map_err(Failed)?;
    let new_key = shown.made.as_ref().map_or_else(String::new, |made| {
        format!(
            r#"
          <section class="api-key-new" aria-labelledby="api-key-new-title">
            <p><strong id="api-key-new-title">{}</strong></p>
            <p><code id="api-key-new">{}</code> <button type="button" id="api-key-copy" class="button button-submit api-key-copy" hidden>{}</button></p>
          </section>"#,
            escape(&said(&speaking, "apiKeys.shown")),
            escape(made),
            escape(&said(&speaking, "apiKeys.copy")),
        )
    });
    let list = if keys.is_empty() {
        format!(
            r#"          <p id="api-keys-none">{}</p>"#,
            escape(&said(&speaking, "apiKeys.none"))
        )
    } else {
        format!(
            "          <ul class=\"api-keys\" id=\"api-keys\">\n{}\n          </ul>",
            keys.iter()
                .enumerate()
                .map(|(at, key)| key_shown(&speaking, key, at, &named))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let reopen = shown.adding.is_some();
    let adding = shown
        .adding
        .unwrap_or_else(|| form_for(&speaking, &Typed::new(), true, &years));
    let modal = render_modal_dialog(
        &adding,
        &Modal {
            id: "api-key-dialog".to_owned(),
            cancel: said(&speaking, "admin.modal.cancel"),
            reopen,
        },
    );
    let revoking = if keys.is_empty() {
        String::new()
    } else {
        revoke_dialog(&speaking)
    };
    let title = said(&speaking, "apiKeys.title");
    let body = format!(
        r#"          <div class="api-keys-page">
          <h1>{}</h1>
          <p>{}</p>{new_key}
          <p class="api-keys-add"><a class="button" id="api-keys-add" href="{ADD_API_KEY_PATH}">{}</a></p>
{list}
          </div>
{modal}{revoking}{}"#,
        escape(&title),
        escape(&said(&speaking, "apiKeys.intro")),
        escape(&said(&speaking, "apiKeys.add")),
        scripting(&speaking, shown.made.is_some(), !years.is_empty()),
    );
    Ok(send(
        pages,
        extensions,
        &title,
        API_KEYS_PATH,
        &body,
        Frame::Panel,
        status,
    ))
}

// What suggests the names on the page of its own. The same on every page, so that the policy for
// what a page may run can name it by its hash (requests/security_headers.rs).
pub(crate) const DIALOG_SCRIPT: &str = concat!(
    r#"
          (function () {"#,
    suggesting!("section.dialog"),
    r#"
          })();
        "#
);

// The form to add a key on a page of its own, where there is no scripting to lay it over the list.
fn show_dialog(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    has_limit: bool,
    status: StatusCode,
) -> Response {
    let names = if has_limit {
        format!(
            r"
        <script>{DIALOG_SCRIPT}</script>"
        )
    } else {
        String::new()
    };
    let body = format!("{}{names}", render_dialog(dialog));
    send(
        pages,
        extensions,
        &dialog.title,
        ADD_API_KEY_PATH,
        &body,
        Frame::Bare,
        status,
    )
}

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
