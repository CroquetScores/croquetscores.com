//! The steps of `layout.feature`, carried out against `src/crates/web/src/page/layout.rs` and what
//! it is made of: `account_menu.rs`, `text_size_script.rs` and the offer to install the site in
//! `web_app_manifest.rs`. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
use crate::drawn;

// The steps of each part of the page, named for the layout under names nothing beneath uses, since
// the check that nothing beneath names the web tier (layers.feature) counts a module of the web
// tier's files as the web tier's. They are this file's own, and stand on what it has, so they are
// its modules and not the runner's.
#[path = "support/layout/account.rs"]
mod layout_of_account;
#[path = "support/layout/footer.rs"]
mod layout_of_footer;
#[path = "support/layout/header.rs"]
mod layout_of_header;
#[path = "support/layout/navigation.rs"]
mod layout_of_navigation;
#[path = "support/layout/page.rs"]
mod layout_of_page;
#[path = "support/layout/sections.rs"]
mod layout_of_sections;

use std::path::PathBuf;
use std::sync::LazyLock;

use croquetscores_web::languages::page_words::{Language, Speaking, speaking_in};
use croquetscores_web::languages::{
    afrikaans::AFRIKAANS, czech::CZECH, egyptian::EGYPTIAN, english::ENGLISH, german::GERMAN,
    greek::GREEK, latvian::LATVIAN, norwegian::NORWEGIAN, portuguese::PORTUGUESE, spanish::SPANISH,
    swedish::SWEDISH, welsh::WELSH,
};
use croquetscores_web::page::account_menu::AccountMenu;
use croquetscores_web::page::layout::{
    Frame, PageName, Section, Shell, SiteBar, SiteFooter, Tournament, new_mark, render, site_bar,
    site_footer,
};
use croquetscores_web::page::theme::Theme;
use croquetscores_web::serving::assets::{Assets, read_assets};
use cucumber::{World, given, when};
use drawn::{selector, words_of};
use scraper::{ElementRef, Html};

/// Every language the site offers, by what the steps call it, which is its name in English.
static EVERY_LANGUAGE: LazyLock<Vec<(&'static str, Language)>> = LazyLock::new(|| {
    vec![
        ("English", ENGLISH.clone()),
        ("Afrikaans", AFRIKAANS.clone()),
        ("Czech", CZECH.clone()),
        ("Egyptian", EGYPTIAN.clone()),
        ("German", GERMAN.clone()),
        ("Greek", GREEK.clone()),
        ("Latvian", LATVIAN.clone()),
        ("Norwegian", NORWEGIAN.clone()),
        ("Portuguese", PORTUGUESE.clone()),
        ("Spanish", SPANISH.clone()),
        ("Swedish", SWEDISH.clone()),
        ("Welsh", WELSH.clone()),
    ]
});

static OFFERED: LazyLock<Vec<Language>> = LazyLock::new(|| {
    EVERY_LANGUAGE
        .iter()
        .map(|(_, language)| language.clone())
        .collect()
});

static ENGLISH_ALONE: LazyLock<Vec<Language>> = LazyLock::new(|| vec![ENGLISH.clone()]);

/// The site's files, which are a stylesheet for the shell to name and nothing more. Real ones, in
/// a folder of their own, read as the site reads its own, so that the stylesheet is named by the
/// address the site would give it.
static ASSETS: LazyLock<Assets> = LazyLock::new(|| {
    let folder: PathBuf =
        std::env::temp_dir().join(format!("layout-assets-{}", std::process::id()));
    // An earlier run that was stopped before it tidied up, and was given the same number by the
    // machine, may have left one of this name behind.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    std::fs::write(folder.join("site.css"), "body { margin: 0; }").expect("a stylesheet written");
    let assets = read_assets(&folder).expect("the files read");
    let _ = std::fs::remove_dir_all(&folder);
    assets
});

/// What a page of the scenarios' own has given its own navigation.
const OWN_NAVIGATION: &str =
    r#"<nav class="own-navigation"><a href="/elsewhere">Elsewhere</a></nav>"#;

