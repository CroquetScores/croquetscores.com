//! The steps of `layout.feature`, carried out against `src/crates/web/src/layout.rs` and what it
//! is made of: `account_menu.rs`, `text_size_script.rs` and the offer to install the site in
//! `web_app_manifest.rs`. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
use crate::drawn;

use std::path::PathBuf;
use std::sync::LazyLock;

use croquetscores_web::account_menu::AccountMenu;
use croquetscores_web::assets::{Assets, read_assets};
use croquetscores_web::language::{Language, Speaking, speaking_in};
use croquetscores_web::languages::{
    afrikaans::AFRIKAANS, czech::CZECH, egyptian::EGYPTIAN, english::ENGLISH, german::GERMAN,
    greek::GREEK, latvian::LATVIAN, norwegian::NORWEGIAN, portuguese::PORTUGUESE, spanish::SPANISH,
    swedish::SWEDISH, welsh::WELSH,
};
use croquetscores_web::layout::{
    Frame, PageName, Section, Shell, SiteBar, SiteFooter, Tournament, new_mark, render, site_bar,
    site_footer,
};
use croquetscores_web::text_size_script::TEXT_SIZE_SCRIPT;
use croquetscores_web::theme::Theme;
use cucumber::{World, given, then, when};
use drawn::{selector, words_of};
use scraper::{ElementRef, Html};
use url::Url;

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

// The page as a whole ----------------------------------------------------------------------

/// Checks that the page's title is `title`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one title in its head, or it is not
/// `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's title is {string}")]
fn the_pages_title_is(page: &mut Page, title: String) {
    assert_eq!(
        the(&page.drawn(), "head title").text().collect::<String>(),
        title
    );
}

/// Checks that the page's description is `description`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one description in its head, or it is
/// not `description`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page describes itself as {string}")]
fn the_page_describes_itself_as(page: &mut Page, description: String) {
    let drawn = page.drawn();
    let meta = the(&drawn, r#"head meta[name="description"]"#);
    assert_eq!(attribute(meta, "content"), Some(description.as_str()));
}

/// Checks that the page has no description.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a description.
#[then("the page has no description")]
fn the_page_has_no_description(page: &mut Page) {
    none(&page.drawn(), r#"meta[name="description"]"#);
}

/// Checks that the page says it is in the language tagged `tag`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not say it is
/// in `tag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's language is {string}")]
fn the_pages_language_is(page: &mut Page, tag: String) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "lang"), Some(tag.as_str()));
}

/// Checks that the page says it is written right to left.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not say it is
/// written right to left.
#[then("the page is written right to left")]
fn the_page_is_written_right_to_left(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), Some("rtl"));
}

/// Checks that the page leaves its direction to the language it is in.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it says what
/// direction it is written in.
#[then("the page says nothing of its direction")]
fn the_page_says_nothing_of_its_direction(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), None);
}

/// Checks that the page names the theme `theme`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it does not name
/// `theme`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page's theme is {string}")]
fn the_pages_theme_is(page: &mut Page, theme: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "html"), "data-theme"),
        Some(theme.as_str())
    );
}

/// Checks that the page names no theme, leaving it to the reader's system.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one document, or it names a theme.
#[then("the page names no theme")]
fn the_page_names_no_theme(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "data-theme"), None);
}

/// Checks that the page names the site's stylesheet by the address the site gives it.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one stylesheet in its head, or it is
/// not the site's.
#[then("the page is drawn with the site's stylesheet")]
fn the_page_is_drawn_with_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    let link = the(&drawn, r#"head link[rel="stylesheet"]"#);
    assert_eq!(
        attribute(link, "href"),
        Some(ASSETS.url("site.css").as_str())
    );
}

/// The stylesheets the page links in its head other than the site's, in the order it links them.
fn own_stylesheets(drawn: &Html) -> Vec<ElementRef<'_>> {
    let sites = ASSETS.url("site.css");
    every(drawn, r#"head link[rel="stylesheet"]"#)
        .into_iter()
        .filter(|link| attribute(*link, "href") != Some(sites.as_str()))
        .collect()
}

