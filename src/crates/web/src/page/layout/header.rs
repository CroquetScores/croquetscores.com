//! The shape of every page, in `page/layout.rs`: the site's bar at the top, with its menu, its
//! search and the banner of a try website.

use crate::languages::page_words::Speaking;
use crate::page::account_menu::{AccountMenu, account_items, account_menu};
use crate::writing::escape::escape;
use std::collections::HashMap;

use super::navigation_links::{HOME, navigation, this_years_tournaments};
use super::{NavigationLink, said};

// Where the navigation is behind its button the header has room for nothing else, so the
// account's person is not drawn and its pages are the last group in what the button opens
// instead (the stylesheet decides which, by width). A group of its own rather than more links in
// the navigation, so that what the navigation offers is the same at every width.
fn account_group(menu: &AccountMenu<'_>) -> String {
    if !menu.reader_known {
        return String::new();
    }
    let named = said(&menu.speaking, "account.menu");
    format!(
        r#"              <nav class="menu-account" aria-label="{named}">
                <p class="menu-account-heading" aria-hidden="true">{named}</p>
                <ul>
{}
                </ul>
              </nav>"#,
        account_items(menu).join("\n")
    )
}

// Opens the menu where its links are in the open, and shuts it elsewhere. The stylesheet lets
// the links out of a closed menu, but only a browser that can say how a closed menu is hidden
// does what it says: an iPad 6, wide enough for the links to be in the open, showed none. An open
// menu shows its links in every browser, so where there is scripting it is opened. 40rem is
// written out as the stylesheet writes it, since a media query cannot be handed a custom
// property. It is the stylesheet's query, word for word.
pub(crate) const MENU_SCRIPT: &str = r#"          <script>
            (function () {
              var menu = document.currentScript.parentElement;
              var wide = window.matchMedia("(min-width: 40rem) and (orientation: landscape)");
              var fit = function () {
                menu.open = wide.matches;
              };
              fit();
              wide.addEventListener("change", fit);
              // Pressing the page puts an open menu away, as it does on most
              // sites, but only where the links are not in the open: there the
              // menu is held open for the browsers that need it to show them.
              document.addEventListener("click", function (event) {
                if (!wide.matches && menu.open && !menu.contains(event.target)) {
                  menu.open = false;
                }
              });
            })();
          </script>
"#;

