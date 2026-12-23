//! A commentary's page (commentary.feature): its title as the heading of its content, its
//! writer's name beneath it, and its comments the first written first, each drawn from its
//! Markdown with how long ago it was written, and saying so where it has been edited. Its
//! writer, and only its writer, is offered a box beneath the last comment to write the next one
//! in, a way to edit each comment and to delete it, and a pencil beside the title that changes
//! it. Its sections are the tournament's, with Commentary marked.
//!
//! A comment written in the box is added, and the page shown again with the box empty; one refused
//! is said beneath the box with what was typed put back. Opening the page is reading the
//! commentary (read.rs). It needs no scripting: what its script adds, a comment added in place,
//! the comments asked for again every quarter of a minute, a modal dialog before deleting, and
//! Ctrl and Enter, is a quicker way to what can be done without it.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::{ACCEPT, CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::commentaries::add_comment::AddComment;
use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::{
    PublicComment, PublicCommentary, PublicCommentaryOfTournament, TournamentCommentaryToRead,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::form::typed_in;
use crate::page::layout::encoded_component;
use crate::public::PublicPages;
use crate::public::accounts::profile::account_forgotten;
use crate::public::accounts::sign_in::SIGN_IN_PATH;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::site_pages::read::{Reads, reads_of, with_read_kept};
use crate::public::tournaments::tournament_pages::{
    TournamentPage, ago, is_a_year, refused_as, tournament_page_drawn_at,
};
use crate::readers::reader::reader_of;
use crate::requests::body::{NOTE_BODY_LIMIT, said_in_up_to};
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::escape::{encode_uri, escape};
use crate::writing::markdown::comment_drawn;

/// The commentary's page, by the tournament's year, sport and name, and the commentary's slug.
pub(crate) const COMMENTARY_PATH: &str = "/{year}/{sport}/{slug}/commentaries/{commentary}";

/// The largest body adding or editing a comment takes, as a manager's note's is, since a comment
/// may be as long: 100,000 characters, counted as a reader counts them, where a form sends every
/// byte of a character outside ASCII as three. The comment's own rule is still what refuses one
/// too long.
pub(crate) const COMMENT_BODY_LIMIT: usize = NOTE_BODY_LIMIT;

// What answers a commentary's pages as ones that are not there.
const NOT_THERE: [&str; 2] = [
    "PublicCommentaryOfTournament.NoSuchTournament",
    "PublicCommentaryOfTournament.NoSuchCommentary",
];

// The pencil and the trash can, drawn here rather than fetched, so that they cost no request and
// take the colour of the link they are in. Hidden from anyone reading the page aloud, since each
// link says in words what it is for.
pub(crate) const PENCIL: &str = r#"<svg class="icon icon-pencil" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M3 17.25V21h3.75L17.8 9.94l-3.75-3.75L3 17.25Zm17.7-10.2a1 1 0 0 0 0-1.42l-2.33-2.33a1 1 0 0 0-1.42 0l-1.83 1.83 3.75 3.75 1.83-1.83Z" /></svg>"#;
const TRASH_CAN: &str = r#"<svg class="icon icon-trash-can" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12ZM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4Z" /></svg>"#;

/// What scripting adds to a commentary's pages, where there is scripting, which says what each
/// part is for: a comment written in the box added in place, Ctrl and Enter, or Command and Enter,
/// sending what is in a comment box, the comments asked for again every quarter of a minute while
/// the page can be seen, and the trash can asking in the modal dialog before deleting a comment.
pub(crate) const COMMENT_SCRIPT: &str = r#"
    <script>
      (function () {
        document.addEventListener("keydown", function (event) {
          var box = event.target;
          if (!box.classList || !box.classList.contains("comment-box")) return;
          if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey)) return;
          event.preventDefault();
          box.form.requestSubmit();
        });

        var live = document.querySelector("[data-refresh]");
        if (live && window.fetch) {
          // Which comments the page shows and when each was last edited, so
          // that they are drawn again only when one has been written, edited
          // or deleted, and what has the focus in them keeps it otherwise; and
          // how many have been added in place, so that an answer asked for
          // before one was is not drawn over it.
          var shownKey = live.getAttribute("data-key");
          var asking = false;
          var ask = function () {
            if (document.hidden || asking) return;
            asking = true;
            var since = window.commentsAddedInPlace || 0;
            fetch(live.getAttribute("data-refresh"), {
              headers: { accept: "application/json" },
              credentials: "same-origin",
            })
              .then(function (response) {
                return response.ok ? response.json() : null;
              })
              .then(function (answer) {
                if (!answer || (window.commentsAddedInPlace || 0) !== since) return;
                if (answer.key !== shownKey) {
                  shownKey = answer.key;
                  live.innerHTML = answer.comments;
                  return;
                }
                // Nothing written, edited or deleted: only how long ago each
                // was written, put in its place.
                live.querySelectorAll(".comment-ago").forEach(function (ago, at) {
                  if (answer.ago[at] !== undefined) ago.innerHTML = answer.ago[at];
                });
              })
              .catch(function () {})
              .then(function () {
                asking = false;
              });
          };
          setInterval(ask, 15000);
          window.askForComments = ask;
          document.addEventListener("visibilitychange", function () {
            if (!document.hidden) ask();
          });
        }

        var adding = document.querySelector(".comment-form-add");
        if (adding && window.fetch) {
          var box = adding.querySelector(".comment-box");
          var button = adding.querySelector("button[type=submit]");
          var say = function (messages) {
            var beneath = document.getElementById("comment-text-message");
            if (messages.length === 0) {
              if (beneath) beneath.remove();
              box.removeAttribute("aria-describedby");
              box.removeAttribute("aria-invalid");
              return;
            }
            if (!beneath) {
              beneath = document.createElement("p");
              beneath.className = "field-message";
              beneath.id = "comment-text-message";
              box.insertAdjacentElement("afterend", beneath);
            }
            beneath.replaceChildren.apply(beneath, messages.map(function (text) {
              var line = document.createElement("span");
              line.textContent = text;
              return line;
            }));
            box.setAttribute("aria-describedby", beneath.id);
            box.setAttribute("aria-invalid", "true");
          };
          // The button at the bottom of the window, with what was just added,
          // or what is wrong with it, above it, and the box ready for the next.
          var settle = function () {
            box.focus({ preventScroll: true });
            button.scrollIntoView({ block: "end", behavior: "instant" });
          };
          adding.addEventListener("submit", function (event) {
            event.preventDefault();
            if (button.disabled) return;
            button.disabled = true;
            fetch(adding.action, {
              method: "POST",
              headers: { accept: "application/json" },
              body: new URLSearchParams(new FormData(adding)),
              credentials: "same-origin",
            })
              .then(function (response) {
                // Sent elsewhere, as a writer signed out since is sent to sign
                // in: the page goes there, and the comment is not sent again.
                if (response.redirected) {
                  window.location.assign(response.url);
                  return;
                }
                var json = (response.headers.get("content-type") || "").indexOf("application/json") === 0;
                if (!json || (response.status !== 200 && response.status !== 422)) throw new Error("not answered");
                return response.json().then(function (answer) {
                  if (response.status === 422) {
                    say(answer.messages);
                    return settle();
                  }
                  window.commentsAddedInPlace = (window.commentsAddedInPlace || 0) + 1;
                  var list = document.querySelector("main .comments");
                  if (!list) {
                    list = document.createElement("ol");
                    list.className = "comments";
                    document.querySelector("main .comments-none").replaceWith(list);
                  }
                  // Shown already where the comments asked for again came
                  // back first, and with it, and not shown a second time.
                  if (!list.querySelector('[data-comment="' + answer.id + '"]')) {
                    list.insertAdjacentHTML("beforeend", answer.comment);
                  }
                  box.value = "";
                  say([]);
                  settle();
                  // Asked for again, so that the page knows the comments it
                  // now shows, and a comment it could not draw is drawn.
                  if (window.askForComments) window.askForComments();
                });
              })
              // Not sent, or sent and not answered, and so perhaps kept: never
              // sent again by the page, which could keep it twice.
              .catch(function () {
                say([adding.getAttribute("data-not-sent")]);
                settle();
              })
              .then(function () {
                button.disabled = false;
              });
          });
        }

        var dialog = document.getElementById("delete-dialog");
        if (!dialog || typeof dialog.showModal !== "function") return;
        var shown = dialog.querySelector(".delete-comment");
        var form = dialog.querySelector("form");
        var opener;
        document.addEventListener("click", function (event) {
          var trash = event.target.closest && event.target.closest(".comment-delete");
          if (!trash) return;
          event.preventDefault();
          opener = trash;
          // The comment as the page already draws it, so the dialog shows
          // what the reader saw, and nothing new is drawn from it.
          var drawn = trash.closest(".comment").querySelector(".comment-text");
          shown.replaceChildren.apply(shown, Array.prototype.map.call(drawn.childNodes, function (node) { return node.cloneNode(true); }));
          // The page that asks is the address a delete is sent to as well.
          form.action = trash.href;
          dialog.showModal();
        });
        dialog.querySelector(".dialog-cancel").addEventListener("click", function () {
          dialog.close();
        });
        // Whatever opened it has the focus back once it closes, so that the
        // reader is where they were.
        dialog.addEventListener("close", function () {
          if (opener) opener.focus();
        });
      })();
    </script>"#;