/// Checks that the page links the stylesheet at `address`, besides the site's.
///
/// # Panics
///
/// Where nothing has been drawn, or the page links no stylesheet of its own but the one at
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page links the stylesheet {string}")]
fn the_page_links_the_stylesheet(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let linked: Vec<_> = own_stylesheets(&drawn)
        .into_iter()
        .filter_map(|link| attribute(link, "href"))
        .collect();
    assert_eq!(linked, [address.as_str()]);
}

/// Checks that the page's own stylesheet comes after the site's, so that its rules win.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not one stylesheet of its own besides the site's,
/// or its own comes first.
#[then("the page's own stylesheet comes after the site's stylesheet")]
fn the_pages_own_stylesheet_comes_after_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    let links = every(&drawn, r#"head link[rel="stylesheet"]"#);
    let own = own_stylesheets(&drawn);
    assert_eq!(own.len(), 1, "The page has not one stylesheet of its own.");
    let sites = ASSETS.url("site.css");
    let at = |wanted: Option<&str>| {
        links
            .iter()
            .position(|link| attribute(*link, "href") == wanted)
            .expect("The stylesheet is linked.")
    };
    assert!(at(attribute(own[0], "href")) > at(Some(sites.as_str())));
}

/// Checks that the page has no rules written into it, which its policy would refuse.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a style element.
#[then("the page has no rules written into it")]
fn the_page_has_no_rules_written_into_it(page: &mut Page) {
    none(&page.drawn(), "style");
}

/// Checks that the page links no stylesheet but the site's.
///
/// # Panics
///
/// Where nothing has been drawn, or the page links another stylesheet.
#[then("the page links no stylesheet of its own")]
fn the_page_links_no_stylesheet_of_its_own(page: &mut Page) {
    assert_eq!(own_stylesheets(&page.drawn()).len(), 0);
}

/// Checks that the page's head has the script that sizes the text to the reader's choice.
///
/// # Panics
///
/// Where nothing has been drawn, or no script in the head is the one that sizes the text.
#[then("the head has the script that sizes the text")]
fn the_head_has_the_script_that_sizes_the_text(page: &mut Page) {
    let script = Html::parse_fragment(TEXT_SIZE_SCRIPT);
    let sizing = the(&script, "script").text().collect::<String>();
    let drawn = page.drawn();
    assert!(
        every(&drawn, "head script")
            .into_iter()
            .any(|script| script.text().collect::<String>() == sizing),
        "The head has no script that sizes the text."
    );
}

/// Checks that the page loads the web analytics.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one script that loads the web
/// analytics.
#[then("the page carries the web analytics")]
fn the_page_carries_the_web_analytics(page: &mut Page) {
    the(
        &page.drawn(),
        r#"script[src="https://static.cloudflareinsights.com/beacon.min.js"]"#,
    );
}

// What is in a noscript is read as words by a parser that runs scripts, as a browser with
// scripting does, so it is read again as markup.
/// Checks that a reader without scripting is sent on to `path` at once.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one noscript in its head, or it does
/// not hold exactly one refresh, or the refresh does not send the reader to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a reader without scripting is sent to {string}")]
fn a_reader_without_scripting_is_sent_to(page: &mut Page, path: String) {
    let drawn = page.drawn();
    let inside = Html::parse_fragment(&the(&drawn, "head noscript").text().collect::<String>());
    let refresh = the(&inside, r#"meta[http-equiv="refresh"]"#);
    assert_eq!(
        attribute(refresh, "content"),
        Some(format!("0; url={path}").as_str())
    );
}

/// Checks that the page sends a reader without scripting nowhere.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a noscript.
#[then("a reader without scripting is sent nowhere")]
fn a_reader_without_scripting_is_sent_nowhere(page: &mut Page) {
    none(&page.drawn(), "noscript");
}

/// Checks that the page's panel says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one panel in its main part, or it does
/// not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the panel says {string}")]
fn the_panel_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main .panel")), words);
}

/// Checks that the page has no panel.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a panel.
#[then("the page has no panel")]
fn the_page_has_no_panel(page: &mut Page) {
    none(&page.drawn(), ".panel");
}

/// Checks that the page's content says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one main content, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the content says {string}")]
fn the_content_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main#content")), words);
}

