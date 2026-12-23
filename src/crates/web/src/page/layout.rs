//! The shape of every page the public side serves: green header, optional section bar, content
//! in a white panel, green footer (layout.feature). Error pages use it too, because a page that
//! cannot be found is still a page of this site.
//!
//! It is given everything it draws, who the reader is, their language and theme, the website
//! the page is served as, and reads no request itself, so that whatever decides each of those
//! decides it once, for the page, and the shell cannot be asked to draw a page it was not told
//! enough about.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;

use crate::discovery::web_app_manifest::install_offer;
use crate::languages::page_words::{Speaking, direction_attribute, name_direction_attribute};
use crate::page::account_menu::{AccountMenu, account_items, account_menu};
use crate::page::text_size_script::TEXT_SIZE_SCRIPT;
use crate::page::theme::{THEMES, Theme};
use crate::serving::assets::Assets;
use crate::writing::escape::escape;
use crate::writing::markdown::markdown_without_html;

/// A link in the primary navigation: where it goes, and the name the catalogue keeps its words
/// under. `words` rather than `label`, which a section uses for the words themselves, because
/// the site writes these and a page writes those.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationLink {
    /// Where it goes: written into the site for most, and made for the request for this year's
    /// tournaments, whose year is the request's.
    pub href: Cow<'static, str>,
    /// The name the catalogue keeps its words under.
    pub words: &'static str,
    /// Drawn in place of the words, which stay in the link hidden from the eye so that a screen
    /// reader still says them. Markup, written into the page as it is, so it is only ever the
    /// site's own.
    pub icon: Option<&'static str>,
}

/// A part of what is being read, in the bar of sections beneath the header.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Section {
    /// Where it leads.
    pub href: String,
    /// The words it says.
    pub label: String,
    /// Whether it is one of a tournament's competitions, whose names run long and so are drawn
    /// as tiles as wide as their names, wrapped where too long.
    pub competition: bool,
    /// Whether it holds something new to the reader, as a note they have not read, which marks
    /// it with a red asterisk.
    pub is_new: bool,
}

// An asterisk of six spokes, drawn about the middle of its box rather than set as the character,
// which a font draws near the top of its line, where it marks a footnote: drawn, it is in the
// middle of whatever it is set in.
const ASTERISK: &str = r#"<svg class="new-mark-asterisk" viewBox="0 0 10 10" aria-hidden="true"><path d="M5 0.5v9M1.1 2.75l7.8 4.5M1.1 7.25l7.8-4.5"/></svg>"#;

fn said(speaking: &Speaking<'_>, key: &str) -> String {
    escape(&speaking.say(key, &HashMap::new()))
}

/// The red asterisk that marks something new to the reader. A colour and a shape are not read
/// out, so it is said to a screen reader in words.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn new_mark(speaking: &Speaking<'_>) -> String {
    format!(
        r#"<span class="new-mark">{ASTERISK}<span class="visually-hidden">{}</span></span>"#,
        said(speaking, "marks.new")
    )
}

/// The tournament a page is of, named on the strip beneath the pinned bar and leading to its
/// page, since a tournament's pages are often headed by a player's name or a block's rather than
/// its own. On the strip and not in the bar, so that a name of several lines scrolls away with the
/// page rather than taking that much of every screen.
#[derive(Debug, Clone, Copy)]
pub struct Tournament<'a> {
    /// Its name, as the strip shows it.
    pub name: &'a str,
    /// Where it is found, as "2026/ac/spring-open".
    pub address: &'a str,
    /// Its subtitle, in Markdown, drawn beneath its name on the same strip, or nothing where it
    /// has none.
    pub subtitle: Option<&'a str>,
}

/// The name of a page that is of no one tournament, on the strip beneath the pinned bar and
/// leading to itself, as a tournament's is: the search's and the players'.
#[derive(Debug, Clone, Copy)]
pub struct PageName<'a> {
    /// The page's name.
    pub name: &'a str,
    /// Where the page is.
    pub href: &'a str,
}

/// How what a page says is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Frame {
    /// In the white panel.
    #[default]
    Panel,
    /// On the page's own background, for a body that brings its own frame, as a dialog does.
    Bare,
}

