// The steps of layout.feature, carried out against rust/crates/web/src/layout.rs and what it is
// made of: account_menu.rs, text_size_script.rs and the offer to install the site in
// web_app_manifest.rs. Not a harness of cargo's: cucumber reads the feature and calls these, and
// there are no tests besides (AI.md section 1).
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
use scraper::{ElementRef, Html, Selector};
use url::Url;

// Every language the site offers, by what the steps call it, which is its name in English.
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

// The site's files, which are a stylesheet for the shell to name and nothing more. Real ones, in
// a folder of their own, read as the site reads its own, so that the stylesheet is named by the
// address the site would give it.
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

// What a page of the scenarios' own has given its own navigation.
const OWN_NAVIGATION: &str =
    r#"<nav class="own-navigation"><a href="/elsewhere">Elsewhere</a></nav>"#;

// A page as a scenario sets it out, and what was drawn of it.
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
    styles: Option<String>,
    current_path: Option<String>,
    theme: Theme,
    page_name: Option<(String, String)>,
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
            styles: None,
            current_path: None,
            theme: Theme::System,
            page_name: None,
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
        let language = EVERY_LANGUAGE
            .iter()
            .position(|(name, _)| *name == self.language)
            .map(|at| &OFFERED[at])
            .unwrap_or_else(|| panic!("No language is called {}.", self.language));
        speaking_in(language, offered)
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

    fn section(&mut self, label: &str) -> &mut Section {
        self.sections
            .iter_mut()
            .flatten()
            .find(|section| section.label == label)
            .unwrap_or_else(|| panic!("The page has no section {label}."))
    }

    // What was drawn, read as a browser reads it, so that a step asks what is there and not
    // where a space falls in the markup.
    fn drawn(&self) -> Html {
        let drawn = self.drawn.as_deref().expect("Nothing has been drawn.");
        if drawn.starts_with("<!doctype") {
            Html::parse_document(drawn)
        } else {
            Html::parse_fragment(drawn)
        }
    }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|_| panic!("{css} is a selector."))
}

// The words an element says, with every run of white space as one space, as a reader sees them.
fn words_of(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn every<'a>(drawn: &'a Html, css: &str) -> Vec<ElementRef<'a>> {
    drawn.select(&selector(css)).collect()
}

fn the<'a>(drawn: &'a Html, css: &str) -> ElementRef<'a> {
    let found = every(drawn, css);
    assert_eq!(found.len(), 1, "There is not one {css}.");
    found[0]
}

fn none(drawn: &Html, css: &str) {
    assert_eq!(every(drawn, css).len(), 0, "There is a {css}.");
}

// The one of the elements `css` finds that says `words`.
fn saying<'a>(drawn: &'a Html, css: &str, words: &str) -> ElementRef<'a> {
    every(drawn, css)
        .into_iter()
        .find(|element| words_of(*element) == words)
        .unwrap_or_else(|| panic!("No {css} says {words}."))
}

fn says(drawn: &Html, css: &str, words: &str) -> bool {
    every(drawn, css)
        .into_iter()
        .any(|element| words_of(element) == words)
}

fn attribute<'a>(element: ElementRef<'a>, name: &str) -> Option<&'a str> {
    element.value().attr(name)
}

// Where an element comes among every element of the page, which is the order a reader meets them
// in.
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

#[given(expr = "the reader has chosen the theme {string}")]
fn the_reader_has_chosen_the_theme(page: &mut Page, theme: String) {
    page.theme = match theme.as_str() {
        "light" => Theme::Light,
        "dark" => Theme::Dark,
        "system" => Theme::System,
        other => panic!("No theme is called {other}."),
    };
}