/// Checks that the panel has emphasis on `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or nothing emphasised in the panel says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the panel has emphasis on {string}")]
fn the_panel_has_emphasis_on(page: &mut Page, words: String) {
    assert!(says(&page.drawn(), "main .panel em", &words));
}

// The header -------------------------------------------------------------------------------

/// Checks that the site's name in the header is `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one site's name in the header, or it
/// is not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's name in the header is {string}")]
fn the_sites_name_in_the_header_is(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), "header.site-bar a.site-name")),
        name
    );
}

/// Checks that the site's name in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one site's name in the header, or it
/// does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's name in the header leads to {string}")]
fn the_sites_name_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let name = the(&drawn, "header.site-bar a.site-name");
    assert_eq!(attribute(name, "href"), Some(address.as_str()));
}

/// Checks that the link past the header says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one link past the header, or it does
/// not say `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's way past it says {string}")]
fn the_headers_way_past_it_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "a.skip-link")), words);
}

/// Checks that the link past the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one link past the header, or it does
/// not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's way past it leads to {string}")]
fn the_headers_way_past_it_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "a.skip-link"), "href"),
        Some(address.as_str())
    );
}

/// Checks that the header names the tournament `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one tournament named in the header, or
/// it is not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header names the tournament {string}")]
fn the_header_names_the_tournament(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-names-bar .site-tournament")),
        name
    );
}

/// Checks that the tournament named in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one tournament named in the header, or
/// it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament named in the header leads to {string}")]
fn the_tournament_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let tournament = the(&drawn, ".site-names-bar .site-tournament");
    assert_eq!(attribute(tournament, "href"), Some(address.as_str()));
}

/// Checks that the header names no tournament.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a tournament named in the header.
#[then("the header names no tournament")]
fn the_header_names_no_tournament(page: &mut Page) {
    none(&page.drawn(), ".site-tournament");
}

/// Checks that the header names the page `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one page named in the header, or it is
/// not `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header names the page {string}")]
fn the_header_names_the_page(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-names-bar .site-page")),
        name
    );
}

/// Checks that the page named in the header leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one page named in the header, or it
/// does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page named in the header leads to {string}")]
fn the_page_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let named = the(&drawn, ".site-names-bar .site-page");
    assert_eq!(attribute(named, "href"), Some(address.as_str()));
}

/// Checks that the title beneath the header is `title`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one title beneath the header, or it is
/// not `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the header's title is {string}")]
fn the_headers_title_is(page: &mut Page, title: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-title-bar h1.page-title")),
        title
    );
}

/// Checks that the header has no title beneath it.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a title beneath the header.
#[then("the header has no title")]
fn the_header_has_no_title(page: &mut Page) {
    none(&page.drawn(), ".site-title-bar");
}

/// Checks that the tournament's subtitle says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one subtitle, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subtitle says {string}")]
fn the_subtitle_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), ".tournament-subtitle")), words);
}

/// Checks that the tournament's subtitle has `words` in bold.
///
/// # Panics
///
/// Where nothing has been drawn, or nothing in bold in the subtitle says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subtitle has {string} in bold")]
fn the_subtitle_has_in_bold(page: &mut Page, words: String) {
    assert!(says(&page.drawn(), ".tournament-subtitle strong", &words));
}

/// Checks that the tournament's subtitle carries no script.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a script in the subtitle.
#[then("the subtitle has no script")]
fn the_subtitle_has_no_script(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle script");
}

/// Checks that the page has no subtitle.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a subtitle.
#[then("the page has no subtitle")]
fn the_page_has_no_subtitle(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle");
}

/// Checks that the header has the search.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one search in the header.
#[then("the header has the search")]
fn the_header_has_the_search(page: &mut Page) {
    the(&page.drawn(), "header.site-bar form.site-search");
}

/// Checks that the page has no search.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a search.
#[then("the header has no search")]
fn the_header_has_no_search(page: &mut Page) {
    none(&page.drawn(), "form.site-search");
}

/// Checks that the search holds nothing.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one field in the search, or it holds
/// something.
#[then("the search is empty")]
fn the_search_is_empty(page: &mut Page) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(""));
}

