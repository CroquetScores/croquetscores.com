//! Telling a reader there is something new to read, as `whatsNew.ts` does for the TypeScript site.
//! There are two pages of what's new in the help, one for everybody and one for the people who run
//! tournaments, and each is announced by an alert on the page its readers start from
//! (whatsNew.feature): the home page for the first, and the admin's first page for the second.
//!
//! What a reader has said is kept in cookies, as the theme is, because the public side has no
//! script to keep it and a reader who is not signed in has no account to keep it on. A cookie for
//! each of the two alerts, so that having read one says nothing about the other.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::post;
use serde_json::Value;

use crate::cookies::cookie_of;
use crate::errors::Failed;
use crate::escape::escape;
use crate::help_library::HelpLibrary;
use crate::help_pages::HELP_PATH;
use crate::language::Speaking;
use crate::public::theme::{A_YEAR, KEPT_BY_THE_SERVER, sent_back, unrecognised};
use crate::request_body::said_in;

/// Which of the two pages of what's new, and so which alert announces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    /// What is new for everybody.
    Public,
    /// What is new for the people who run tournaments.
    Admin,
}

impl AlertKind {
    /// Every kind of alert.
    pub const ALL: [Self; 2] = [Self::Public, Self::Admin];

    /// Where the page of what's new for this alert is among the help's, as the help's address for
    /// it names it.
    pub fn page(self) -> &'static str {
        match self {
            Self::Public => "whats-new",
            Self::Admin => "admin/whats-new",
        }
    }

    /// What the alert is called where it is written down: in its form, and in its cookies.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Admin => "admin",
        }
    }

    // The words that say what is new on the page.
    const fn message(self) -> &'static str {
        match self {
            Self::Public => "whatsNew.public.message",
            Self::Admin => "whatsNew.admin.message",
        }
    }

    // What is kept for the alert. The first lasts: the release the reader has read, or "never"
    // where they have said they do not want to be told. The second is for the visit, which ends
    // when the browser is closed, and is the release they asked to be reminded of.
    fn lasting(self) -> String {
        format!("whats-new-{}", self.name())
    }

    fn for_the_visit(self) -> String {
        format!("whats-new-later-{}", self.name())
    }
}

/// Which alert a page of the help is the page of, if it is one.
pub fn alert_kind_of_page(name: &str) -> Option<AlertKind> {
    AlertKind::ALL.into_iter().find(|kind| kind.page() == name)
}

/// Where the alert's two choices are posted.
pub const WHATS_NEW_CHOICE_PATH: &str = "/whats-new";

const NEVER: &str = "never";

// A value nobody can make sense of is no value, as an unreadable theme is no theme. Releases are
// dates written year first, as "2026-10-13", so they compare as text.
fn release(value: Option<&str>) -> Option<&str> {
    value.filter(|value| {
        let bytes = value.as_bytes();
        bytes.len() == 10
            && bytes.iter().enumerate().all(|(at, byte)| {
                if at == 4 || at == 7 {
                    *byte == b'-'
                } else {
                    byte.is_ascii_digit()
                }
            })
    })
}

/// When the page of what's new for `kind` says it was released: by the first language's page,
/// the one with `first_tag`, whatever language the reader reads, so that a translation that is
/// late or missing does not hold the alert back.
///
/// # Errors
///
/// Where the page is there and cannot be read, which is a fault of the build or of the disk.
pub async fn release_of(
    library: &HelpLibrary,
    first_tag: Option<&str>,
    kind: AlertKind,
) -> std::io::Result<Option<String>> {
    let Some(tag) = first_tag else {
        return Ok(None);
    };
    let page = library.page(tag, kind.page()).await?;
    Ok(page.and_then(|page| release(page.released.as_deref()).map(str::to_owned)))
}

/// Whether the reader who sent `headers` is to be told of `released`.
#[must_use]
pub fn is_to_be_told(headers: &HeaderMap, kind: AlertKind, released: Option<&str>) -> bool {
    let Some(released) = released else {
        return false;
    };
    let kept = cookie_of(headers, &kind.lasting());
    if kept.as_deref() == Some(NEVER) {
        return false;
    }
    if release(kept.as_deref()).is_some_and(|read| released <= read) {
        return false;
    }
    let later = cookie_of(headers, &kind.for_the_visit());
    !release(later.as_deref()).is_some_and(|later| released <= later)
}