#[given(expr = "the page has rules of its own {string}")]
fn the_page_has_rules_of_its_own(page: &mut Page, rules: String) {
    page.styles = Some(rules);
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
    page.page_name = Some((name, href));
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

#[given(expr = "the section {string} is a competition")]
fn the_section_is_a_competition(page: &mut Page, label: String) {
    page.section(&label).competition = true;
}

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
        styles: page.styles.as_deref(),
        current_path: page.current_path.as_deref(),
        theme: page.theme,
        page_name: page
            .page_name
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

#[when("the mark of something new is drawn")]
fn the_mark_of_something_new_is_drawn(page: &mut Page) {
    page.drawn = Some(new_mark(&page.speaking()));
}

#[when("the header is drawn alone without the search")]
fn the_header_is_drawn_alone_without_the_search(page: &mut Page) {
    let bar = SiteBar {
        account: page.account(),
        site_name: &page.site_name,
        tournament: None,
        page_name: None,
        search_text: None,
        with_search: false,
    };
    page.drawn = Some(site_bar(&bar));
}

#[when("the footer is drawn alone")]
fn the_footer_is_drawn_alone(page: &mut Page) {
    page.drawn = Some(site_footer(&page.footer()));
}

// The page as a whole ----------------------------------------------------------------------

#[then(expr = "the page's title is {string}")]
fn the_pages_title_is(page: &mut Page, title: String) {
    assert_eq!(
        the(&page.drawn(), "head title").text().collect::<String>(),
        title
    );
}

#[then(expr = "the page describes itself as {string}")]
fn the_page_describes_itself_as(page: &mut Page, description: String) {
    let drawn = page.drawn();
    let meta = the(&drawn, r#"head meta[name="description"]"#);
    assert_eq!(attribute(meta, "content"), Some(description.as_str()));
}

#[then("the page has no description")]
fn the_page_has_no_description(page: &mut Page) {
    none(&page.drawn(), r#"meta[name="description"]"#);
}

#[then(expr = "the page's language is {string}")]
fn the_pages_language_is(page: &mut Page, tag: String) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "lang"), Some(tag.as_str()));
}

#[then("the page is written right to left")]
fn the_page_is_written_right_to_left(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), Some("rtl"));
}

#[then("the page says nothing of its direction")]
fn the_page_says_nothing_of_its_direction(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "dir"), None);
}

#[then(expr = "the page's theme is {string}")]
fn the_pages_theme_is(page: &mut Page, theme: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "html"), "data-theme"),
        Some(theme.as_str())
    );
}

#[then("the page names no theme")]
fn the_page_names_no_theme(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(attribute(the(&drawn, "html"), "data-theme"), None);
}

#[then("the page is drawn with the site's stylesheet")]
fn the_page_is_drawn_with_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    let link = the(&drawn, r#"head link[rel="stylesheet"]"#);
    assert_eq!(
        attribute(link, "href"),
        Some(ASSETS.url("site.css").as_str())
    );
}

#[then(expr = "the page's own rules are {string}")]
fn the_pages_own_rules_are(page: &mut Page, rules: String) {
    let drawn = page.drawn();
    assert_eq!(
        the(&drawn, "head style").text().collect::<String>().trim(),
        rules
    );
}

#[then("the page's own rules come after the site's stylesheet")]
fn the_pages_own_rules_come_after_the_sites_stylesheet(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, "head style") > place(&drawn, r#"head link[rel="stylesheet"]"#));
}

#[then("the page has no rules of its own")]
fn the_page_has_no_rules_of_its_own(page: &mut Page) {
    none(&page.drawn(), "style");
}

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

#[then("the page carries the web analytics")]
fn the_page_carries_the_web_analytics(page: &mut Page) {
    the(
        &page.drawn(),
        r#"script[src="https://static.cloudflareinsights.com/beacon.min.js"]"#,
    );
}

// What is in a noscript is read as words by a parser that runs scripts, as a browser with
// scripting does, so it is read again as markup.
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

#[then("a reader without scripting is sent nowhere")]
fn a_reader_without_scripting_is_sent_nowhere(page: &mut Page) {
    none(&page.drawn(), "noscript");
}

#[then(expr = "the panel says {string}")]
fn the_panel_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main .panel")), words);
}

#[then("the page has no panel")]
fn the_page_has_no_panel(page: &mut Page) {
    none(&page.drawn(), ".panel");
}

#[then(expr = "the content says {string}")]
fn the_content_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "main#content")), words);
}