/// Checks that the search holds `searched`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one field in the search, or it does
/// not hold `searched`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the search holds {string}")]
fn the_search_holds(page: &mut Page, searched: String) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(searched.as_str()));
}

// The navigation ---------------------------------------------------------------------------

const NAVIGATION_LINKS: &str = "nav.menu-links a";

/// Checks that the navigation's link at `place` says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the navigation has no link at `place`, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the navigation's (first|second|third|fourth|fifth) link is "([^"]*)"$"#)]
fn the_navigations_link_is(page: &mut Page, place: String, words: String) {
    let at = ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == place)
        .expect("A place the expression allows.");
    let drawn = page.drawn();
    let links = every(&drawn, NAVIGATION_LINKS);
    let link = links
        .get(at)
        .unwrap_or_else(|| panic!("The navigation has no {place} link."));
    assert_eq!(words_of(*link), words);
}

/// Checks that the navigation offers `count` links.
///
/// # Panics
///
/// Where nothing has been drawn, or the navigation does not offer `count` links.
#[then(expr = "the navigation offers {int} links")]
fn the_navigation_offers_links(page: &mut Page, count: usize) {
    assert_eq!(every(&page.drawn(), NAVIGATION_LINKS).len(), count);
}

/// Checks that the navigation's link saying `words` leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it does not lead to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} leads to {string}")]
fn the_navigations_link_leads_to(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

/// Checks that the navigation's link saying `words` is drawn as one picture.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is not drawn as
/// one picture.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} is drawn as a picture")]
fn the_navigations_link_is_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 1);
}

/// Checks that the navigation's link saying `words` has no picture.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it has a picture.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's link {string} is not drawn as a picture")]
fn the_navigations_link_is_not_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 0);
}

// Every word the link says is in what is hidden from the eye, so nothing of it is shown.
/// Checks that the navigation's link saying `words` says them only to a screen reader.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or its words are not
/// all hidden from the eye.
#[then(expr = "the navigation's link {string} says its words only to a screen reader")]
fn the_navigations_link_says_its_words_only_to_a_screen_reader(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    let hidden: Vec<String> = link
        .select(&selector(".visually-hidden"))
        .map(words_of)
        .collect();
    assert_eq!(hidden, vec![words]);
}

/// Checks that the navigation marks its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is not marked as
/// the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation marks {string} as the page being read")]
fn the_navigation_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the navigation does not mark its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the navigation says `words`, or it is marked as the
/// page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation does not mark {string} as the page being read")]
fn the_navigation_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), None);
}

// The account ------------------------------------------------------------------------------

const ACCOUNT_MENU: &str = "header details.account-menu";
const ACCOUNT_GROUP: &str = "header nav.menu-account";

/// Checks that `menu` offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in `menu` says `words`, or it does not lead to
/// `address`.
fn offers_leading_to(page: &Page, menu: &str, words: &str, address: &str) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{menu} a"), words);
    assert_eq!(attribute(link, "href"), Some(address));
}

/// Signing out is a button, and no link says it.
///
/// # Panics
///
/// Where nothing has been drawn, or no button in a form in `menu` says Sign Out, or a link in
/// `menu` says it.
fn offers_signing_out(page: &Page, menu: &str) {
    let drawn = page.drawn();
    saying(&drawn, &format!("{menu} form button"), "Sign Out");
    assert!(!says(&drawn, &format!("{menu} a"), "Sign Out"));
}

/// Where the form the button is in posts to.
///
/// # Panics
///
/// Where nothing has been drawn, or `menu` has not exactly one form, or the form does not post to
/// `path`.
fn signing_out_posts_to(page: &Page, menu: &str, path: &str) {
    let drawn = page.drawn();
    let form = the(&drawn, &format!("{menu} form"));
    assert_eq!(attribute(form, "method"), Some("post"));
    assert_eq!(attribute(form, "action"), Some(path));
}

/// Checks that the account menu offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// As `offers_leading_to` does: where nothing has been drawn, or no link in the account menu says
/// `words`, or it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu offers {string} leading to {string}")]
fn the_account_menu_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_MENU, &words, &address);
}