/// The parts of a commentary's address.
pub(crate) type CommentaryAsked = (String, String, String, String);

/// Whether `failure` says the commentary, or its tournament, is no longer one a reader is sent to:
/// archived, or not there, since the page asked for it. Each page that writes asks for the
/// commentary first and is answered as not there where it is not, so this is only the moment
/// between that asking and the writing, and it is answered as the asking would have been.
pub(crate) fn gone_since_asked(failure: &Failure) -> bool {
    failure
        .downcast_ref::<Refused>()
        .map(Refused::code)
        .is_some_and(|code| {
            code == "Tournament.Archived"
                || code.ends_with(".NoSuchCommentary")
                || code.ends_with(".NoSuchTournament")
        })
}

/// Whether `failure` is the commentary refusing what was asked of it, as only its writer may ask.
pub(crate) fn commentary_refused(failure: &Failure) -> bool {
    failure
        .downcast_ref::<Refused>()
        .is_some_and(|refused| refused.code().starts_with("Commentary."))
}

/// Where a comment's own page is, by its id's own characters.
pub(crate) fn comment_path(commentary: &PublicCommentary, comment: &PublicComment) -> String {
    let own = comment
        .id
        .split_once('/')
        .map_or(comment.id.as_str(), |(_, own)| own);
    format!("/{}/comments/{own}/edit", commentary.address)
}