#[then(expr = "the panel has emphasis on {string}")]
fn the_panel_has_emphasis_on(page: &mut Page, words: String) {
    assert!(says(&page.drawn(), "main .panel em", &words));
}

// The header -------------------------------------------------------------------------------

#[then(expr = "the site's name in the header is {string}")]
fn the_sites_name_in_the_header_is(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), "header.site-bar a.site-name")),
        name
    );
}

#[then(expr = "the site's name in the header leads to {string}")]
fn the_sites_name_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let name = the(&drawn, "header.site-bar a.site-name");
    assert_eq!(attribute(name, "href"), Some(address.as_str()));
}

#[then(expr = "the header's way past it says {string}")]
fn the_headers_way_past_it_says(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), "a.skip-link")), words);
}

#[then(expr = "the header's way past it leads to {string}")]
fn the_headers_way_past_it_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, "a.skip-link"), "href"),
        Some(address.as_str())
    );
}

#[then(expr = "the header names the tournament {string}")]
fn the_header_names_the_tournament(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), "header.site-bar .site-tournament")),
        name
    );
}

#[then(expr = "the tournament named in the header leads to {string}")]
fn the_tournament_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let tournament = the(&drawn, "header.site-bar .site-tournament");
    assert_eq!(attribute(tournament, "href"), Some(address.as_str()));
}

#[then("the header names no tournament")]
fn the_header_names_no_tournament(page: &mut Page) {
    none(&page.drawn(), ".site-tournament");
}

#[then(expr = "the header names the page {string}")]
fn the_header_names_the_page(page: &mut Page, name: String) {
    assert_eq!(
        words_of(the(&page.drawn(), "header.site-bar .site-page")),
        name
    );
}

#[then(expr = "the page named in the header leads to {string}")]
fn the_page_named_in_the_header_leads_to(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let named = the(&drawn, "header.site-bar .site-page");
    assert_eq!(attribute(named, "href"), Some(address.as_str()));
}

#[then(expr = "the header's title is {string}")]
fn the_headers_title_is(page: &mut Page, title: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".site-title-bar h1.page-title")),
        title
    );
}

#[then("the header has no title")]
fn the_header_has_no_title(page: &mut Page) {
    none(&page.drawn(), ".site-title-bar");
}

#[then(expr = "the subtitle says {string}")]
fn the_subtitle_says(page: &mut Page, words: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".tournament-subtitle-text")),
        words
    );
}

#[then(expr = "the subtitle has {string} in bold")]
fn the_subtitle_has_in_bold(page: &mut Page, words: String) {
    assert!(says(
        &page.drawn(),
        ".tournament-subtitle-text strong",
        &words
    ));
}

#[then("the subtitle has no script")]
fn the_subtitle_has_no_script(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle script");
}

#[then("the page has no subtitle")]
fn the_page_has_no_subtitle(page: &mut Page) {
    none(&page.drawn(), ".tournament-subtitle");
}

#[then("the header has the search")]
fn the_header_has_the_search(page: &mut Page) {
    the(&page.drawn(), "header.site-bar form.site-search");
}

#[then("the header has no search")]
fn the_header_has_no_search(page: &mut Page) {
    none(&page.drawn(), "form.site-search");
}

#[then("the search is empty")]
fn the_search_is_empty(page: &mut Page) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(""));
}