/// Everything a page drawn in the shell is drawn with.
///
/// Who the reader is, which website the page is served as and what the site is called are asked
/// of every page rather than left to a default, because a page that forgot one would show a
/// reader who is signed in the ways in instead of their own pages, or leave a try website
/// without its banner, and nothing would say so.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a field to each thing a page shows or leaves out, as the page is asked for them"
)]
pub struct Shell<'a> {
    /// The title, which is not always what the header shows.
    pub title: &'a str,
    /// What the page says of itself for a search result and for a link shared in a message,
    /// where it has something of its own to say. Left out, the page says what the site is, which
    /// is added as the page is sent.
    pub description: Option<&'a str>,
    /// A second line in the green header. Long names wrap; they are not cut.
    pub header_title: Option<&'a str>,
    /// The tournament the page is of, where it is of one.
    pub tournament: Option<Tournament<'a>>,
    /// The dark green bar. None, rather than an empty list, when a page has nowhere to move
    /// between, though an empty list draws no bar either.
    pub sections: Option<&'a [Section]>,
    /// Where the section being read leads, as "/2026/ac/spring-open/players": by where it leads
    /// rather than what it says, since two sections can say the same, as two tests between the
    /// same teams do.
    pub current_section: Option<&'a str>,
    /// A secondary navigation of the page's own making, already escaped, drawn where the section
    /// bar is, for a page whose bar is more than a row of sections to move between.
    pub secondary: Option<&'a str>,
    /// The address of a stylesheet of the page's own, for what depends on what only the page
    /// knows, such as how many of something it has. A stylesheet the site serves, since the
    /// page's policy refuses rules written into it, and linked after the site's stylesheet, so
    /// that each of its rules wins over the site's rule for the same thing.
    pub stylesheet: Option<&'a str>,
    /// Where in the primary navigation, or in the account menu, the reader is, if anywhere.
    pub current_path: Option<&'a str>,
    /// The year the request was made in, whose tournaments the navigation leads to
    /// (`this_year_of`).
    pub this_year: i64,
    /// Which theme the reader has asked for.
    pub theme: Theme,
    /// The name of a page that is of no one tournament, where it has one.
    pub page_name: Option<PageName<'a>>,
    /// What was typed in the search box of the header, put back in it where a page is the
    /// answer to a search.
    pub search_text: Option<&'a str>,
    /// Whether the reader is signed in, which the account menu opens on.
    pub signed_in: bool,
    /// Whether the account the reader is signed in to has a password, which decides whether the
    /// account menu offers the pages that ask for it.
    pub has_password: bool,
    /// False where the site could not find out who the reader is, which leaves the account menu
    /// out rather than saying either thing about them (`account_menu.rs`).
    pub reader_known: bool,
    /// The language the page is in, and the others it could be in.
    pub speaking: Speaking<'a>,
    /// What the site is called, which is the site's own name and in no catalogue: a site serving
    /// from this repository under another name calls itself that in its bars, as it does in its
    /// emails (site.rs).
    pub site_name: &'a str,
    /// Whether the site is served as a try website, which says so on every page.
    pub try_website: bool,
    /// The path the theme and language forms return to, so a choice keeps the reader where they
    /// were.
    pub path: &'a str,
    /// How what the page says is set.
    pub frame: Frame,
    /// What the page says, already escaped.
    pub body: &'a str,
    /// Where to send a reader whose browser has scripting switched off, for a page that cannot
    /// be used without it. None for every page that can.
    pub without_scripting: Option<&'a str>,
    /// Who administers the site, which a bug is reported to. The site's assets do not carry it,
    /// since they are only the files: it is the site's setting, and is handed in with the rest.
    pub administrator_email_address: &'a str,
    /// Which version of the website this is, where it is known. Handed in for the reason the
    /// administrator's email address is.
    pub version: Option<u64>,
}

// A refresh inside noscript, which a browser acts on only when scripting is off: with it on, the
// reader stays; with it off, they are taken straight to the page that says why, before they have
// filled anything in. Sending them needs no scripting, which is the point: the one thing a page
// cannot do for a reader without scripting is run a script to notice.
fn send_away_without_scripting(path: Option<&str>) -> String {
    path.map_or_else(String::new, |path| {
        format!(
            r#"
    <noscript><meta http-equiv="refresh" content="0; url={}" /></noscript>"#,
            escape(path)
        )
    })
}