/// Where the page that asks before deleting a comment is.
pub(crate) fn delete_path_of(commentary: &PublicCommentary, comment: &PublicComment) -> String {
    let edit = comment_path(commentary, comment);
    format!("{}/delete", edit.strip_suffix("/edit").unwrap_or(&edit))
}

/// The commentary the address names, as a reader may follow it and as the reader `request` is for
/// is told whether they write it, or nothing where there is none, which answers the page as one
/// that is not there.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says, or where the mediator
/// does, as `Mediator::query` says.
pub(crate) async fn commentary_of(
    mediator: &Mediator,
    request: &Parts,
    (year, sport, slug, commentary): &CommentaryAsked,
) -> Result<Option<TournamentCommentaryToRead>, Failed> {
    if !is_a_year(year) {
        return Ok(None);
    }
    match mediator
        .query(PublicCommentaryOfTournament {
            website: website_of(&request.extensions).host().to_owned(),
            address: format!("{year}/{sport}/{slug}"),
            slug: commentary.clone(),
            account: reader_of(&request.extensions).map(|reader| reader.value().to_owned()),
        })
        .await
    {
        Ok(asked) => Ok(Some(asked)),
        Err(failure) if refused_as(&failure, &NOT_THERE) => Ok(None),
        Err(failure) => Err(Failed(failure)),
    }
}