#[then(expr = "the search holds {string}")]
fn the_search_holds(page: &mut Page, searched: String) {
    let drawn = page.drawn();
    let field = the(&drawn, r#"form.site-search input[name="q"]"#);
    assert_eq!(attribute(field, "value"), Some(searched.as_str()));
}

// The navigation ---------------------------------------------------------------------------

const NAVIGATION_LINKS: &str = "nav.menu-links a";

#[then(regex = r#"^the navigation's (first|second|third|fourth) link is "([^"]*)"$"#)]
fn the_navigations_link_is(page: &mut Page, place: String, words: String) {
    let at = ["first", "second", "third", "fourth"]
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

#[then(expr = "the navigation offers {int} links")]
fn the_navigation_offers_links(page: &mut Page, count: usize) {
    assert_eq!(every(&page.drawn(), NAVIGATION_LINKS).len(), count);
}

#[then(expr = "the navigation's link {string} leads to {string}")]
fn the_navigations_link_leads_to(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

#[then(expr = "the navigation's link {string} is drawn as a picture")]
fn the_navigations_link_is_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 1);
}

#[then(expr = "the navigation's link {string} is not drawn as a picture")]
fn the_navigations_link_is_not_drawn_as_a_picture(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(link.select(&selector("svg")).count(), 0);
}

// Every word the link says is in what is hidden from the eye, so nothing of it is shown.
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

#[then(expr = "the navigation marks {string} as the page being read")]
fn the_navigation_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

#[then(expr = "the navigation does not mark {string} as the page being read")]
fn the_navigation_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, NAVIGATION_LINKS, &words);
    assert_eq!(attribute(link, "aria-current"), None);
}

// The account ------------------------------------------------------------------------------

const ACCOUNT_MENU: &str = "header details.account-menu";
const ACCOUNT_GROUP: &str = "header nav.menu-account";

fn offers_leading_to(page: &Page, menu: &str, words: &str, address: &str) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{menu} a"), words);
    assert_eq!(attribute(link, "href"), Some(address));
}

// Signing out is a button, and no link says it.
fn offers_signing_out(page: &Page, menu: &str) {
    let drawn = page.drawn();
    saying(&drawn, &format!("{menu} form button"), "Sign Out");
    assert!(!says(&drawn, &format!("{menu} a"), "Sign Out"));
}

// Where the form the button is in posts to.
fn signing_out_posts_to(page: &Page, menu: &str, path: &str) {
    let drawn = page.drawn();
    let form = the(&drawn, &format!("{menu} form"));
    assert_eq!(attribute(form, "method"), Some("post"));
    assert_eq!(attribute(form, "action"), Some(path));
}

#[then(expr = "the account menu offers {string} leading to {string}")]
fn the_account_menu_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_MENU, &words, &address);
}

#[then(expr = "the account menu does not offer {string}")]
fn the_account_menu_does_not_offer(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} a"), &words));
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} button"), &words));
}

#[then("the account menu does not offer signing out")]
fn the_account_menu_does_not_offer_signing_out(page: &mut Page) {
    none(&page.drawn(), &format!("{ACCOUNT_MENU} form"));
}

#[then("the account menu offers signing out by a button")]
fn the_account_menu_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_MENU);
}

#[then(expr = "signing out from the account menu posts to {string}")]
fn signing_out_from_the_account_menu_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_MENU, &path);
}

#[then(expr = "the account menu marks {string} as the page being read")]
fn the_account_menu_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

#[then(expr = "the account menu does not mark {string} as the page being read")]
fn the_account_menu_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), None);
}

#[then(expr = "the navigation's account group offers {string} leading to {string}")]
fn the_navigations_account_group_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_GROUP, &words, &address);
}

#[then("the navigation's account group offers signing out by a button")]
fn the_navigations_account_group_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_GROUP);
}

#[then(expr = "signing out from the navigation's account group posts to {string}")]
fn signing_out_from_the_navigations_account_group_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_GROUP, &path);
}

#[then("there is no account menu")]
fn there_is_no_account_menu(page: &mut Page) {
    none(&page.drawn(), "details.account-menu");
}

#[then("the navigation has no account group")]
fn the_navigation_has_no_account_group(page: &mut Page) {
    none(&page.drawn(), "nav.menu-account");
}

// The sections -----------------------------------------------------------------------------

const SECTION_LINKS: &str = "nav.site-sections a";

// The item of the section bar that holds the link saying `label`.
fn section_item<'a>(drawn: &'a Html, label: &str) -> ElementRef<'a> {
    every(drawn, "nav.site-sections li")
        .into_iter()
        .find(|item| {
            item.select(&selector("a"))
                .any(|link| words_of(link) == label)
        })
        .unwrap_or_else(|| panic!("The section bar has no section {label}."))
}