/// Checks that no link or button in the account menu says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a link or button in the account menu says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu does not offer {string}")]
fn the_account_menu_does_not_offer(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} a"), &words));
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} button"), &words));
}

/// Checks that the account menu has no form to sign out with.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a form in the account menu.
#[then("the account menu does not offer signing out")]
fn the_account_menu_does_not_offer_signing_out(page: &mut Page) {
    none(&page.drawn(), &format!("{ACCOUNT_MENU} form"));
}

/// Checks that the account menu offers signing out by a button, and by no link.
///
/// # Panics
///
/// As `offers_signing_out` does: where nothing has been drawn, or no button in a form in the
/// account menu says Sign Out, or a link in it does.
#[then("the account menu offers signing out by a button")]
fn the_account_menu_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_MENU);
}

/// Checks that signing out from the account menu posts to `path`.
///
/// # Panics
///
/// As `signing_out_posts_to` does: where nothing has been drawn, or the account menu has not
/// exactly one form, or it does not post to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "signing out from the account menu posts to {string}")]
fn signing_out_from_the_account_menu_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_MENU, &path);
}

/// Checks that the account menu marks its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the account menu says `words`, or it is not marked
/// as the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu marks {string} as the page being read")]
fn the_account_menu_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the account menu does not mark its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the account menu says `words`, or it is marked as
/// the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu does not mark {string} as the page being read")]
fn the_account_menu_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), None);
}

/// Checks that the navigation's account group offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// As `offers_leading_to` does: where nothing has been drawn, or no link in the account group says
/// `words`, or it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's account group offers {string} leading to {string}")]
fn the_navigations_account_group_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_GROUP, &words, &address);
}

/// Checks that the navigation's account group offers signing out by a button, and by no link.
///
/// # Panics
///
/// As `offers_signing_out` does: where nothing has been drawn, or no button in a form in the
/// account group says Sign Out, or a link in it does.
#[then("the navigation's account group offers signing out by a button")]
fn the_navigations_account_group_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_GROUP);
}

/// Checks that signing out from the navigation's account group posts to `path`.
///
/// # Panics
///
/// As `signing_out_posts_to` does: where nothing has been drawn, or the account group has not
/// exactly one form, or it does not post to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "signing out from the navigation's account group posts to {string}")]
fn signing_out_from_the_navigations_account_group_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_GROUP, &path);
}

/// Checks that the page has no account menu.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has an account menu.
#[then("there is no account menu")]
fn there_is_no_account_menu(page: &mut Page) {
    none(&page.drawn(), "details.account-menu");
}

/// Checks that the navigation has no account group.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has an account group in its navigation.
#[then("the navigation has no account group")]
fn the_navigation_has_no_account_group(page: &mut Page) {
    none(&page.drawn(), "nav.menu-account");
}

// The sections -----------------------------------------------------------------------------

const SECTION_LINKS: &str = "nav.site-sections a";

/// The item of the section bar that holds the link saying `label`.
///
/// # Panics
///
/// Where no link in the section bar says `label`.
fn section_item<'a>(drawn: &'a Html, label: &str) -> ElementRef<'a> {
    every(drawn, "nav.site-sections li")
        .into_iter()
        .find(|item| {
            item.select(&selector("a"))
                .any(|link| words_of(link) == label)
        })
        .unwrap_or_else(|| panic!("The section bar has no section {label}."))
}

/// The link of the section bar that leads to `address`.
///
/// # Panics
///
/// Where no link in the section bar leads to `address`.
fn section_leading_to<'a>(drawn: &'a Html, address: &str) -> ElementRef<'a> {
    every(drawn, SECTION_LINKS)
        .into_iter()
        .find(|link| attribute(*link, "href") == Some(address))
        .unwrap_or_else(|| panic!("No section leads to {address}."))
}

/// Checks that the section bar's link to `address` says `label`.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it does
/// not say `label`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar offers {string} leading to {string}")]
fn the_section_bar_offers(page: &mut Page, label: String, address: String) {
    let drawn = page.drawn();
    assert_eq!(words_of(section_leading_to(&drawn, &address)), label);
}

