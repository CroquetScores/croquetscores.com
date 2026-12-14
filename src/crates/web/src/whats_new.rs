//! Telling a reader there is something new to read, as `whatsNew.ts` tells them for the
//! TypeScript site. There are two pages of what's new in the help, one for everybody and one for
//! the people who run tournaments, and each is announced by an alert on the page its readers start
//! from (whatsNew.feature): the home page and the admin's first page.
//!
//! What a reader has said is kept in cookies, as the theme is, because the public side has no
//! script to keep it and a reader who is not signed in has no account to keep it on. A cookie for
//! each of the two alerts, so that having read one says nothing about the other.
//!
//! Which pages of the help are the pages of what's new is also what the search of the help needs
//! to leave them out (`help_pages_to_search.rs`).

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use axum::http::HeaderMap;

use crate::cookies::decoded_cookie_of;
use crate::escape::escape;
use crate::help_library::HelpLibrary;
use crate::language::Speaking;
use crate::public::help::help_address_of;
use crate::public::theme::{A_YEAR, KEPT_BY_THE_SERVER};

/// Where the alert's two choices are posted.
pub const WHATS_NEW_CHOICE_PATH: &str = "/whats-new";

// What a reader who has said they do not want to be told is kept as.
const NEVER: &str = "never";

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
    #[must_use]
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

    // The words that say what is new on the alert's page.
    const fn message(self) -> &'static str {
        match self {
            Self::Public => "whatsNew.public.message",
            Self::Admin => "whatsNew.admin.message",
        }
    }

    // What lasts: the release the reader has read, or "never" where they have said they do not
    // want to be told.
    fn lasting(self) -> String {
        format!("whats-new-{}", self.name())
    }

    // What is for the visit, which ends when the browser is closed: the release the reader asked
    // to be reminded of.
    fn for_the_visit(self) -> String {
        format!("whats-new-later-{}", self.name())
    }
}

/// What refuses to be read as a kind of alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAnAlert;

impl fmt::Display for NotAnAlert {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a kind of alert of what's new")
    }
}

impl std::error::Error for NotAnAlert {}

impl FromStr for AlertKind {
    type Err = NotAnAlert;

    /// The alert called `name`, as its form and its cookies write it.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == name)
            .ok_or(NotAnAlert)
    }
}

/// What a reader can choose of an alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// To be reminded next time, which puts the alert away for the visit.
    Later,
    /// Never to be told.
    Never,
}

/// What refuses to be read as a choice of an alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAChoice;

impl fmt::Display for NotAChoice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a choice of an alert of what's new")
    }
}

impl std::error::Error for NotAChoice {}

impl FromStr for Choice {
    type Err = NotAChoice;

    /// The choice called `name` in the alert's form.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "later" => Ok(Self::Later),
            "never" => Ok(Self::Never),
            _ => Err(NotAChoice),
        }
    }
}

// A value nobody can make sense of is no value, as an unreadable theme is no theme. Releases are
// dates written year first, four digits, two and two, so they compare as text.
fn release(value: Option<&str>) -> Option<&str> {
    value.filter(|value| {
        let parts: Vec<&str> = value.split('-').collect();
        parts.len() == 3
            && parts.iter().zip([4, 2, 2]).all(|(part, length)| {
                part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit())
            })
    })
}

/// When the page of what's new for `kind` says it was released: by the first language's page,
/// whose tag is `first_language`, whatever language the reader reads, so that a translation that
/// is late or missing does not hold the alert back.
///
/// # Errors
///
/// Where the page is there and cannot be read, which is a fault of the build or of the disk. The
/// page that asked fails with it, as the TypeScript site's does, rather than leaving out an alert
/// in silence: a build that wrote a page it cannot read is better found by the first reader than
/// by none.
pub async fn release_of(
    library: &HelpLibrary,
    first_language: Option<&str>,
    kind: AlertKind,
) -> std::io::Result<Option<String>> {
    let Some(tag) = first_language else {
        return Ok(None);
    };
    let page = library.page(tag, kind.page()).await?;
    Ok(page
        .and_then(|page| page.released)
        .filter(|released| release(Some(released)).is_some()))
}

/// Whether the reader whose request carried `headers` is to be told of `released`.
#[must_use]
pub fn is_to_be_told(headers: &HeaderMap, kind: AlertKind, released: Option<&str>) -> bool {
    let Some(released) = released else {
        return false;
    };
    let kept = decoded_cookie_of(headers, &kind.lasting());
    if kept.as_deref() == Some(NEVER) {
        return false;
    }
    if release(kept.as_deref()).is_some_and(|read| released <= read) {
        return false;
    }
    let later = decoded_cookie_of(headers, &kind.for_the_visit());
    release(later.as_deref()).is_none_or(|later| released > later)
}

/// The cookie that keeps that the reader whose request carried `headers` has read `released`,
/// being shown the page, where it is not kept already.
#[must_use]
pub fn remembering_read(headers: &HeaderMap, kind: AlertKind, released: &str) -> Option<String> {
    let kept = decoded_cookie_of(headers, &kind.lasting());
    // "Never" is the reader's word on the alert and not on the release, so reading what's new does
    // not take it back.
    if kept.as_deref() == Some(NEVER)
        || release(kept.as_deref()).is_some_and(|read| released <= read)
    {
        return None;
    }
    Some(format!(
        "{}={released}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
        kind.lasting()
    ))
}

/// The cookie that keeps the reader's `choice` from the alert, where there is one to keep.
#[must_use]
pub fn remembering_choice(
    kind: AlertKind,
    choice: Choice,
    released: Option<&str>,
) -> Option<String> {
    match choice {
        Choice::Never => Some(format!(
            "{}={NEVER}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
            kind.lasting()
        )),
        // With no age, so that it goes with the visit.
        Choice::Later => released
            .map(|released| format!("{}={released}; {KEPT_BY_THE_SERVER}", kind.for_the_visit())),
    }
}

/// The alert for `kind`, or nothing where the reader whose request carried `headers` is not to be
/// told. `path` is the page it is drawn on, which the choices bring the reader back to.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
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
              <a class="whats-new-view" href="{}">{}</a>
              <form method="post" action="{WHATS_NEW_CHOICE_PATH}">
                <input type="hidden" name="alert" value="{name}" />
                <input type="hidden" name="return" value="{}" />
                <button type="submit" name="choice" value="later">{}</button>
                <button type="submit" name="choice" value="never">{}</button>
              </form>
            </div>
          </aside>"#,
        say(kind.message()),
        help_address_of(kind.page()),
        say("whatsNew.view"),
        escape(path),
        say("whatsNew.later"),
        say("whatsNew.never"),
    )
}

/// Which alert a page of the help is the page of, if it is one.
#[must_use]
pub fn alert_kind_of_page(name: &str) -> Option<AlertKind> {
    AlertKind::ALL.into_iter().find(|kind| kind.page() == name)
}