// The way home is a house and not the word, drawn inline as the magnifying glass is. Its word
// stays in the link, hidden from the eye, so that a screen reader still says "Home" and the link
// is still found by it.
const HOUSE: &str = r#"<svg class="menu-icon" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M3 11.5 12 4l9 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 10.5V20h4.5v-5.5h3V20H18v-9.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

const HOME: NavigationLink = NavigationLink {
    href: Cow::Borrowed("/"),
    words: "navigation.home",
    icon: Some(HOUSE),
};

// This year's page, which lists the year's tournaments month by month (year.feature): the home
// page lists only what is being played now or starts soon, and a tournament further off or long
// finished is found on its year's. A word and not a picture, since nothing on the site draws a
// year.
fn this_years_tournaments(this_year: i64) -> NavigationLink {
    NavigationLink {
        href: Cow::Owned(format!("/{this_year}")),
        words: "navigation.tournaments",
        icon: None,
    }
}

// After the way home and this year's tournaments, the players and help, for every reader, and the
// way to the admin for a reader who is signed in: the admin shows nothing to anybody else, so
// offering it to them would only send them to sign in. Everything to do with an account is in the
// account menu beside them rather than here, so that the bar carries one item for an account
// however many pages an account has.
const AFTER_THIS_YEAR: [NavigationLink; 2] = [
    NavigationLink {
        href: Cow::Borrowed("/players"),
        words: "tournament.players",
        icon: None,
    },
    NavigationLink {
        href: Cow::Borrowed("/help"),
        words: "navigation.help",
        icon: None,
    },
];

const SIGNED_IN_TOO: NavigationLink = NavigationLink {
    href: Cow::Borrowed("/admin/"),
    words: "navigation.admin",
    icon: None,
};

/// The primary navigation, for a reader signed in or not, with `this_year`'s tournaments.
#[must_use]
pub fn navigation(signed_in: bool, this_year: i64) -> Vec<NavigationLink> {
    let mut links = vec![HOME, this_years_tournaments(this_year)];
    links.extend(AFTER_THIS_YEAR);
    if signed_in {
        links.push(SIGNED_IN_TOO);
    }
    links
}

// Not read from a clock. A year shown that moves on its own is a year nobody decided, and this
// one is a claim about when the work was done. The years and whose claim it is are filled into
// the catalogue's words, so that a reader sees one phrase from the catalogue rather than a phrase
// with a name bolted on the end of it.
const COPYRIGHT_YEARS: &str = "2012 – 2026";
const COPYRIGHT_OWNER: &str = "Tim Murphy";

// The button donations have always been made by, so that they arrive where they always have.
const PAYPAL_BUTTON: &str = "AQ432ABTXDPYU";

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