/// The cookie that keeps that the reader who sent `headers` has read `released`, being shown the
/// page, or nothing where there is nothing new to keep.
#[must_use]
pub fn remembered_read(headers: &HeaderMap, kind: AlertKind, released: &str) -> Option<String> {
    let kept = cookie_of(headers, &kind.lasting());
    // "Never" is the reader's word on the alert and not on the release, so reading what's new does
    // not take it back.
    if kept.as_deref() == Some(NEVER) {
        return None;
    }
    if release(kept.as_deref()).is_some_and(|read| released <= read) {
        return None;
    }
    Some(format!(
        "{}={released}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
        kind.lasting()
    ))
}

/// The alert for `kind`, or nothing where the reader who sent `headers` is not to be told.
/// `path` is the page it is drawn on, which the choices bring the reader back to.
#[must_use]
pub fn whats_new_alert(
    headers: &HeaderMap,
    speaking: &Speaking<'_>,
    kind: AlertKind,
    released: Option<&str>,
    path: &str,
) -> String {
    if !is_to_be_told(headers, kind, released) {
        return String::new();
    }
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let name = kind.name();
    let id = format!("whats-new-message-{name}");
    format!(
        r#"          <aside class="whats-new" aria-labelledby="{id}">
            <p id="{id}">{}</p>
            <div class="whats-new-choices">
              <a class="whats-new-view" href="{HELP_PATH}/{}">{}</a>
              <form method="post" action="{WHATS_NEW_CHOICE_PATH}">
                <input type="hidden" name="alert" value="{name}" />
                <input type="hidden" name="return" value="{}" />
                <button type="submit" name="choice" value="later">{}</button>
                <button type="submit" name="choice" value="never">{}</button>
              </form>
            </div>
          </aside>"#,
        say(kind.message()),
        kind.page(),
        say("whatsNew.view"),
        escape(path),
        say("whatsNew.later"),
        say("whatsNew.never"),
    )
}

/// The router given, with the alert's choices on it, which ask `library` the release the language
/// with `first_tag` names. It records the choice and sends the reader back where they were, which
/// is what makes it work with scripting switched off, as the theme's does.
pub fn register_whats_new_route<S>(
    router: Router<S>,
    library: HelpLibrary,
    first_tag: Option<&'static str>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let library = Arc::new(library);
    router.route(
        WHATS_NEW_CHOICE_PATH,
        post(move |headers: HeaderMap, body: Body| async move {
            choose(&library, first_tag, &headers, body).await
        }),
    )
}

async fn choose(
    library: &HelpLibrary,
    first_tag: Option<&str>,
    headers: &HeaderMap,
    body: Body,
) -> Result<Response, Failed> {
    let said = said_in(headers, body).await?;
    let kind = said
        .get("alert")
        .and_then(Value::as_str)
        .and_then(|name| AlertKind::ALL.into_iter().find(|kind| kind.name() == name));
    let choice = said
        .get("choice")
        .and_then(Value::as_str)
        .filter(|choice| ["later", NEVER].contains(choice));
    let (Some(kind), Some(choice)) = (kind, choice) else {
        return Ok(unrecognised("WhatsNew.Unrecognised"));
    };
    if choice == NEVER {
        let cookie = format!(
            "{}={NEVER}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
            kind.lasting()
        );
        return Ok(sent_back(&said, Some(&cookie)));
    }
    // Asked of the help now rather than carried in the form, which anybody can write anything in.
    // With no lifetime, so that it goes with the visit; and nothing where nothing was released.
    let released = release_of(library, first_tag, kind)
        .await
        .map_err(|failure| Failed(Box::new(failure)))?;
    let cookie = released
        .map(|released| format!("{}={released}; {KEPT_BY_THE_SERVER}", kind.for_the_visit()));
    Ok(sent_back(&said, cookie.as_deref()))
}