fn section_leading_to<'a>(drawn: &'a Html, address: &str) -> ElementRef<'a> {
    every(drawn, SECTION_LINKS)
        .into_iter()
        .find(|link| attribute(*link, "href") == Some(address))
        .unwrap_or_else(|| panic!("No section leads to {address}."))
}

#[then(expr = "the section bar offers {string} leading to {string}")]
fn the_section_bar_offers(page: &mut Page, label: String, address: String) {
    let drawn = page.drawn();
    assert_eq!(words_of(section_leading_to(&drawn, &address)), label);
}

#[then(expr = "the section bar marks the section leading to {string} as being read")]
fn the_section_bar_marks_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

#[then(expr = "the section bar does not mark the section leading to {string} as being read")]
fn the_section_bar_does_not_mark_as_being_read(page: &mut Page, address: String) {
    let drawn = page.drawn();
    let link = section_leading_to(&drawn, &address);
    assert_eq!(attribute(link, "aria-current"), None);
}

#[then(expr = "the section {string} is drawn as a tile")]
fn the_section_is_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

#[then(expr = "the section {string} is not drawn as a tile")]
fn the_section_is_not_drawn_as_a_tile(page: &mut Page, label: String) {
    let drawn = page.drawn();
    let item = section_item(&drawn, &label);
    assert!(!item.value().has_class(
        "section-competition",
        scraper::CaseSensitivity::CaseSensitive
    ));
}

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

#[then("the page has no section bar")]
fn the_page_has_no_section_bar(page: &mut Page) {
    none(&page.drawn(), "nav.site-sections");
}

#[then("the page has its own navigation beneath the header")]
fn the_page_has_its_own_navigation_beneath_the_header(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, "nav.own-navigation") > place(&drawn, "header.site-bar"));
}

// The mark of something new ----------------------------------------------------------------

#[then(expr = "the mark says {string} to a screen reader")]
fn the_mark_says_to_a_screen_reader(page: &mut Page, words: String) {
    assert_eq!(
        words_of(the(&page.drawn(), ".new-mark .visually-hidden")),
        words
    );
}

#[then("the mark is drawn as a picture hidden from a screen reader")]
fn the_mark_is_drawn_as_a_picture_hidden_from_a_screen_reader(page: &mut Page) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(the(&drawn, ".new-mark svg"), "aria-hidden"),
        Some("true")
    );
}

// The banner of a try website --------------------------------------------------------------

#[then(expr = "the page says {string} in its banner")]
fn the_page_says_in_its_banner(page: &mut Page, words: String) {
    assert_eq!(words_of(the(&page.drawn(), ".try-banner")), words);
}

#[then("the banner comes before the site bar")]
fn the_banner_comes_before_the_site_bar(page: &mut Page) {
    let drawn = page.drawn();
    assert!(place(&drawn, ".try-banner") < place(&drawn, "header.site-bar"));
}

#[then("the page has no banner")]
fn the_page_has_no_banner(page: &mut Page) {
    none(&page.drawn(), ".try-banner");
}

// The footer -------------------------------------------------------------------------------

const FOOTER: &str = "footer.site-footer";
const FOOTER_LINKS: &str = "footer.site-footer .site-footer-links a";

#[then(expr = "the footer says {string}")]
fn the_footer_says(page: &mut Page, words: String) {
    assert!(
        says(&page.drawn(), &format!("{FOOTER} p"), &words),
        "The footer does not say {words}."
    );
}

#[then(expr = "the footer has a button {string}")]
fn the_footer_has_a_button(page: &mut Page, words: String) {
    saying(&page.drawn(), &format!("{FOOTER} button"), &words);
}

#[then(expr = "the footer has no button {string}")]
fn the_footer_has_no_button(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), &format!("{FOOTER} button"), &words));
}

#[then(expr = "the button {string} is hidden")]
fn the_button_is_hidden(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let button = saying(&drawn, &format!("{FOOTER} button"), &words);
    assert!(attribute(button, "hidden").is_some());
}