/// Checks that the section bar marks its link to `address` as the section being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it is not
/// marked as being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar marks the section leading to {string} as being read")]
fn the_section_bar_marks_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the section bar does not mark its link to `address` as the section being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar leads to `address`, or it is
/// marked as being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section bar does not mark the section leading to {string} as being read")]
fn the_section_bar_does_not_mark_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), None);
}

/// Checks that the section labelled `label` is drawn as a competition's tile.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it is not drawn
/// as a tile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is drawn as a tile")]
fn the_section_is_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

/// Checks that the section labelled `label` is not drawn as a competition's tile.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it is drawn as a
/// tile.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is not drawn as a tile")]
fn the_section_is_not_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(!item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

/// Checks that the section labelled `label` carries one mark of something new.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it does not
/// carry exactly one mark of something new.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is marked as new")]
fn the_section_is_marked_as_new(page: &mut Page, label: String) {
    let drawn = page.drawn();
    assert_eq!(
        section_item(&drawn, &label)
            .select(&selector(".new-mark"))
            .count(),
        1
    );
}

/// Checks that the section labelled `label` carries no mark of something new.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or it carries a
/// mark of something new.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is not marked as new")]
fn the_section_is_not_marked_as_new(page: &mut Page, label: String) {
    let drawn = page.drawn();
    assert_eq!(
        section_item(&drawn, &label)
            .select(&selector(".new-mark"))
            .count(),
        0
    );
}

// The link's own words, which the mark beside it is not among.
/// Checks that the link of the section labelled `label` says `name`.
///
/// # Panics
///
/// Where nothing has been drawn, or no section in the section bar says `label`, or its link does
/// not say `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the section {string} is named {string}")]
fn the_section_is_named(page: &mut Page, label: String, name: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    let link = item
        .select(&selector("a"))
        .next()
        .expect("A section is a link.");
    assert_eq!(words_of(link), name);
}

/// Checks that the page has no section bar.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a section bar.
#[then("the page has no section bar")]
fn the_page_has_no_section_bar(page: &mut Page) {
    none(&page.drawn(), "nav.site-sections");
}

/// Checks that the page's own navigation comes after the header.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one header and one navigation of its
/// own, or its navigation comes first.
#[then("the page has its own navigation beneath the header")]
fn the_page_has_its_own_navigation_beneath_the_header(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, "nav.own-navigation") > place(&drawn, "header.site-bar"));
}

// The mark of something new ----------------------------------------------------------------

/// Checks that the mark of something new says `words` to a screen reader.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one mark with words for a screen
/// reader, or they are not `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the mark says {string} to a screen reader")]
fn the_mark_says_to_a_screen_reader(page: &mut Page, words: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".new-mark .visually-hidden")),
        words
    );
}

/// Checks that the mark of something new is a picture a screen reader passes over.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one picture in the mark, or it is not
/// hidden from a screen reader.
#[then("the mark is drawn as a picture hidden from a screen reader")]
fn the_mark_is_drawn_as_a_picture_hidden_from_a_screen_reader(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, ".new-mark svg"), "aria-hidden"),
        Some("true")
    );
}

// The banner of a try website --------------------------------------------------------------

/// Checks that the banner of a try website says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one banner, or it does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page says {string} in its banner")]
fn the_page_says_in_its_banner(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), ".try-banner")), words);
}

/// Checks that the banner of a try website comes before the header.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one banner and one header, or the
/// header comes first.
#[then("the banner comes before the site bar")]
fn the_banner_comes_before_the_site_bar(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, ".try-banner") < place(&drawn, "header.site-bar"));
}

/// Checks that the page has no banner.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a banner.
#[then("the page has no banner")]
fn the_page_has_no_banner(page: &mut Page) {
    none(&page.drawn(), ".try-banner");
}

// The footer -------------------------------------------------------------------------------

const FOOTER: &str = "footer.site-footer";
const FOOTER_LINKS: &str = "footer.site-footer .site-footer-links a";

/// Checks that a paragraph of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or no paragraph of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer says {string}")]
fn the_footer_says(page: &mut Page, words: String) {
    assert!(
        says(&page.drawn(), &format!("{FOOTER} p"), &words),
        "The footer does not say {words}."
    );
}