/// What the box a comment is written in is drawn with.
pub(crate) struct CommentBox<'a> {
    pub action: &'a str,
    pub submit: &'a str,
    pub typed: &'a str,
    pub messages: &'a [String],
    /// Whether, with scripting, what it sends is added in place.
    pub in_place: bool,
}

/// The box a comment is written in, four lines tall: enough to see what is being written on a
/// phone without the box filling the screen. What was typed is put back, and a rule it broke said
/// beneath it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
pub(crate) fn comment_box(speaking: &Speaking<'_>, drawn: &CommentBox<'_>) -> String {
    let nothing = HashMap::new();
    let wrong = !drawn.messages.is_empty();
    let described = if wrong {
        r#" aria-describedby="comment-text-message""#
    } else {
        ""
    };
    let invalid = if wrong {
        r#" aria-invalid="true" autofocus"#
    } else {
        ""
    };
    let beneath = if wrong {
        let said: Vec<String> = drawn
            .messages
            .iter()
            .map(|text| format!("<span>{}</span>", escape(text)))
            .collect();
        format!(
            "\n              <p class=\"field-message\" id=\"comment-text-message\">{}</p>",
            said.join(" ")
        )
    } else {
        String::new()
    };
    let not_sent = if drawn.in_place {
        format!(
            r#" data-not-sent="{}""#,
            escape(&speaking.say("commentary.notSent", &nothing))
        )
    } else {
        String::new()
    };
    let adding = if drawn.in_place {
        " comment-form-add"
    } else {
        ""
    };
    format!(
        "            <form class=\"comment-form{adding}\" method=\"post\" action=\"{}\"{not_sent}>\n              <label class=\"comment-label\" for=\"comment-text\">{}</label>\n              <textarea class=\"comment-box\" id=\"comment-text\" name=\"text\" rows=\"4\"{described}{invalid}>{}</textarea>{beneath}\n              <button class=\"button button-submit\" type=\"submit\">{}</button>\n            </form>",
        escape(drawn.action),
        escape(&speaking.say("commentary.comment", &nothing)),
        escape(drawn.typed),
        escape(drawn.submit)
    )
}

// One comment as the page lists it: what it says, drawn from its Markdown, how long before `now`
// it was written, whether it has been edited, and, for the commentary's writer, the pencil and the
// trash can. A comment added in place is drawn this way too, so that the two are the same.
fn comment_shown(
    commentary: &PublicCommentary,
    comment: &PublicComment,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let edited = if comment.last_edited_at.is_some() {
        format!(
            r#" <span class="comment-edited">{}</span>"#,
            say("commentary.edited")
        )
    } else {
        String::new()
    };
    let offered = if commentary.written_by_reader {
        format!(
            r#" <a class="comment-edit" href="{}">{PENCIL}<span class="visually-hidden">{}</span></a> <a class="comment-delete" href="{}">{TRASH_CAN}<span class="visually-hidden">{}</span></a>"#,
            escape(&comment_path(commentary, comment)),
            say("commentary.edit"),
            escape(&delete_path_of(commentary, comment)),
            say("commentary.delete")
        )
    } else {
        String::new()
    };
    format!(
        "            <li class=\"comment\" data-comment=\"{}\">\n              <div class=\"comment-text\">{}</div>\n              <p class=\"comment-about\"><span class=\"comment-ago\">{}</span>{edited}{offered}</p>\n            </li>",
        escape(&comment.id),
        comment_drawn(&comment.text),
        ago(comment.written_at, now, speaking)
    )
}

// The comments as the page lists them, the first written first, or what the page says when there
// are none: what the page is drawn with, and what it is given again when it asks for them.
fn comments_shown(
    commentary: &PublicCommentary,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
) -> String {
    if commentary.comments.is_empty() {
        return format!(
            r#"          <p class="comments-none">{}</p>"#,
            escape(&speaking.say("commentary.none", &HashMap::new()))
        );
    }
    let shown: Vec<String> = commentary
        .comments
        .iter()
        .map(|comment| comment_shown(commentary, comment, now, speaking))
        .collect();
    format!(
        "          <ol class=\"comments\">\n{}\n          </ol>",
        shown.join("\n")
    )
}