fn menu(bar: &SiteBar<'_>, search: &str) -> String {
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

// What a page names its sections is the page's own words; the bar's own word is the one it is
// announced by to a reader who cannot see it.
fn section_bar(
    speaking: &Speaking<'_>,
    sections: Option<&[Section]>,
    current: Option<&str>,
) -> String {
    let Some(sections) = sections.filter(|sections| !sections.is_empty()) else {
        return String::new();
    };
    let items = sections
        .iter()
        .map(|section| {
            let here = if current == Some(section.href.as_str()) {
                r#" aria-current="page""#
            } else {
                ""
            };
            let tile = if section.competition {
                r#" class="section-competition""#
            } else {
                ""
            };
            // Beside the link rather than in it, so that the link is named by its words alone,
            // as every section is.
            let mark = if section.is_new {
                new_mark(speaking)
            } else {
                String::new()
            };
            format!(
                r#"          <li{tile}><a href="{}"{here}>{}</a>{mark}</li>"#,
                escape(&section.href),
                escape(&section.label)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"
    <nav class="site-sections" aria-label="{}">
      <div class="page">
        <ul>
{items}
        </ul>
      </div>
    </nav>"#,
        said(speaking, "sections.label")
    )
}

fn title_bar(title: Option<&str>) -> String {
    title.map_or_else(String::new, |title| {
        format!(
            r#"
    <div class="site-title-bar">
      <div class="page">
        <h1 class="page-title">{}</h1>
      </div>
    </div>"#,
            escape(title)
        )
    })
}

// The tournament's name, or the page's, with the tournament's subtitle beneath it, on a strip of
// the header's green beneath the pinned bar. Not in the bar itself, so that a name or a subtitle
// of several lines scrolls away with the page rather than keeping a phone's screen from what the
// page says, and the bar is the same one row on every page. One strip rather than one for each,
// so that the gap between the name and the subtitle is set in one place. A subtitle is kept with
// its markup taken out, and is drawn by a Markdown that draws none besides (markdown.rs), in case
// any was missed.
fn names_bar(tournament: Option<&Tournament<'_>>, page_name: Option<&PageName<'_>>) -> String {
    if tournament.is_none() && page_name.is_none() {
        return String::new();
    }
    let tournament_name = tournament.map_or_else(String::new, |tournament| {
        format!(
            "          <a class=\"site-tournament\" href=\"/{}\">{}</a>\n",
            escape(tournament.address),
            escape(tournament.name)
        )
    });
    let page_name = page_name.map_or_else(String::new, |page| {
        format!(
            "          <a class=\"site-page\" href=\"{}\">{}</a>\n",
            escape(page.href),
            escape(page.name)
        )
    });
    let subtitle = tournament
        .and_then(|tournament| tournament.subtitle)
        .map_or_else(String::new, |subtitle| {
            format!(
                "          <div class=\"tournament-subtitle\">\n{}          </div>\n",
                markdown_without_html(subtitle)
            )
        });
    format!(
        r#"
    <div class="site-names-bar">
      <div class="page">
        <div class="site-names-bar-inner">
{tournament_name}{page_name}{subtitle}        </div>
      </div>
    </div>"#
    )
}

const fn theme_words(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => "theme.light",
        Theme::Dark => "theme.dark",
        Theme::System => "theme.system",
    }
}

// Three submit buttons rather than a list and a Go: one press, no scripting, and the choice that
// is in force is announced rather than only shaded.
fn theme_choice(speaking: &Speaking<'_>, chosen: Theme, path: &str) -> String {
    let buttons = THEMES
        .iter()
        .map(|theme| {
            let current = if *theme == chosen {
                r#" aria-current="true""#
            } else {
                ""
            };
            format!(
                r#"            <button type="submit" name="theme" value="{}"{current}>{}</button>"#,
                theme.name(),
                said(speaking, theme_words(*theme))
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"          <form class="theme" method="post" action="/theme">
            <span id="theme-label">{}</span>
            <input type="hidden" name="return" value="{}" />
            <span class="theme-options" role="group" aria-labelledby="theme-label">
{buttons}
            </span>
          </form>"#,
        said(speaking, "theme.label"),
        escape(path)
    )
}

// A list in the footer, and a button beside it that makes the choice. Without scripting a list
// cannot send itself when it changes, and one that did would leave a keyboard reader choosing
// whatever they passed on the way down.
//
// Each language is listed by its own name, in its own language, because that is how a reader
// looks for theirs; the lang on each says so to a screen reader. The list opens on the language
// in force. Only where there is a choice to make: a site in one language offers nothing.
//
// The label sits on the list's top border, where a field's label goes once something is typed in
// it: a list always holds a choice, so its label is never anywhere else.
fn language_choice(speaking: &Speaking<'_>, path: &str) -> String {
    if speaking.offered.len() < 2 {
        return String::new();
    }
    let options = speaking
        .offered
        .iter()
        .map(|language| {
            let current = if language.tag == speaking.language.tag {
                " selected"
            } else {
                ""
            };
            format!(
                r#"              <option value="{tag}" lang="{tag}"{}{current}>{}</option>"#,
                name_direction_attribute(language),
                escape(language.name),
                tag = escape(language.tag),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"
          <form class="language" method="post" action="/language">
            <input type="hidden" name="return" value="{}" />
            <span class="language-box">
              <label for="language-choice">{}</label>
              <select id="language-choice" name="language">
{options}
              </select>
            </span>
            <button type="submit">{}</button>
          </form>"#,
        escape(path),
        said(speaking, "language.label"),
        said(speaking, "language.choose")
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

/// What the footer needs of the page it is drawn on.
#[derive(Debug, Clone, Copy)]
pub struct SiteFooter<'a> {
    /// The language the page is in, and the others it could be in.
    pub speaking: Speaking<'a>,
    /// What the site is called.
    pub site_name: &'a str,
    /// Which theme the reader has asked for.
    pub theme: Theme,
    /// The path the theme and language forms return to.
    pub path: &'a str,
    /// Whether the site is served as a try website, which offers none of putting itself on a
    /// home screen.
    pub try_website: bool,
    /// Who administers the site, which a bug is reported to.
    pub administrator_email_address: &'a str,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
}

/// `text` as JavaScript's encodeURIComponent writes it, which the subject of a report is
/// written with, and the path a page sends a reader back to: every byte of it
/// percent-encoded but the letters, the digits and the few marks that are never anything but
/// themselves in an address.
pub(crate) fn encoded_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

// A new email to the administrator about a bug, already headed with which site and which build
// it is about, so that whoever reads it need not ask. The subject is not in the reader's
// language, since it is the administrator who reads it, and has no number where the site has no
// version.
fn bug_report(footer: &SiteFooter<'_>) -> String {
    let version = footer.version.map(|version| version.to_string());
    let subject = [Some(footer.site_name), version.as_deref(), Some("Bug")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "mailto:{}?subject={}",
        footer.administrator_email_address,
        encoded_component(&subject)
    )
}

// A new email to the administrator from a reader with a question, headed with which site it is
// about. The subject is the administrator's to read, as a bug report's is, and so not in the
// reader's language.
fn enquiry(footer: &SiteFooter<'_>) -> String {
    format!(
        "mailto:{}?subject={}",
        footer.administrator_email_address,
        encoded_component(&format!("{} Enquiry", footer.site_name))
    )
}

// Where the owner's name goes in the copyright line, as said in the reader's language, before the
// name is made a link: a mark no phrase holds and escaping leaves as it is, so that the link is
// put in after the words around it are escaped, and is not escaped itself.
const OWNER_MARK: &str = "\0owner\0";

// The copyright line, with its owner, who administers the site, a link that writes to them. The
// link is named by what it does as well as by whom, since the name alone does not say that it
// opens an email, and the name is in the words it is named by, so that a reader who says what they
// see can follow it. Every mark is replaced, should a language name the owner twice, so that none
// is left in the page.
fn copyright(footer: &SiteFooter<'_>) -> String {
    let write_to = escape(&footer.speaking.say(
        "footer.writeToOwner",
        &HashMap::from([("owner", COPYRIGHT_OWNER)]),
    ));
    let said = footer.speaking.say(
        "footer.copyright",
        &HashMap::from([("years", COPYRIGHT_YEARS), ("owner", OWNER_MARK)]),
    );
    escape(&said).replace(
        OWNER_MARK,
        &format!(
            r#"<a href="{}" aria-label="{write_to}" title="{write_to}">{}</a>"#,
            escape(&enquiry(footer)),
            escape(COPYRIGHT_OWNER)
        ),
    )
}

/// The footer. The admin's page draws it too, for the reason it draws the header.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn site_footer(footer: &SiteFooter<'_>) -> String {
    let speaking = &footer.speaking;
    let plea = speaking.say(
        "footer.plea",
        &HashMap::from([("siteName", footer.site_name)]),
    );
    let version = footer.version.map_or_else(String::new, |version| {
        format!(
            r#"
          <p class="site-version">v{version}</p>"#
        )
    });
    // A try website offers none of putting itself on a home screen.
    let install = if footer.try_website {
        String::new()
    } else {
        install_offer(speaking)
    };
    format!(
        r#"
    <footer class="site-footer">
      <div class="page">
        <div class="site-footer-bar">
        <form
          class="donate"
          action="https://www.paypal.com/cgi-bin/webscr"
          method="post"
          target="_top"
        >
          <input type="hidden" name="cmd" value="_s-xclick" />
          <input type="hidden" name="hosted_button_id" value="{PAYPAL_BUTTON}" />
          <button type="submit">{}</button>
        </form>
        <p>{}</p>
          <p class="copyright">{}</p>{version}
        </div>
        <div class="site-footer-links">
          <a href="/privacy">{}</a>
          <a href="/terms-of-use">{}</a>
          <a class="report-bug" href="{}">{}</a>{install}
        </div>
        <div class="site-footer-theme">
{}{}
        </div>
      </div>
    </footer>"#,
        said(speaking, "footer.donate"),
        escape(&plea),
        copyright(footer),
        said(speaking, "footer.privacy"),
        said(speaking, "footer.termsOfUse"),
        escape(&bug_report(footer)),
        said(speaking, "footer.reportBug"),
        theme_choice(speaking, footer.theme, footer.path),
        language_choice(speaking, footer.path),
    )
}

// What the page is and which site it is on, with the site's name last so that the part that
// tells pages apart is what a narrow tab or a search result shows first. The home page is the
// site, and says only that.
fn title_of(shell: &Shell<'_>) -> String {
    if shell.title == shell.site_name {
        shell.title.to_owned()
    } else {
        format!("{} — {}", shell.title, shell.site_name)
    }
}

// Cloudflare's web analytics, which counts the pages read. In the shell so that every page of
// the public site is counted, and not in the admin, which draws its own page and so is left out
// without being asked. The token names the site to Cloudflare and is not a secret: it is sent to
// every reader's browser by the script itself.
const WEB_ANALYTICS: &str = r#"
    <script type="module" src="https://static.cloudflareinsights.com/beacon.min.js" data-cf-beacon='{"token": "e5c9fe0f3518475ab45bdce40da2bcaf"}'></script>"#;

/// The page, drawn in the shell, as HTML.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the Markdown it draws holds markup that does not begin with a tag, as `markdown_without_html`
/// says, which is never so in practice.
#[must_use]
pub fn render(assets: &Assets, shell: &Shell<'_>) -> String {
    let speaking = &shell.speaking;
    let theme = match shell.theme {
        Theme::System => String::new(),
        chosen => format!(r#" data-theme="{}""#, chosen.name()),
    };
    let description = shell.description.map_or_else(String::new, |description| {
        format!(
            r#"
    <meta name="description" content="{}" />"#,
            escape(description)
        )
    });
    let own_stylesheet = shell.stylesheet.map_or_else(String::new, |address| {
        format!(
            r#"
    <link rel="stylesheet" href="{}" />"#,
            escape(address)
        )
    });
    let banner = if shell.try_website {
        try_website_banner(speaking, shell.site_name)
    } else {
        String::new()
    };
    let bar = site_bar(&SiteBar {
        account: AccountMenu {
            speaking: shell.speaking,
            signed_in: shell.signed_in,
            has_password: shell.has_password,
            reader_known: shell.reader_known,
            current_path: shell.current_path,
        },
        site_name: shell.site_name,
        search_text: shell.search_text,
        with_search: true,
        this_year: shell.this_year,
    });
    let beneath = shell.secondary.map_or_else(
        || section_bar(speaking, shell.sections, shell.current_section),
        str::to_owned,
    );
    let body = match shell.frame {
        Frame::Bare => shell.body.to_owned(),
        Frame::Panel => format!(
            r#"        <div class="panel stack">
{}
        </div>"#,
            shell.body
        ),
    };
    let footer = site_footer(&SiteFooter {
        speaking: shell.speaking,
        site_name: shell.site_name,
        theme: shell.theme,
        path: shell.path,
        try_website: shell.try_website,
        administrator_email_address: shell.administrator_email_address,
        version: shell.version,
    });

    format!(
        r#"<!doctype html>
<html lang="{}"{}{theme}>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
{TEXT_SIZE_SCRIPT}    <title>{}</title>{description}{}
    <link rel="stylesheet" href="{}" />{own_stylesheet}{WEB_ANALYTICS}
  </head>
  <body>{banner}{bar}{}{}{beneath}
    <main id="content">
      <div class="page">
{body}
      </div>
    </main>{footer}
  </body>
</html>
"#,
        escape(speaking.language.tag),
        direction_attribute(speaking.language),
        escape(&title_of(shell)),
        send_away_without_scripting(shell.without_scripting),
        escape(&assets.url("site.css")),
        names_bar(shell.tournament.as_ref(), shell.page_name.as_ref()),
        title_bar(shell.header_title),
    )
}