/// Checks that a button of the footer says `words`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no button of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer has a button {string}")]
fn the_footer_has_a_button(page: &mut Page, words: String) {
    saying(&page.drawn(), &format!("{FOOTER} button"), &words);
}

/// Checks that no button of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a button of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer has no button {string}")]
fn the_footer_has_no_button(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), &format!("{FOOTER} button"), &words));
}

/// Checks that the footer's button saying `words` is hidden.
///
/// # Panics
///
/// Where nothing has been drawn, or no button of the footer says `words`, or it is not hidden.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the button {string} is hidden")]
fn the_button_is_hidden(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let button = saying(&drawn, &format!("{FOOTER} button"), &words);
    assert!(attribute(button, "hidden").is_some());
}

/// Checks that the footer carries the site's version as `version`.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has not exactly one version in the footer, or it is
/// not `version`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer carries the version {string}")]
fn the_footer_carries_the_version(page: &mut Page, version: String) {
    assert_eq!(
        words_of(the(&page.drawn(), &format!("{FOOTER} .site-version"))),
        version
    );
}

/// Checks that the page carries no version.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a version.
#[then("the footer carries no version")]
fn the_footer_carries_no_version(page: &mut Page) {
    none(&page.drawn(), ".site-version");
}

/// Checks that the footer's link saying `words` leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link of the footer says `words`, or it does not lead to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers {string} leading to {string}")]
fn the_footer_offers(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

/// Checks that no link of the footer says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a link of the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer does not offer {string}")]
fn the_footer_does_not_offer(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), FOOTER_LINKS, &words));
}

/// Where the footer's link saying `words` leads, as an address.
///
/// # Panics
///
/// Where nothing has been drawn, or no link of the footer says `words`, or it leads nowhere or to
/// something that is not an address.
fn written_to(page: &Page, words: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, words);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

/// Checks that the footer's link saying `words` writes an email to `address`.
///
/// # Panics
///
/// As `written_to` does: where nothing has been drawn, or no link of the footer says `words`, or it
/// leads nowhere or to something that is not an address; or where it does not write an email to
/// `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the link {string} writes to {string}")]
fn the_link_writes_to(page: &mut Page, words: String, address: String) {
    let written = written_to(page, &words);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

/// Checks that the email the footer's link saying `words` writes has the one subject `subject`.
///
/// # Panics
///
/// As `written_to` does: where nothing has been drawn, or no link of the footer says `words`, or it
/// leads nowhere or to something that is not an address; or where the email it writes has not the
/// one subject `subject`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the subject of the link {string} is {string}")]
fn the_subject_of_the_link_is(page: &mut Page, words: String, subject: String) {
    let written = written_to(page, &words);
    let subjects: Vec<String> = written
        .query_pairs()
        .filter(|(name, _)| name == "subject")
        .map(|(_, value)| value.into_owned())
        .collect();
    assert_eq!(subjects, vec![subject]);
}

/// The name in the copyright line, as the address it writes to, found by the name it shows.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the copyright line says `name`, or it leads nowhere
/// or to something that is not an address.
fn name_writes_to(page: &Page, name: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), name);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

/// Checks that the name `name` in the copyright line writes an email to `address`.
///
/// # Panics
///
/// As `name_writes_to` does: where nothing has been drawn, or no link in the copyright line says
/// `name`, or it leads nowhere or to something that is not an address; or where it does not write
/// an email to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright writes to {string}")]
fn the_name_in_the_copyright_writes_to(page: &mut Page, name: String, address: String) {
    let written = name_writes_to(page, &name);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

/// Checks that the email the name `name` in the copyright line writes has the one subject
/// `subject`.
///
/// # Panics
///
/// As `name_writes_to` does: where nothing has been drawn, or no link in the copyright line says
/// `name`, or it leads nowhere or to something that is not an address; or where the email it writes
/// has not the one subject `subject`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright has the subject {string}")]
fn the_name_in_the_copyright_has_the_subject(page: &mut Page, name: String, subject: String) {
    let written = name_writes_to(page, &name);
    let subjects: Vec<String> = written
        .query_pairs()
        .filter(|(name, _)| name == "subject")
        .map(|(_, value)| value.into_owned())
        .collect();
    assert_eq!(subjects, vec![subject]);
}

/// Checks that a screen reader announces the name `name` in the copyright line as `announced`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the copyright line says `name`, or it is not
/// announced as `announced`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} in the copyright is announced as {string}")]
fn the_name_in_the_copyright_is_announced_as(page: &mut Page, name: String, announced: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), &name);
    assert_eq!(attribute(link, "aria-label"), Some(announced.as_str()));
}