/// A page as a scenario sets it out, and what was drawn of it.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own"
)]
#[derive(Debug, World)]
struct Page {
    title: String,
    site_name: String,
    description: Option<String>,
    header_title: Option<String>,
    tournament: Option<(String, String)>,
    subtitle: Option<String>,
    sections: Option<Vec<Section>>,
    current_section: Option<String>,
    secondary: Option<String>,
    stylesheet: Option<String>,
    current_path: Option<String>,
    theme: Theme,
    named: Option<(String, String)>,
    search_text: Option<String>,
    signed_in: bool,
    has_password: bool,
    reader_known: bool,
    language: &'static str,
    english_alone: bool,
    try_website: bool,
    path: String,
    frame: Frame,
    body: String,
    without_scripting: Option<String>,
    administrator_email_address: String,
    version: Option<u64>,
    this_year: i64,
    drawn: Option<String>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            title: String::new(),
            site_name: "Croquet Scores".to_owned(),
            description: None,
            header_title: None,
            tournament: None,
            subtitle: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: None,
            theme: Theme::System,
            named: None,
            search_text: None,
            signed_in: false,
            // An account has a password unless a scenario says it has none, as most have.
            has_password: true,
            reader_known: true,
            language: "English",
            english_alone: false,
            try_website: false,
            path: "/".to_owned(),
            frame: Frame::Panel,
            body: String::new(),
            without_scripting: None,
            administrator_email_address: "admin@example.com".to_owned(),
            version: None,
            // A year of the scenarios' own rather than the machine's, so that what a link leads
            // to does not move with the calendar.
            this_year: 2026,
            drawn: None,
        }
    }
}

impl Page {
    fn speaking(&self) -> Speaking<'static> {
        let offered: &'static [Language] = if self.english_alone {
            &ENGLISH_ALONE
        } else {
            &OFFERED
        };
        let at = EVERY_LANGUAGE
            .iter()
            .position(|(name, _)| *name == self.language)
            .unwrap_or_else(|| panic!("No language is called {}.", self.language));
        speaking_in(&OFFERED[at], offered)
    }

    fn account(&self) -> AccountMenu<'_> {
        AccountMenu {
            speaking: self.speaking(),
            signed_in: self.signed_in,
            has_password: self.has_password,
            reader_known: self.reader_known,
            current_path: self.current_path.as_deref(),
        }
    }

    fn footer(&self) -> SiteFooter<'_> {
        SiteFooter {
            speaking: self.speaking(),
            site_name: &self.site_name,
            theme: self.theme,
            path: &self.path,
            try_website: self.try_website,
            administrator_email_address: &self.administrator_email_address,
            version: self.version,
        }
    }

    /// The section of the page labelled `label`.
    ///
    /// # Panics
    ///
    /// Where the page has no section labelled `label`.
    fn section(&mut self, label: &str) -> &mut Section {
        self.sections
            .iter_mut()
            .flatten()
            .find(|section| section.label == label)
            .unwrap_or_else(|| panic!("The page has no section {label}."))
    }

    /// What was drawn, read as a browser reads it, so that a step asks what is there and not
    /// where a space falls in the markup.
    ///
    /// # Panics
    ///
    /// Where nothing has been drawn.
    fn drawn(&self) -> Html {
        let drawn = self.drawn.as_deref().expect("Nothing has been drawn.");
        if drawn.starts_with("<!doctype") {
            Html::parse_document(drawn)
        } else {
            Html::parse_fragment(drawn)
        }
    }
}

/// Every element of `drawn` that `css` finds.
///
/// # Panics
///
/// As `selector` does: where `css` is not a selector.
fn every<'a>(drawn: &'a Html, css: &str) -> Vec<ElementRef<'a>> {
    drawn.select(&selector(css)).collect()
}

/// The one element of `drawn` that `css` finds.
///
/// # Panics
///
/// Where `css` does not find exactly one element, or is not a selector.
fn the<'a>(drawn: &'a Html, css: &str) -> ElementRef<'a> {
    let found = every(drawn, css);
    assert_eq!(found.len(), 1, "There is not one {css}.");
    found[0]
}

/// Checks that `css` finds nothing in `drawn`.
///
/// # Panics
///
/// Where `css` finds something, or is not a selector.
fn none(drawn: &Html, css: &str) {
    assert_eq!(every(drawn, css).len(), 0, "There is a {css}.");
}

/// The one of the elements `css` finds that says `words`.
///
/// # Panics
///
/// Where none of the elements `css` finds says `words`, or `css` is not a selector.
fn saying<'a>(drawn: &'a Html, css: &str, words: &str) -> ElementRef<'a> {
    every(drawn, css)
        .into_iter()
        .find(|element| words_of(*element) == words)
        .unwrap_or_else(|| panic!("No {css} says {words}."))
}

/// Whether one of the elements `css` finds says `words`.
///
/// # Panics
///
/// As `selector` does: where `css` is not a selector.
fn says(drawn: &Html, css: &str, words: &str) -> bool {
    every(drawn, css)
        .into_iter()
        .any(|element| words_of(element) == words)
}