// Which comments there are, and when each was last edited: what the page compares to tell whether
// the comments have changed since it drew them, which how long ago each was written, changing by
// the second, would not tell it.
fn key_of(commentary: &PublicCommentary) -> String {
    let each: Vec<String> = commentary
        .comments
        .iter()
        .map(|comment| {
            format!(
                "{}@{}",
                comment.id,
                comment
                    .last_edited_at
                    .map_or_default(ReadOnlyDate::to_iso_string)
            )
        })
        .collect();
    each.join(" ")
}

// The modal dialog the trash can opens where there is scripting (docs/STYLE.md §5c). Which comment
// it shows, and where its form sends the delete, are filled in by the script as it opens.
fn delete_dialog(speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    format!(
        "\n          <dialog class=\"modal-dialog dialog\" id=\"delete-dialog\" aria-labelledby=\"delete-dialog-title\">\n            <h2 class=\"dialog-title\" id=\"delete-dialog-title\">{}</h2>\n            <form class=\"dialog-form\" method=\"post\">\n              <div class=\"dialog-content stack\">\n                <p>{}</p>\n                <div class=\"comment-text delete-comment\"></div>\n              </div>\n              <div class=\"dialog-buttons\">\n                <button class=\"button button-submit\" type=\"submit\">{}</button>\n                <button class=\"button dialog-cancel\" type=\"button\">{}</button>\n              </div>\n            </form>\n          </dialog>",
        say("deleteComment.title"),
        say("deleteComment.question"),
        say("deleteComment.confirm"),
        say("admin.modal.cancel")
    )
}

// The page, for `asked`, with what is in the box, as `request` asks it, its sections marked by
// `reads`.
fn page_of(
    pages: &PublicPages,
    request: &Parts,
    asked: &TournamentCommentaryToRead,
    typed: &str,
    messages: &[String],
    reads: &Reads,
    now: ReadOnlyDate,
) -> String {
    let speaking = speaking_of(&request.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let commentary = &asked.commentary;
    // Beneath the last comment, since the comments read downwards and the next one goes where it
    // will be read.
    let writing = if commentary.written_by_reader {
        let submit = say("commentary.add");
        format!(
            "\n{}{}",
            comment_box(
                &speaking,
                &CommentBox {
                    action: &format!("/{}/comments", commentary.address),
                    submit: &submit,
                    typed,
                    messages,
                    in_place: true,
                },
            ),
            delete_dialog(&speaking)
        )
    } else {
        String::new()
    };
    let title_edit = if commentary.written_by_reader {
        format!(
            "\n            <a class=\"commentary-title-edit\" href=\"/{}/edit\">{PENCIL}<span class=\"visually-hidden\">{}</span></a>",
            escape(&commentary.address),
            escape(&say("commentary.edit"))
        )
    } else {
        String::new()
    };
    let body = format!(
        "          <h1>{}</h1>\n          <div class=\"commentary-heading\">\n            <h2 class=\"commentary-title\">{}</h2>{title_edit}\n          </div>\n          <p class=\"commentary-writer\">{}</p>\n          <div class=\"commentary-comments\" data-refresh=\"/{}/comments\" data-key=\"{}\">\n{}\n          </div>{writing}{COMMENT_SCRIPT}",
        escape(&asked.tournament.name),
        escape(&commentary.title),
        escape(&commentary.writer),
        escape(&commentary.address),
        escape(&key_of(commentary)),
        comments_shown(commentary, now, &speaking)
    );
    let title = format!("{} - {}", commentary.title, asked.tournament.name);
    let here = format!("/{}/commentaries", asked.tournament.address);
    // The commentary's own address, wherever the page is drawn from, so that the theme and the
    // language chosen on a page shown again for a refused comment come back to the commentary,
    // and not to the address comments are sent to, which answers the page's script.
    tournament_page_drawn_at(
        pages,
        request,
        &TournamentPage {
            tournament: &asked.tournament,
            played_by_teams: asked.played_by_teams,
            title: &title,
            description: None,
            current_section: &here,
        },
        &body,
        reads,
        &encode_uri(&format!("/{}", commentary.address)),
    )
}

/// The router given, with the commentary's page on it, the comments it asks for again, and where
/// a comment is sent.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_commentary_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let sent_to = Arc::clone(&pages);
    router
        .route(
            COMMENTARY_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentaryAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    opened(&pages, &mediator, &asked, &parts, requested_at).await
                },
            ),
        )
        .route(
            &format!("{COMMENTARY_PATH}/comments"),
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentaryAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    comments_now(&mediator, &asked, &parts, requested_at).await
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentaryAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    add(&sent_to, &mediator, &asked, request, requested_at).await
                },
            ),
        )
}