const THEMES: &str = "footer.site-footer form.theme button";

/// Checks that the footer offers the theme `words`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no theme in the footer says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers the theme {string}")]
fn the_footer_offers_the_theme(page: &mut Page, words: String) {
    saying(&page.drawn(), THEMES, &words);
}

/// Checks that the footer marks the theme `words` as the one chosen.
///
/// # Panics
///
/// Where nothing has been drawn, or no theme in the footer says `words`, or it is not marked as
/// chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the theme {string} is marked as chosen")]
fn the_theme_is_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        Some("true")
    );
}

/// Checks that the footer does not mark the theme `words` as the one chosen.
///
/// # Panics
///
/// Where nothing has been drawn, or no theme in the footer says `words`, or it is marked as chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the theme {string} is not marked as chosen")]
fn the_theme_is_not_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        None
    );
}

/// Where choosing in the footer's `form` sends the reader back to.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's `form` has not exactly one field saying where to
/// return to.
fn returns_to(page: &Page, form: &str) -> String {
    let drawn = page.drawn();
    let field = the(&drawn, &format!("{FOOTER} {form} input[name=\"return\"]"));
    attribute(field, "value").unwrap_or_default().to_owned()
}

/// Checks that choosing a theme sends the reader back to `path`.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's choice of theme has not exactly one field saying
/// where to return to, or it does not say `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "choosing a theme returns the reader to {string}")]
fn choosing_a_theme_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.theme"), path);
}

const LANGUAGES: &str = "footer.site-footer form.language select option";

/// Checks that the footer offers the language named `name`.
///
/// # Panics
///
/// As `saying` does: where nothing has been drawn, or no language in the footer is named `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the footer offers the language {string}")]
fn the_footer_offers_the_language(page: &mut Page, name: String) {
    saying(&page.drawn(), LANGUAGES, &name);
}

/// Checks that the language named `name` is said to be named in the language tagged `tag`.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be named in `tag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named in {string}")]
fn the_language_is_named_in(page: &mut Page, name: String, tag: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "lang"),
        Some(tag.as_str())
    );
}

/// Checks that the language named `name` is said to be written left to right.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be written left to right.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named left to right")]
fn the_language_is_named_left_to_right(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("ltr")
    );
}

/// Checks that the language named `name` is said to be written right to left.
///
/// # Panics
///
/// Where nothing has been drawn, or no language in the footer is named `name`, or it is not said to
/// be written right to left.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the language {string} is named right to left")]
fn the_language_is_named_right_to_left(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("rtl")
    );
}

/// Checks that the language named `name` is the one language chosen in the footer.
///
/// # Panics
///
/// Where nothing has been drawn, or the language named `name` is not the one language chosen.
#[then(expr = "the language chosen is {string}")]
fn the_language_chosen_is(page: &mut Page, name: String) {
    let drawn = page.drawn();
    let chosen: Vec<String> = every(&drawn, LANGUAGES)
        .into_iter()
        .filter(|option| attribute(*option, "selected").is_some())
        .map(words_of)
        .collect();
    assert_eq!(chosen, vec![name]);
}

/// Checks that choosing a language sends the reader back to `path`.
///
/// # Panics
///
/// Where nothing has been drawn, or the footer's choice of language has not exactly one field
/// saying where to return to, or it does not say `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "choosing a language returns the reader to {string}")]
fn choosing_a_language_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.language"), path);
}

/// Checks that the page offers no choice of language.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a choice of language.
#[then("the footer offers no choice of language")]
fn the_footer_offers_no_choice_of_language(page: &mut Page) {
    none(&page.drawn(), "form.language");
}

/// What the runner carries out of these steps: `layout.feature`, by a world that needs no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Page>("specs/web-units/layout.feature")
}
