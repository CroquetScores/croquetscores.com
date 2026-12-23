//! The steps of `web_app_manifest.feature`: the manifest that lets a reader install the site as an
//! app, what a page says of it, and the button that offers to install it.
use std::sync::LazyLock;

use cucumber::{given, then, when};
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use regex::Regex;
use serde_json::{Map, Value};
use tokio::sync::OnceCell;

use crate::support::asking::headers::telling;
use crate::support::asking::http::client;
use crate::support::on_pages::public_pages::{ask_for, page_asked};
use crate::support::world::WebWorld;

// The folder of the site's pictures each website's are in, by the name the scenarios call the
// website.
fn pictures_of(site: &str) -> Option<&'static str> {
    match site {
        "Croquet Scores" => Some("croquet-scores"),
        "Gateball Scores" => Some("gateball-scores"),
        _ => None,
    }
}

fn language_of(name: &str) -> &'static str {
    match name {
        "Welsh" => "cy",
        "German" => "de",
        _ => panic!("There is no language called {name} here."),
    }
}

// The colours are read from the stylesheet and not written again here, so that a manifest that
// says one thing while the site is drawn in another is a failure and not two copies that agree
// because both were forgotten. Read as the site serves it, which the home page names, once for the
// run.
static STYLESHEET: OnceCell<String> = OnceCell::const_new();