async fn opened(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentaryAsked,
    request: &Parts,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let Some(found) = commentary_of(mediator, request, asked).await? else {
        return Ok(not_there());
    };
    // An address the tournament has moved on from leads to the commentary where it is now, for
    // good, so that a link kept from before still works.
    let (year, sport, slug, commentary) = asked;
    if found.tournament.address != format!("{year}/{sport}/{slug}") {
        let mut moved = StatusCode::MOVED_PERMANENTLY.into_response();
        let location = encode_uri(&format!(
            "/{}/commentaries/{commentary}",
            found.tournament.address
        ));
        if let Ok(location) = HeaderValue::from_str(&location) {
            moved.headers_mut().insert(LOCATION, location);
        }
        return Ok(moved);
    }
    // Opening the page is reading the commentary: the reader's browser is told they have read it
    // as it is now, and the section bar is drawn as what they have read is after it.
    let mut reads = reads_of(&request.headers);
    let changed = found
        .tournament
        .commentaries_changed
        .iter()
        .find(|each| each.id == found.commentary.id);
    let kept = changed.map(|changed| {
        let (commentaries, kept) = reads
            .commentaries
            .remembering(&changed.id, changed.changed_at);
        reads.commentaries = commentaries;
        kept
    });
    let drawn = page_of(
        pages,
        request,
        &found,
        "",
        &[],
        &reads,
        requested_at.moment(),
    );
    let sent = sent_page(&request.headers, drawn);
    Ok(match kept {
        Some(kept) => with_read_kept(sent, kept),
        None => sent,
    })
}

// The comments as they are now, drawn as the page draws them, for the page to draw again where they
// have changed. Drawn for whoever asks, so that a writer's own comments come with their pencil and
// their trash can. Asked for by the page's script and never by a reader, so it answers nothing but
// the comments, and is never kept by anything in between.
async fn comments_now(
    mediator: &Mediator,
    asked: &CommentaryAsked,
    request: &Parts,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let Some(found) = commentary_of(mediator, request, asked).await? else {
        return Ok(not_there());
    };
    let now = requested_at.moment();
    let speaking = speaking_of(&request.extensions);
    let commentary = &found.commentary;
    let ago_of: Vec<String> = commentary
        .comments
        .iter()
        .map(|comment| ago(comment.written_at, now, &speaking))
        .collect();
    let answer = serde_json::json!({
        "key": key_of(commentary),
        "ago": ago_of,
        "comments": comments_shown(commentary, now, &speaking),
    });
    Ok(json_answer(StatusCode::OK, &answer))
}

fn json_answer(status: StatusCode, answer: &serde_json::Value) -> Response {
    (
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        answer.to_string(),
    )
        .into_response()
}

/// What the rules a request broke say, in the reader's language, each by its own words where the
/// language has them and by the words for anything else otherwise.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
pub(crate) fn messages_of(failure: &Failure, speaking: &Speaking<'_>) -> Option<Vec<String>> {
    let nothing = HashMap::new();
    let broken = broken_by(failure)?;
    Some(
        broken
            .iter()
            .map(|rule| {
                if speaking.knows(rule.code) {
                    speaking.say(rule.code, &nothing)
                } else {
                    speaking.say("form.otherwise", &nothing)
                }
            })
            .collect(),
    )
}