// One link of the navigation, marked where it is the page being read, and drawn as its picture
// where it has one with its word kept for a reader who cannot see it. The house beside the menu
// button is drawn by it too, so that it and the house among the links cannot come to differ.
fn drawn_link(
    link: &NavigationLink,
    speaking: &Speaking<'_>,
    current_path: Option<&str>,
    class: &str,
) -> String {
    let here = if current_path == Some(link.href.as_ref()) {
        r#" aria-current="page""#
    } else {
        ""
    };
    let class = if class.is_empty() {
        String::new()
    } else {
        format!(r#" class="{class}""#)
    };
    let words = said(speaking, link.words);
    let inside = match link.icon {
        None => words,
        Some(icon) => format!(r#"{icon}<span class="visually-hidden">{words}</span>"#),
    };
    format!(r#"<a{class} href="{}"{here}>{inside}</a>"#, link.href)
}

// The way home again, in the bar beside the menu button, which the stylesheet shows only where the
// links are behind that button: there the house among them was two presses away, and the site's
// name, the only way home in sight, does not look like a link. Outside the menu, since a closed
// menu hides everything but its button. Hidden where the links are in the open, so that a screen
// reader does not meet two links home there.
fn house_in_bar(bar: &SiteBar<'_>) -> String {
    format!(
        "          {}",
        drawn_link(
            &HOME,
            &bar.account.speaking,
            bar.account.current_path,
            "site-home"
        )
    )
}

// This year's tournaments again, in the bar between the house and the menu button, shown and
// hidden as the house is and for its reasons: on a phone the year's tournaments were a scroll
// down the home page away, and further from every other page. Drawn by `drawn_link`, so that it
// and the one among the links cannot come to differ.
fn tournaments_in_bar(bar: &SiteBar<'_>) -> String {
    format!(
        "          {}",
        drawn_link(
            &this_years_tournaments(bar.this_year),
            &bar.account.speaking,
            bar.account.current_path,
            "site-tournaments"
        )
    )
}

pub(super) fn menu(bar: &SiteBar<'_>, search: &str) -> String {
    let AccountMenu {
        speaking,
        current_path,
        signed_in,
        ..
    } = bar.account;
    let items = navigation(signed_in, bar.this_year)
        .iter()
        .map(|link| {
            format!(
                "            <li>{}</li>",
                drawn_link(link, &speaking, current_path, "")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"          <details class="menu">
          <summary><span class="visually-hidden">{}</span></summary>
            <div class="menu-panel">
{search}              <nav class="menu-links" aria-label="{}">
                <ul>
{items}
                </ul>
              </nav>
{}
            </div>
{MENU_SCRIPT}        </details>"#,
        said(&speaking, "navigation.menu"),
        said(&speaking, "navigation.label"),
        account_group(&bar.account),
    )
}

/// The banner that says a page is of a try website. Above the site bar, in black on bright
/// yellow so that it reads as a warning, and outside the pinned bar, so that it scrolls away
/// once read instead of taking a line of every screen for as long as the reader stays. The
/// admin's page says it too.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn try_website_banner(speaking: &Speaking<'_>, site_name: &str) -> String {
    let banner = speaking.say(
        "tryWebsite.banner",
        &HashMap::from([("siteName", site_name)]),
    );
    format!(
        r#"
    <div class="try-banner" role="status">
      <p>{}</p>
    </div>"#,
        escape(&banner)
    )
}

/// What the header needs of the page it is drawn on.
#[derive(Debug, Clone, Copy)]
pub struct SiteBar<'a> {
    /// Who the reader is, and where in the navigation they are, which the navigation and the
    /// account menu are both drawn by.
    pub account: AccountMenu<'a>,
    /// What the site is called.
    pub site_name: &'a str,
    /// What was typed in the search box, put back in it.
    pub search_text: Option<&'a str>,
    /// Whether the header has the site's search box, which every public page has and the admin,
    /// a page of its own kind, does not.
    pub with_search: bool,
    /// The year the request was made in, whose tournaments the navigation leads to
    /// (`this_year_of`).
    pub this_year: i64,
}

// A magnifying glass, drawn inline: it is small, it costs no request, and it takes the ink of
// the button around it. Hidden from a screen reader, which has the button's name.
const MAGNIFYING_GLASS: &str = r#"<svg class="site-search-icon" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false"><circle cx="10" cy="10" r="6.5" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M15 15l6 6" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>"#;

// What the glass does once the page has scripting (search.feature). Without it the field is
// simply there beside the glass, which is the search as the site had it: the form is sent as any
// is and needs nothing more. With it, the field is closed until the glass is pressed, and
// pressing the glass with something typed lets the form be sent. It is written beside the form
// and not in a file of its own, because it runs before the header is first painted and so the
// field is never seen open and then closed; a field that arrives holding what was typed is left
// open for the same reader's sake. A browser that puts back what was typed on Back or on reload
// does so after this has run, so the field is looked at again when the page is shown, and a field
// holding anything is opened then. The form is found from the header's own markup and not from
// where this script sits, so that something put between them does not break it.
pub(crate) const SEARCH_SCRIPT: &str = r#"          <script>
            (function () {
              var form = document.currentScript.parentElement.querySelector(".site-search");
              var field = form.querySelector("input");
              var glass = form.querySelector("button");
              var closed = "site-search-closed";
              var show = function () {
                if (field.value === "") form.classList.add(closed);
                else form.classList.remove(closed);
              };
              show();
              window.addEventListener("pageshow", show);
              glass.addEventListener("click", function (event) {
                if (form.classList.contains(closed)) {
                  event.preventDefault();
                  form.classList.remove(closed);
                  field.focus();
                } else if (field.value.trim() === "") {
                  event.preventDefault();
                  field.value = "";
                  form.classList.add(closed);
                }
              });
              // Enter in a field with nothing in it asks for nothing, and does
              // not close the box under the reader's hands.
              field.addEventListener("keydown", function (event) {
                if (event.key === "Enter" && field.value.trim() === "") {
                  event.preventDefault();
                }
              });
            })();
          </script>
"#;

// The site's search is in the navigation's menu, before the links: beside them in the bar where
// they are inline, and in what the menu button opens where they are behind it, so that the bar
// holds the same few things at any width. A form of its own that is sent as any is. A search
// type rather than a text one, so that a phone offers what is typed to be cleared.
fn search_box(bar: &SiteBar<'_>) -> String {
    if !bar.with_search {
        return String::new();
    }
    let label = said(&bar.account.speaking, "search.label");
    format!(
        r#"          <form class="site-search" role="search" action="/search" method="get">
            <input type="search" name="q" aria-label="{label}" value="{}" />
            <button type="submit" aria-label="{label}">{MAGNIFYING_GLASS}</button>
          </form>
{SEARCH_SCRIPT}"#,
        escape(bar.search_text.unwrap_or_default())
    )
}

/// The header. The admin's page draws it too, so that there is one header rather than a copy of
/// it that drifts.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn site_bar(bar: &SiteBar<'_>) -> String {
    format!(
        r##"
    <a class="skip-link" href="#content">{}</a>
    <header class="site-bar">
      <div class="page">
        <div class="site-bar-inner">
          <a class="site-name" href="/">{}</a>
{}
{}
{}
{}
        </div>
      </div>
    </header>"##,
        said(&bar.account.speaking, "site.skipToContent"),
        escape(bar.site_name),
        house_in_bar(bar),
        tournaments_in_bar(bar),
        menu(bar, &search_box(bar)),
        account_menu(&bar.account),
    )
}