async fn the_stylesheet(world: &WebWorld) -> &'static str {
    STYLESHEET
        .get_or_init(|| async {
            let home = read(&format!("{}/", world.base_url)).await;
            let href = Regex::new(r#"<link[^>]*rel="stylesheet"[^>]*href="([^"]*)""#)
                .expect("the pattern")
                .captures(&home)
                .or_else(|| {
                    Regex::new(r#"<link[^>]*href="([^"]*site[^"]*.css)""#)
                        .expect("the pattern")
                        .captures(&home)
                })
                .map(|found| found[1].to_owned())
                .expect("The home page names no stylesheet.");
            read(&format!("{}{href}", world.base_url)).await
        })
        .await
}

async fn read(url: &str) -> String {
    client()
        .get(url)
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{url} was not answered: {failure}"))
        .text()
        .await
        .unwrap_or_else(|failure| panic!("{url} could not be read: {failure}"))
}

/// A colour of the stylesheet's, as it is drawn in light and in dark.
struct Token {
    light: String,
    dark: String,
}

fn token(stylesheet: &str, name: &str) -> Token {
    let found = Regex::new(&format!(
        r"{name}:\s*light-dark\(\s*(#[0-9a-fA-F]+),\s*(#[0-9a-fA-F]+)\s*\)"
    ))
    .expect("the pattern")
    .captures(stylesheet)
    .unwrap_or_else(|| panic!("The stylesheet has no {name} for both."));
    Token {
        light: found[1].to_lowercase(),
        dark: found[2].to_lowercase(),
    }
}

/// What the reader asked for in, kept for the manifest to be asked for in.
struct AskedIn(&'static str);

fn manifest_of(world: &WebWorld) -> Map<String, Value> {
    let body = &page_asked(world).body;
    serde_json::from_str(body).unwrap_or_else(|failure| panic!("{body} is not JSON ({failure})"))
}

/// An icon a manifest names.
#[derive(Clone, Debug)]
struct Icon {
    src: String,
    sizes: String,
    kind: String,
}

fn icons_of(world: &WebWorld) -> Vec<Icon> {
    let manifest = manifest_of(world);
    let icons = manifest
        .get("icons")
        .and_then(Value::as_array)
        .expect("The manifest names no icons.");
    let text = |icon: &Value, name: &str| {
        icon.get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    icons
        .iter()
        .map(|icon| Icon {
            src: text(icon, "src"),
            sizes: text(icon, "sizes"),
            kind: text(icon, "type"),
        })
        .collect()
}

static MANIFEST_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<link rel="manifest" href="([^"]*)""#).expect("the pattern"));

// Reading the markup of the page last asked for, as the canonical link's steps do: what is read is
// what the site sends and not what a browser makes of it.
fn manifest_links(world: &WebWorld) -> Vec<String> {
    MANIFEST_LINK
        .captures_iter(&page_asked(world).body)
        .map(|found| found[1].to_owned())
        .collect()
}

fn link_to(world: &WebWorld, rel: &str) -> Option<String> {
    Regex::new(&format!(r#"<link rel="{rel}"[^>]*href="([^"]*)""#))
        .expect("the pattern")
        .captures(&page_asked(world).body)
        .map(|found| found[1].to_owned())
}

fn theme_colour(world: &WebWorld, scheme: &str) -> Option<String> {
    Regex::new(&format!(
        r#"<meta name="theme-color" content="([^"]*)" media="\(prefers-color-scheme: {scheme}\)""#
    ))
    .expect("the pattern")
    .captures(&page_asked(world).body)
    .map(|found| found[1].to_lowercase())
}

fn folder(site: &str) -> &'static str {
    pictures_of(site).unwrap_or_else(|| panic!("There is no site called {site}."))
}

fn header<'a>(world: &'a WebWorld, name: &str) -> &'a str {
    page_asked(world)
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

/// A field of the manifest as text, as JavaScript's `String` writes it.
fn said_as_text(manifest: &Map<String, Value>, name: &str) -> String {
    match manifest.get(name) {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => "undefined".to_owned(),
    }
}

#[given(regex = r"^the reader asked for (Welsh|German)$")]
async fn the_reader_asked_for(world: &mut WebWorld, language: String) {
    world.keep(AskedIn(language_of(&language)));
}

#[when(expr = "the manifest is asked for at {string}")]
async fn the_manifest_is_asked_for_at(world: &mut WebWorld, address: String) {
    let language = world.kept::<AskedIn>().map(|AskedIn(language)| *language);
    ask_for(world, "/manifest.webmanifest", &address, language).await;
}

#[given(expr = "the manifest it links to is asked for at {string}")]
#[when(expr = "the manifest it links to is asked for at {string}")]
async fn the_manifest_it_links_to_is_asked_for_at(world: &mut WebWorld, address: String) {
    let link = manifest_links(world)
        .into_iter()
        .next()
        .expect("The page links to no manifest.");
    ask_for(world, &link, &address, None).await;
}

// What a manifest says ----------------------------------------------------------------------------

#[then(expr = "the app's name is {string}")]
async fn the_apps_name_is(world: &mut WebWorld, name: String) {
    assert_eq!(manifest_of(world).get("name"), Some(&Value::String(name)));
}

#[then(expr = "the app's short name is {string}")]
async fn the_apps_short_name_is(world: &mut WebWorld, name: String) {
    assert_eq!(
        manifest_of(world).get("short_name"),
        Some(&Value::String(name))
    );
}

#[then("its kind is a web app manifest")]
async fn its_kind_is_a_web_app_manifest(world: &mut WebWorld) {
    let kind = header(world, "content-type");
    assert!(kind.starts_with("application/manifest+json"), "{kind}");
}

#[then("the answer does not vary by cookie")]
async fn the_answer_does_not_vary_by_cookie(world: &mut WebWorld) {
    let varies = header(world, "vary");
    assert!(!varies.to_lowercase().contains("cookie"), "{varies}");
}

#[then("there is no manifest")]
async fn there_is_no_manifest(world: &mut WebWorld) {
    assert_eq!(page_asked(world).status, 404);
}

#[then("the app starts at the home page")]
async fn the_app_starts_at_the_home_page(world: &mut WebWorld) {
    assert_eq!(manifest_of(world).get("start_url"), Some(&Value::from("/")));
}

#[then("the app's scope is the whole website")]
async fn the_apps_scope_is_the_whole_website(world: &mut WebWorld) {
    assert_eq!(manifest_of(world).get("scope"), Some(&Value::from("/")));
}

#[then("the app is shown in a window of its own")]
async fn the_app_is_shown_in_a_window_of_its_own(world: &mut WebWorld) {
    assert_eq!(
        manifest_of(world).get("display"),
        Some(&Value::from("standalone"))
    );
}

#[then("the app's identity is the home page's address")]
async fn the_apps_identity_is_the_home_pages_address(world: &mut WebWorld) {
    assert_eq!(manifest_of(world).get("id"), Some(&Value::from("/")));
}

#[then("the app's theme colour is the green of the bars")]
async fn the_apps_theme_colour_is_the_green_of_the_bars(world: &mut WebWorld) {
    let stylesheet = the_stylesheet(world).await;
    assert_eq!(
        said_as_text(&manifest_of(world), "theme_color").to_lowercase(),
        token(stylesheet, "--accent").light
    );
}

#[then("the app's background colour is the green of the page")]
async fn the_apps_background_colour_is_the_green_of_the_page(world: &mut WebWorld) {
    let stylesheet = the_stylesheet(world).await;
    assert_eq!(
        said_as_text(&manifest_of(world), "background_color").to_lowercase(),
        token(stylesheet, "--surface").light
    );
}

#[then(expr = "the app's icons are those of {string}")]
async fn the_apps_icons_are_those_of(world: &mut WebWorld, site: String) {
    let icons = icons_of(world);
    assert!(!icons.is_empty(), "The manifest names no icons.");
    for Icon { src, .. } in icons {
        assert!(
            src.contains(&format!("/app-icons/{}/", folder(&site))),
            "{src} is not one of {site}'s."
        );
    }
}

#[then(expr = "the app has an icon of {int} pixels")]
async fn the_app_has_an_icon_of_pixels(world: &mut WebWorld, pixels: u32) {
    let sizes = format!("{pixels}x{pixels}");
    assert!(
        icons_of(world).iter().any(|icon| icon.sizes == sizes),
        "The manifest names no icon of {pixels} pixels."
    );
}

/// The icons the manifest named. Asking for one replaces the answer that named them, so they are
/// kept from it and asked for in turn.
struct Named(Vec<Icon>);

#[given("each icon it names is asked for")]
#[when("each icon it names is asked for")]
async fn each_icon_it_names_is_asked_for(world: &mut WebWorld) {
    let icons = icons_of(world);
    world.keep(Named(icons));
}

#[then("each icon is given")]
async fn each_icon_is_given(world: &mut WebWorld) {
    let icons = world
        .kept::<Named>()
        .map_or_default(|Named(icons)| icons.clone());
    assert!(!icons.is_empty(), "No icon was named.");
    for Icon { src, kind, .. } in icons {
        let answer = ask_for(world, &src, "croquetscores.com", None).await;
        assert_eq!(answer.status, 200, "{src} was not given.");
        assert_eq!(
            answer
                .headers
                .get("content-type")
                .and_then(|value| value.to_str().ok()),
            Some(kind.as_str())
        );
    }
}

// What a page says of the manifest ----------------------------------------------------------------

#[then("it links to the manifest")]
async fn it_links_to_the_manifest(world: &mut WebWorld) {
    assert!(
        !manifest_links(world).is_empty(),
        "The page links to no manifest."
    );
}

#[then("it does not link to the manifest")]
async fn it_does_not_link_to_the_manifest(world: &mut WebWorld) {
    assert_eq!(manifest_links(world), Vec::<String>::new());
}

#[then("it has one link to the manifest")]
async fn it_has_one_link_to_the_manifest(world: &mut WebWorld) {
    assert_eq!(manifest_links(world).len(), 1);
}

#[then(expr = "its tab picture is that of {string}")]
async fn its_tab_picture_is_that_of(world: &mut WebWorld, site: String) {
    let link = link_to(world, "icon").expect("The page names no picture for a tab.");
    assert!(
        link.contains(&format!("/app-icons/{}/", folder(&site))),
        "{link}"
    );
}

#[then(expr = "its home screen picture is that of {string}")]
async fn its_home_screen_picture_is_that_of(world: &mut WebWorld, site: String) {
    let link = link_to(world, "apple-touch-icon").expect("The page names no home screen picture.");
    assert!(
        link.contains(&format!("/app-icons/{}/", folder(&site))),
        "{link}"
    );
}

#[then("it names no home screen picture")]
async fn it_names_no_home_screen_picture(world: &mut WebWorld) {
    assert_eq!(link_to(world, "apple-touch-icon"), None);
}

#[then("its theme colour for light is the green of the bars")]
async fn its_theme_colour_for_light_is_the_green_of_the_bars(world: &mut WebWorld) {
    let stylesheet = the_stylesheet(world).await;
    assert_eq!(
        theme_colour(world, "light"),
        Some(token(stylesheet, "--accent").light)
    );
}

#[then("its theme colour for dark is the black of the bars")]
async fn its_theme_colour_for_dark_is_the_black_of_the_bars(world: &mut WebWorld) {
    let stylesheet = the_stylesheet(world).await;
    assert_eq!(
        theme_colour(world, "dark"),
        Some(token(stylesheet, "--accent").dark)
    );
}

// How long it is kept -----------------------------------------------------------------------------

#[then("the answer may be kept by a shared cache")]
async fn the_answer_may_be_kept_by_a_shared_cache(world: &mut WebWorld) {
    let control = header(world, "cache-control");
    assert!(
        Regex::new(r"\bpublic\b")
            .expect("the pattern")
            .is_match(control),
        "{control}"
    );
    assert!(
        !Regex::new(r"\b(private|no-store|no-cache)\b")
            .expect("the pattern")
            .is_match(control),
        "{control}"
    );
}

#[then("the answer may be kept for a day")]
async fn the_answer_may_be_kept_for_a_day(world: &mut WebWorld) {
    let control = header(world, "cache-control");
    assert!(
        Regex::new(r"max-age=86400\b")
            .expect("the pattern")
            .is_match(control),
        "{control}"
    );
}

#[then("it does not name the manifest")]
async fn it_does_not_name_the_manifest(world: &mut WebWorld) {
    let answer = page_asked(world);
    assert_eq!(answer.status, 200, "The sitemap was not given.");
    assert!(!answer.body.contains("manifest"), "The sitemap names it.");
}

// The button --------------------------------------------------------------------------------------

// Scripting is off in these scenarios unless one switches it on, so this does no switching: it
// checks, since a scenario that said so with scripting on would pass whatever the page does
// without a script. A page that sets its own content from a script is left empty by a browser that
// runs none.
#[given("scripting is switched off")]
async fn scripting_is_switched_off(world: &mut WebWorld) {
    let page = world.page();
    page.set_content(
        r#"<p id="ran"></p><script>document.getElementById("ran").textContent = "yes";</script>"#,
        None,
    )
    .await
    .expect("the page's content set");
    assert_eq!(
        page.locator("#ran")
            .text_content()
            .await
            .expect("the paragraph read"),
        Some(String::new()),
        "Scripting is on in this scenario's browser."
    );
}

#[given("the terms of use page is open")]
async fn the_terms_of_use_page_is_open(world: &mut WebWorld) {
    world
        .page()
        .goto(&format!("{}/terms-of-use", world.base_url), None)
        .await
        .expect("the terms of use opened");
}

async fn open_try_home_page(world: &mut WebWorld) {
    telling(world, "x-forwarded-host", "try.croquetscores.com").await;
    world
        .page()
        .goto(&format!("{}/", world.base_url), None)
        .await
        .expect("the try website's home page opened");
}

#[given("the try website's home page is open")]
async fn the_try_websites_home_page_is_open(world: &mut WebWorld) {
    open_try_home_page(world).await;
}

#[when("the try website's home page is opened")]
async fn the_try_websites_home_page_is_opened(world: &mut WebWorld) {
    open_try_home_page(world).await;
}

// A browser has no way to be told it is an installed app, so the page is told what an installed
// one is: its display mode is standalone.
const AS_INSTALLED: &str = r#"
    var matched = window.matchMedia.bind(window);
    window.matchMedia = function (query) {
      if (query.indexOf("display-mode: standalone") === -1) {
        return matched(query);
      }
      return {
        matches: true,
        media: query,
        addEventListener: function () {},
        removeEventListener: function () {},
        addListener: function () {},
        removeListener: function () {}
      };
    };
"#;

async fn open_as_installed_app(world: &mut WebWorld) {
    world
        .context()
        .add_init_script(AS_INSTALLED)
        .await
        .expect("the browser told it is an installed app");
    world
        .page()
        .goto(&format!("{}/", world.base_url), None)
        .await
        .expect("the home page opened");
}

#[given("the site is open as an installed app")]
async fn the_site_is_open_as_an_installed_app(world: &mut WebWorld) {
    open_as_installed_app(world).await;
}

#[when("the site is opened as an installed app")]
async fn the_site_is_opened_as_an_installed_app(world: &mut WebWorld) {
    open_as_installed_app(world).await;
}

/// Runs `script` in the page, for what it does and not for what it returns.
async fn run(world: &WebWorld, script: &str) {
    world
        .page()
        .evaluate::<Value>(script, ())
        .await
        .unwrap_or_else(|failure| panic!("The page would not run it: {failure}"));
}

// What a browser sends a page that it can install: an event the page may stop the browser acting
// on, with the means to show the prompt when it chooses.
#[given("the browser says the site can be installed")]
#[when("the browser says the site can be installed")]
async fn the_browser_says_the_site_can_be_installed(world: &mut WebWorld) {
    run(
        world,
        r#"
      var offer = new Event("beforeinstallprompt", { cancelable: true });
      offer.prompt = function () {
        window.installWasAskedFor = true;
        return Promise.resolve();
      };
      // The reader's answer, which is not known until they give it.
      offer.userChoice = new Promise(function (answer) {
        window.answerInstallOffer = answer;
      });
      window.dispatchEvent(offer);
    "#,
    )
    .await;
}

#[when("the reader turns the offer down")]
async fn the_reader_turns_the_offer_down(world: &mut WebWorld) {
    run(
        world,
        r#"window.answerInstallOffer({ outcome: "dismissed" })"#,
    )
    .await;
}

// A browser that has said the site can be installed and then will not show the offer, as one does
// where the offer was already used.
#[given("the browser says the site can be installed but will not show the offer")]
#[when("the browser says the site can be installed but will not show the offer")]
async fn the_browser_says_the_site_can_be_installed_but_will_not_show_the_offer(
    world: &mut WebWorld,
) {
    run(
        world,
        r#"
      var offer = new Event("beforeinstallprompt", { cancelable: true });
      offer.prompt = function () {
        throw new Error("The offer was already used.");
      };
      window.dispatchEvent(offer);
    "#,
    )
    .await;
}

#[when("the browser says the site has been installed")]
async fn the_browser_says_the_site_has_been_installed(world: &mut WebWorld) {
    run(world, r#"window.dispatchEvent(new Event("appinstalled"));"#).await;
}

#[then("the page open links to the manifest")]
async fn the_page_open_links_to_the_manifest(world: &mut WebWorld) {
    let found = world
        .page()
        .locator(r#"link[rel="manifest"]"#)
        .count()
        .await
        .expect("the links counted");
    assert_eq!(found, 1);
}

#[given("the install button is pressed")]
#[when("the install button is pressed")]
async fn the_install_button_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator(".install-site")
        .click(None)
        .await
        .expect("the install button pressed");
}

#[then("the install button is shown")]
async fn the_install_button_is_shown(world: &mut WebWorld) {
    world
        .page()
        .locator(".install-site")
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Visible)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The install button was not shown: {failure}"));
}

#[then("the install button is not shown")]
async fn the_install_button_is_not_shown(world: &mut WebWorld) {
    let shown = world
        .page()
        .locator(".install-site")
        .is_visible()
        .await
        .expect("the install button looked for");
    assert!(!shown, "The install button is shown.");
}

#[then(expr = "the install button is at least {int} pixels tall")]
async fn the_install_button_is_at_least_pixels_tall(world: &mut WebWorld, pixels: u32) {
    let found = world
        .page()
        .locator(".install-site")
        .bounding_box()
        .await
        .expect("the install button measured")
        .expect("The install button is not on the page.");
    assert!(
        found.height >= f64::from(pixels),
        "It is {} pixels tall.",
        found.height
    );
}

#[then("the browser is asked to install the site")]
async fn the_browser_is_asked_to_install_the_site(world: &mut WebWorld) {
    let asked = world
        .page()
        .evaluate::<bool>("window.installWasAskedFor === true", ())
        .await
        .expect("the page asked");
    assert!(asked, "The browser was not asked to install the site.");
}