fn attribute<'a>(element: ElementRef<'a>, name: &str) -> Option<&'a str> {
    element.value().attr(name)
}

/// Where an element comes among every element of the page, which is the order a reader meets them
/// in.
///
/// # Panics
///
/// As `the` does: where `css` does not find exactly one element, or is not a selector.
fn place(drawn: &Html, css: &str) -> usize {
    let found = the(drawn, css);
    drawn
        .root_element()
        .descendants()
        .position(|node| node.id() == found.id())
        .expect("An element found is in the page.")
}
// Given ------------------------------------------------------------------------------------

#[given(expr = "a page titled {string}")]
fn a_page_titled(page: &mut Page, title: String) {
    page.title = title;
}

#[given(expr = "the site is called {string}")]
fn the_site_is_called(page: &mut Page, name: String) {
    page.site_name = name;
}

#[given(expr = "the page says of itself {string}")]
fn the_page_says_of_itself(page: &mut Page, description: String) {
    page.description = Some(description);
}

/// Sets the page in the language the steps call `language`.
///
/// # Panics
///
/// Where the site offers no language called `language`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the page is in {word}")]
fn the_page_is_in(page: &mut Page, language: String) {
    page.language = EVERY_LANGUAGE
        .iter()
        .map(|(name, _)| *name)
        .find(|name| *name == language)
        .unwrap_or_else(|| panic!("No language is called {language}."));
}

#[given("the site offers English alone")]
fn the_site_offers_english_alone(page: &mut Page) {
    page.english_alone = true;
}

/// Has the reader chosen the theme called `theme`.
///
/// # Panics
///
/// Where no theme is called `theme`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader has chosen the theme {string}")]
fn the_reader_has_chosen_the_theme(page: &mut Page, theme: String) {
    page.theme = match theme.as_str() {
        "light" => Theme::Light,
        "dark" => Theme::Dark,
        "system" => Theme::System,
        other => panic!("No theme is called {other}."),
    };
}

#[given(expr = "the page has a stylesheet of its own at {string}")]
fn the_page_has_a_stylesheet_of_its_own_at(page: &mut Page, address: String) {
    page.stylesheet = Some(address);
}

#[given(expr = "the page sends a reader without scripting to {string}")]
fn the_page_sends_a_reader_without_scripting_to(page: &mut Page, path: String) {
    page.without_scripting = Some(path);
}

#[given(expr = "the page says {string}")]
fn the_page_says(page: &mut Page, body: String) {
    page.body = body;
}

#[given("the page brings its own frame")]
fn the_page_brings_its_own_frame(page: &mut Page) {
    page.frame = Frame::Bare;
}

#[given(expr = "the page is of the tournament {string} found at {string}")]
fn the_page_is_of_the_tournament(page: &mut Page, name: String, address: String) {
    page.tournament = Some((name, address));
}

#[given(expr = "the tournament's subtitle is {string}")]
fn the_tournaments_subtitle_is(page: &mut Page, subtitle: String) {
    page.subtitle = Some(subtitle);
}

#[given(expr = "the page is named {string} leading to {string}")]
fn the_page_is_named(page: &mut Page, name: String, href: String) {
    page.named = Some((name, href));
}

#[given(expr = "the page is headed {string}")]
fn the_page_is_headed(page: &mut Page, title: String) {
    page.header_title = Some(title);
}

#[given("the reader is signed in")]
fn the_reader_is_signed_in(page: &mut Page) {
    page.signed_in = true;
}

#[given("the reader's account has no password")]
fn the_readers_account_has_no_password(page: &mut Page) {
    page.has_password = false;
}

#[given("the site could not tell who the reader is")]
fn the_site_could_not_tell_who_the_reader_is(page: &mut Page) {
    page.reader_known = false;
}

#[given(expr = "the page is {string} in the navigation")]
fn the_page_is_in_the_navigation(page: &mut Page, path: String) {
    page.current_path = Some(path);
}

#[given(expr = "this year is {int}")]
fn this_year_is(page: &mut Page, year: i64) {
    page.this_year = year;
}

#[given(expr = "the page answers a search for {string}")]
fn the_page_answers_a_search_for(page: &mut Page, searched: String) {
    page.search_text = Some(searched);
}

#[given(expr = "the page has the section {string} leading to {string}")]
fn the_page_has_the_section(page: &mut Page, label: String, href: String) {
    page.sections.get_or_insert_default().push(Section {
        href,
        label,
        ..Section::default()
    });
}

#[given("the page has no sections to move between")]
fn the_page_has_no_sections_to_move_between(page: &mut Page) {
    page.sections = Some(Vec::new());
}

