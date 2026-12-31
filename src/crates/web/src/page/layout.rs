//! The shape of every page the public side serves: green header, optional section bar, content
//! in a white panel, green footer (layout.feature). Error pages use it too, because a page that
//! cannot be found is still a page of this site.
//!
//! It is given everything it draws, who the reader is, their language and theme, the website
//! the page is served as, and reads no request itself, so that whatever decides each of those
//! decides it once, for the page, and the shell cannot be asked to draw a page it was not told
//! enough about.

// The parts of the page, a module for each.
mod choices;
mod footer;
mod header;
mod navigation_links;
mod page_bars;

pub(crate) use footer::encoded_component;
pub use footer::{SiteFooter, site_footer};
pub(crate) use header::{MENU_SCRIPT, SEARCH_SCRIPT};
pub use header::{SiteBar, site_bar, try_website_banner};
pub use navigation_links::navigation;

use std::borrow::Cow;
use std::collections::HashMap;

use crate::languages::page_words::{Speaking, direction_attribute};
use crate::page::account_menu::AccountMenu;
use crate::page::sent_once_script::SENT_ONCE_SCRIPT;
use crate::page::text_size_script::TEXT_SIZE_SCRIPT;
use crate::page::theme::Theme;
use crate::serving::assets::Assets;
use crate::writing::escape::escape;
use navigation_links::send_away_without_scripting;
use page_bars::{names_bar, section_bar, title_bar};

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
{TEXT_SIZE_SCRIPT}{SENT_ONCE_SCRIPT}    <title>{}</title>{description}{}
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