// Whether the page's own script asked, which says it accepts JSON.
fn asks_for_json(headers: &HeaderMap) -> bool {
    headers
        .get(ACCEPT)
        .and_then(|accept| accept.to_str().ok())
        .is_some_and(|accept| accept.contains("application/json"))
}

// The comment whose id is `id`, just added, as the page's script adds it in place. Drawn as the
// page draws every comment, from the commentary as it is now, so that it is the comment as it was
// kept. Answered as kept whatever is found, since it was: a comment that cannot be drawn here is
// drawn when the page asks for the comments again, as it does once one is added.
async fn added_in_place(
    mediator: &Mediator,
    parts: &Parts,
    asked: &CommentaryAsked,
    id: &str,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
) -> Result<Response, Failed> {
    let after = commentary_of(mediator, parts, asked).await?;
    let comment = after.as_ref().and_then(|after| {
        after
            .commentary
            .comments
            .iter()
            .find(|each| each.id == id)
            .map(|comment| comment_shown(&after.commentary, comment, now, speaking))
    });
    Ok(json_answer(
        StatusCode::OK,
        &serde_json::json!({ "id": id, "comment": comment.unwrap_or_default() }),
    ))
}

async fn add(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentaryAsked,
    request: Request,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    // Back to the commentary once signed in, rather than to the address comments are sent to,
    // which is no page to come back to.
    let (year, sport, slug, commentary_slug) = asked;
    let to_sign_in_here = || {
        let back = format!("/{year}/{sport}/{slug}/commentaries/{commentary_slug}");
        (
            StatusCode::SEE_OTHER,
            [(
                LOCATION,
                format!("{SIGN_IN_PATH}?return={}", encoded_component(&back)),
            )],
        )
            .into_response()
    };
    let Some(reader) = reader_of(&parts.extensions) else {
        return Ok(to_sign_in_here());
    };
    let Some(found) = commentary_of(mediator, &parts, asked).await? else {
        return Ok(not_there());
    };
    let typed = typed_in(&said_in_up_to(&parts.headers, body, COMMENT_BODY_LIMIT).await?)
        .get("text")
        .cloned()
        .unwrap_or_default();
    // Asked for by the page's own script, which adds the comment in place and so wants the
    // comment, or what is wrong with it, rather than a page.
    let in_place = asks_for_json(&parts.headers);
    let speaking = speaking_of(&parts.extensions);
    let now = requested_at.moment();
    let added = mediator
        .send(AddComment::new(
            reader.value(),
            found.id.as_str(),
            found.commentary.id.as_str(),
            typed.as_str(),
            now,
        ))
        .await;
    let id = match added {
        Ok(id) => id,
        Err(failure) => {
            if account_forgotten(&failure) {
                return Ok(to_sign_in_here());
            }
            // Only its writer is offered the box, so anybody else sending it is asking of a page
            // that is not there for them.
            if commentary_refused(&failure) || gone_since_asked(&failure) {
                return Ok(not_there());
            }
            let Some(messages) = messages_of(&failure, &speaking) else {
                return Err(Failed(failure));
            };
            if in_place {
                return Ok(json_answer(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &serde_json::json!({ "messages": messages }),
                ));
            }
            let drawn = page_of(
                pages,
                &parts,
                &found,
                &typed,
                &messages,
                &reads_of(&parts.headers),
                now,
            );
            return Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                [
                    (CACHE_CONTROL, "no-store"),
                    (VARY, "Cookie, Accept-Language"),
                    (CONTENT_TYPE, "text/html; charset=utf-8"),
                ],
                drawn,
            )
                .into_response());
        }
    };
    let id = id.value().to_owned();
    if in_place {
        return added_in_place(mediator, &parts, asked, &id, now, &speaking).await;
    }
    // Shown again by asking for it again, so that a reload does not send the comment a second time.
    Ok((
        StatusCode::SEE_OTHER,
        [(
            LOCATION,
            encode_uri(&format!("/{}", found.commentary.address)),
        )],
    )
        .into_response())
}