#[then(expr = "the footer carries the version {string}")]
fn the_footer_carries_the_version(page: &mut Page, version: String) {
    assert_eq!(
        words_of(the(&page.drawn(), &format!("{FOOTER} .site-version"))),
        version
    );
}

#[then("the footer carries no version")]
fn the_footer_carries_no_version(page: &mut Page) {
    none(&page.drawn(), ".site-version");
}

#[then(expr = "the footer offers {string} leading to {string}")]
fn the_footer_offers(page: &mut Page, words: String, address: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, &words);
    assert_eq!(attribute(link, "href"), Some(address.as_str()));
}

#[then(expr = "the footer does not offer {string}")]
fn the_footer_does_not_offer(page: &mut Page, words: String) {
    assert!(!says(&page.drawn(), FOOTER_LINKS, &words));
}

fn written_to(page: &Page, words: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, FOOTER_LINKS, words);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

#[then(expr = "the link {string} writes to {string}")]
fn the_link_writes_to(page: &mut Page, words: String, address: String) {
    let written = written_to(page, &words);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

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

// The name in the copyright line, as the address it writes to, found by the name it shows.
fn name_writes_to(page: &Page, name: &str) -> Url {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), name);
    let address = attribute(link, "href").expect("A link leads somewhere.");
    Url::parse(address).expect("The link's address is one.")
}

#[then(expr = "the name {string} in the copyright writes to {string}")]
fn the_name_in_the_copyright_writes_to(page: &mut Page, name: String, address: String) {
    let written = name_writes_to(page, &name);
    assert_eq!(written.scheme(), "mailto");
    assert_eq!(written.path(), address);
}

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

#[then(expr = "the name {string} in the copyright is announced as {string}")]
fn the_name_in_the_copyright_is_announced_as(page: &mut Page, name: String, announced: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{FOOTER} .copyright a"), &name);
    assert_eq!(attribute(link, "aria-label"), Some(announced.as_str()));
}

const THEMES: &str = "footer.site-footer form.theme button";

#[then(expr = "the footer offers the theme {string}")]
fn the_footer_offers_the_theme(page: &mut Page, words: String) {
    saying(&page.drawn(), THEMES, &words);
}

#[then(expr = "the theme {string} is marked as chosen")]
fn the_theme_is_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        Some("true")
    );
}

#[then(expr = "the theme {string} is not marked as chosen")]
fn the_theme_is_not_marked_as_chosen(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, THEMES, &words), "aria-current"),
        None
    );
}

fn returns_to(page: &Page, form: &str) -> String {
    let drawn = page.drawn();
    let field = the(&drawn, &format!("{FOOTER} {form} input[name=\"return\"]"));
    attribute(field, "value").unwrap_or_default().to_owned()
}

#[then(expr = "choosing a theme returns the reader to {string}")]
fn choosing_a_theme_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.theme"), path);
}

const LANGUAGES: &str = "footer.site-footer form.language select option";

#[then(expr = "the footer offers the language {string}")]
fn the_footer_offers_the_language(page: &mut Page, name: String) {
    saying(&page.drawn(), LANGUAGES, &name);
}

#[then(expr = "the language {string} is named in {string}")]
fn the_language_is_named_in(page: &mut Page, name: String, tag: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "lang"),
        Some(tag.as_str())
    );
}

#[then(expr = "the language {string} is named left to right")]
fn the_language_is_named_left_to_right(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("ltr")
    );
}

#[then(expr = "the language {string} is named right to left")]
fn the_language_is_named_right_to_left(page: &mut Page, name: String) {
    let drawn = page.drawn();
    assert_eq!(
        attribute(saying(&drawn, LANGUAGES, &name), "dir"),
        Some("rtl")
    );
}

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

#[then(expr = "choosing a language returns the reader to {string}")]
fn choosing_a_language_returns_the_reader_to(page: &mut Page, path: String) {
    assert_eq!(returns_to(page, "form.language"), path);
}

#[then("the footer offers no choice of language")]
fn the_footer_offers_no_choice_of_language(page: &mut Page) {
    none(&page.drawn(), "form.language");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Page::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/layout.feature"
    )));
}