#[given(expr = "the section being read leads to {string}")]
fn the_section_being_read_leads_to(page: &mut Page, href: String) {
    page.current_section = Some(href);
}

/// Makes the section labelled `label` a competition.
///
/// # Panics
///
/// As `Page::section` does: where the page has no section labelled `label`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the section {string} is a competition")]
fn the_section_is_a_competition(page: &mut Page, label: String) {
    page.section(&label).competition = true;
}

/// Marks the section labelled `label` as holding something new to the reader.
///
/// # Panics
///
/// As `Page::section` does: where the page has no section labelled `label`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the section {string} holds something new")]
fn the_section_holds_something_new(page: &mut Page, label: String) {
    page.section(&label).is_new = true;
}

#[given("the page has a navigation of its own")]
fn the_page_has_a_navigation_of_its_own(page: &mut Page) {
    page.secondary = Some(OWN_NAVIGATION.to_owned());
}

#[given("the site is served as a try website")]
fn the_site_is_served_as_a_try_website(page: &mut Page) {
    page.try_website = true;
}

#[given(expr = "the site's version is {int}")]
fn the_sites_version_is(page: &mut Page, version: u64) {
    page.version = Some(version);
}

#[given("the site has no version")]
fn the_site_has_no_version(page: &mut Page) {
    page.version = None;
}

#[given(expr = "the administrator's email address is {string}")]
fn the_administrators_email_address_is(page: &mut Page, address: String) {
    page.administrator_email_address = address;
}

#[given(expr = "the page is found at {string}")]
fn the_page_is_found_at(page: &mut Page, path: String) {
    page.path = path;
}

// When -------------------------------------------------------------------------------------

/// Draws the page in the shell, as the site draws every page.
///
/// # Panics
///
/// Where the page's language, and the one it falls back to, have no words for something the page
/// says, as `Speaking::say` does, or the scenarios' stylesheet cannot be written or read.
#[when("the page is drawn")]
fn the_page_is_drawn(page: &mut Page) {
    let tournament = page.tournament.as_ref().map(|(name, address)| Tournament {
        name,
        address,
        subtitle: page.subtitle.as_deref(),
    });
    let shell = Shell {
        title: &page.title,
        description: page.description.as_deref(),
        header_title: page.header_title.as_deref(),
        tournament,
        sections: page.sections.as_deref(),
        current_section: page.current_section.as_deref(),
        secondary: page.secondary.as_deref(),
        stylesheet: page.stylesheet.as_deref(),
        current_path: page.current_path.as_deref(),
        this_year: page.this_year,
        theme: page.theme,
        page_name: page
            .named
            .as_ref()
            .map(|(name, href)| PageName { name, href }),
        search_text: page.search_text.as_deref(),
        signed_in: page.signed_in,
        has_password: page.has_password,
        reader_known: page.reader_known,
        speaking: page.speaking(),
        site_name: &page.site_name,
        try_website: page.try_website,
        path: &page.path,
        frame: page.frame,
        body: &page.body,
        without_scripting: page.without_scripting.as_deref(),
        administrator_email_address: &page.administrator_email_address,
        version: page.version,
    };
    page.drawn = Some(render(&ASSETS, &shell));
}

/// Draws the mark of something new on its own.
///
/// # Panics
///
/// Where the page's language, and the one it falls back to, have no words for something the mark
/// says, as `Speaking::say` does.
#[when("the mark of something new is drawn")]
fn the_mark_of_something_new_is_drawn(page: &mut Page) {
    page.drawn = Some(new_mark(&page.speaking()));
}

/// Draws the header on its own, with no search in it.
///
/// # Panics
///
/// Where the page's language, and the one it falls back to, have no words for something the header
/// says, as `Speaking::say` does.
#[when("the header is drawn alone without the search")]
fn the_header_is_drawn_alone_without_the_search(page: &mut Page) {
    let bar = SiteBar {
        account: page.account(),
        site_name: &page.site_name,
        search_text: None,
        with_search: false,
        this_year: page.this_year,
    };
    page.drawn = Some(site_bar(&bar));
}

/// Draws the footer on its own.
///
/// # Panics
///
/// Where the page's language, and the one it falls back to, have no words for something the footer
/// says, as `Speaking::say` does.
#[when("the footer is drawn alone")]
fn the_footer_is_drawn_alone(page: &mut Page) {
    page.drawn = Some(site_footer(&page.footer()));
}
/// What the runner carries out of these steps: `layout.feature`, by a world that needs no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Page>("specs/web-units/page/layout.feature")
}
