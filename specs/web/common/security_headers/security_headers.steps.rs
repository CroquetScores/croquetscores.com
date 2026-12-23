//! The steps of `security_headers.feature`: what the running site answered last, asked with a
//! plain request, since what is read is the headers the site sends and not what a browser makes
//! of them.
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cucumber::{then, when};
use reqwest::header::HeaderMap;
use sha2::{Digest, Sha256};

use crate::support::asking::http::client;
use crate::support::asking::plain_requests::{Answered, keep_answer};
use crate::support::world::WebWorld;

/// The headers of what the site answered last.
struct Headers(HeaderMap);

/// What the site answered last, as text.
struct Body(String);

async fn asked(world: &mut WebWorld, url: &str) {
    let response = client()
        .get(format!("{}{url}", world.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{url} was not answered: {failure}"));
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    // Read to the end, which also leaves the connection clean.
    let body = response.text().await.unwrap_or_default();
    // Kept as the answer of a plain request as well, so that a feature that reads a page by what
    // it links (years_fitted.feature) can ask for it in the same words as this one.
    keep_answer(
        world,
        Answered {
            status,
            headers: headers.clone(),
            body: body.clone(),
        },
    );
    world.keep(Headers(headers));
    world.keep(Body(body));
}

fn header<'a>(world: &'a WebWorld, name: &str) -> &'a str {
    let Headers(headers) = world
        .kept::<Headers>()
        .expect("Nothing has been asked for.");
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_else(|| panic!("The answer has no {name} header."))
}

/// What the policy says about one kind of thing, as the places it names.
fn policy_for(world: &WebWorld, directive: &str) -> Vec<String> {
    header(world, "content-security-policy")
        .split(';')
        .map(|part| part.split_whitespace().collect::<Vec<_>>())
        .find(|words| words.first() == Some(&directive))
        .unwrap_or_else(|| panic!("The policy says nothing of {directive}."))[1..]
        .iter()
        .map(|&place| place.to_owned())
        .collect()
}

#[when("a reader asks for a page")]
async fn a_reader_asks_for_a_page(world: &mut WebWorld) {
    asked(world, "/").await;
}

#[when(expr = "a reader asks for the page at {string}")]
async fn a_reader_asks_for_the_page_at(world: &mut WebWorld, address: String) {
    asked(world, &address).await;
}

#[when("a reader asks for a page that is not there")]
async fn a_reader_asks_for_a_page_that_is_not_there(world: &mut WebWorld) {
    asked(world, "/nothing-here").await;
}

#[when("a reader asks for a file that is not a page")]
async fn a_reader_asks_for_a_file_that_is_not_a_page(world: &mut WebWorld) {
    // Found as a reader's browser would find it: in the page's own markup.
    let page = client()
        .get(format!("{}/", world.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .send()
        .await
        .expect("the home page answered")
        .text()
        .await
        .expect("the home page read");
    let href = regex::Regex::new(r#"href="(/assets/[^"]+\.css)""#)
        .expect("the pattern")
        .captures(&page)
        .map(|found| found[1].to_owned())
        .expect("The page names no stylesheet.");
    asked(world, &href).await;
}

#[then("it asks to be reached only over a secure connection")]
async fn it_asks_to_be_reached_only_over_a_secure_connection(world: &mut WebWorld) {
    let said = header(world, "strict-transport-security");
    assert!(
        regex::Regex::new(r"max-age=\d+")
            .expect("the pattern")
            .is_match(said),
        "{said}"
    );
}

#[then("it asks for that for a year")]
async fn it_asks_for_that_for_a_year(world: &mut WebWorld) {
    let said = header(world, "strict-transport-security");
    assert!(said.contains("max-age=31536000"), "{said}");
}

#[then("it does not ask for that of the sites beneath this one")]
async fn it_does_not_ask_for_that_of_the_sites_beneath_this_one(world: &mut WebWorld) {
    let said = header(world, "strict-transport-security");
    assert!(!said.to_lowercase().contains("includesubdomains"), "{said}");
}

#[then("it asks that its kind is not guessed")]
async fn it_asks_that_its_kind_is_not_guessed(world: &mut WebWorld) {
    assert_eq!(header(world, "x-content-type-options"), "nosniff");
}

#[then("it asks not to be framed")]
async fn it_asks_not_to_be_framed(world: &mut WebWorld) {
    assert_eq!(header(world, "x-frame-options"), "DENY");
}

#[then("it has a policy")]
async fn it_has_a_policy(world: &mut WebWorld) {
    assert_ne!(header(world, "content-security-policy"), "");
}

#[then("its policy allows no site to frame it")]
async fn its_policy_allows_no_site_to_frame_it(world: &mut WebWorld) {
    assert_eq!(policy_for(world, "frame-ancestors"), ["'none'"]);
}

#[then("its policy allows loading from the site")]
async fn its_policy_allows_loading_from_the_site(world: &mut WebWorld) {
    assert!(
        policy_for(world, "default-src")
            .iter()
            .any(|place| place == "'self'")
    );
}

#[then("its policy allows nothing else by default")]
async fn its_policy_allows_nothing_else_by_default(world: &mut WebWorld) {
    assert_eq!(policy_for(world, "default-src"), ["'self'"]);
}

#[then("its policy allows no plug-ins")]
async fn its_policy_allows_no_plug_ins(world: &mut WebWorld) {
    assert_eq!(policy_for(world, "object-src"), ["'none'"]);
}

#[then("its policy allows no other base address")]
async fn its_policy_allows_no_other_base_address(world: &mut WebWorld) {
    assert_eq!(policy_for(world, "base-uri"), ["'self'"]);
}

#[then(expr = "its policy allows scripts from {string}")]
async fn its_policy_allows_scripts_from(world: &mut WebWorld, place: String) {
    assert!(policy_for(world, "script-src").contains(&place));
}

#[then(expr = "its policy allows forms to be sent to {string}")]
async fn its_policy_allows_forms_to_be_sent_to(world: &mut WebWorld, place: String) {
    assert!(policy_for(world, "form-action").contains(&place));
}

#[then("its policy allows forms to be sent to nowhere else")]
async fn its_policy_allows_forms_to_be_sent_to_nowhere_else(world: &mut WebWorld) {
    let named = [
        "'self'",
        "https://www.paypal.com",
        "https://accounts.google.com",
    ];
    for place in policy_for(world, "form-action") {
        assert!(
            named.contains(&place.as_str()),
            "Forms may be sent to {place}."
        );
    }
}

#[then(expr = "its policy allows frames from {string}")]
async fn its_policy_allows_frames_from(world: &mut WebWorld, place: String) {
    assert!(policy_for(world, "frame-src").contains(&place));
}

#[then(expr = "its policy allows requests to {string}")]
async fn its_policy_allows_requests_to(world: &mut WebWorld, place: String) {
    assert!(policy_for(world, "connect-src").contains(&place));
}

// The place exactly as written, so that a path beneath it, which is what is named in its stead,
// is not taken for it.
#[then(expr = "its policy does not allow scripts from {string}")]
async fn its_policy_does_not_allow_scripts_from(world: &mut WebWorld, place: String) {
    assert!(
        !policy_for(world, "script-src").contains(&place),
        "Scripts may be run from the whole of {place}."
    );
}

#[then(expr = "its policy does not allow frames from {string}")]
async fn its_policy_does_not_allow_frames_from(world: &mut WebWorld, place: String) {
    assert!(
        !policy_for(world, "frame-src").contains(&place),
        "Frames may be shown from the whole of {place}."
    );
}

#[then(expr = "its policy does not allow requests to {string}")]
async fn its_policy_does_not_allow_requests_to(world: &mut WebWorld, place: String) {
    assert!(
        !policy_for(world, "connect-src").contains(&place),
        "Requests may be sent to the whole of {place}."
    );
}

#[then("its policy allows frames from the site")]
async fn its_policy_allows_frames_from_the_site(world: &mut WebWorld) {
    assert!(
        policy_for(world, "frame-src")
            .iter()
            .any(|place| place == "'self'")
    );
}

/// The text of every script written into the page asked for last, as a browser runs it: a script
/// that names a file is the file's, and a block of data is not run at all.
fn scripts_written_into(world: &WebWorld) -> Vec<String> {
    let Body(body) = world.kept::<Body>().expect("Nothing has been asked for.");
    let script = regex::Regex::new(r"(?s)<script([^>]*)>(.*?)</script>").expect("the pattern");
    let data = regex::Regex::new(r#"type="application/(ld\+)?json""#).expect("the pattern");
    script
        .captures_iter(body)
        .filter(|found| !found[1].contains("src=") && !data.is_match(&found[1]))
        .map(|found| found[2].to_owned())
        .collect()
}

// A hash named is what makes a browser that knows hashes pass over 'unsafe-inline', which is there
// for the ones that do not.
#[then("its policy names the scripts written into a page by their hashes")]
async fn its_policy_names_the_scripts_written_into_a_page_by_their_hashes(world: &mut WebWorld) {
    let allowed = policy_for(world, "script-src");
    assert!(
        allowed.iter().any(|place| place.starts_with("'sha256-")),
        "{allowed:?}"
    );
}

#[then("it has no style written into it")]
async fn it_has_no_style_written_into_it(world: &mut WebWorld) {
    let Body(body) = world.kept::<Body>().expect("Nothing has been asked for.");
    // A style element, or a style attribute on any element, which is all the policy refuses: a
    // style set by a script through the element's style property is not written into the page.
    let written = regex::Regex::new(r"(?i)<style[\s>]|\sstyle\s*=").expect("the pattern");
    assert!(
        !written.is_match(body),
        "The page has a style written into it: {:?}",
        written
            .find(body)
            .map(|found| body[found.start()..].chars().take(80).collect::<String>())
    );
}

#[then("it has a script written into it")]
async fn it_has_a_script_written_into_it(world: &mut WebWorld) {
    assert!(
        !scripts_written_into(world).is_empty(),
        "The page has no script written into it."
    );
}

#[then("every script written into it is one its policy allows")]
async fn every_script_written_into_it_is_one_its_policy_allows(world: &mut WebWorld) {
    let allowed = policy_for(world, "script-src");
    for script in scripts_written_into(world) {
        let hash = format!(
            "'sha256-{}'",
            STANDARD.encode(Sha256::digest(script.as_bytes()))
        );
        assert!(
            allowed.contains(&hash),
            "The policy does not name {hash}, the script:\n{script}"
        );
    }
}

/// A directive is held to the places named for it, so that a place added to one by mistake is
/// noticed, and not only the places the scenarios above ask for.
fn only_these(world: &WebWorld, directive: &str, named: &[&str]) {
    let mut found = policy_for(world, directive);
    found.sort();
    let mut named: Vec<String> = named.iter().map(|&place| place.to_owned()).collect();
    named.sort();
    assert_eq!(found, named);
}

// A script of the site's own, written into a page, is named by its hash, and those are the
// scenarios' above to hold, so here a hash stands for nowhere.
#[then("its policy allows scripts from nowhere else")]
async fn its_policy_allows_scripts_from_nowhere_else(world: &mut WebWorld) {
    let named = [
        "'self'",
        "'unsafe-inline'",
        "https://www.google.com/recaptcha/",
        "https://www.gstatic.com/recaptcha/",
        "https://static.cloudflareinsights.com",
    ];
    for place in policy_for(world, "script-src") {
        assert!(
            named.contains(&place.as_str()) || place.starts_with("'sha256-"),
            "Scripts may be run from {place}."
        );
    }
}

#[then("its policy allows requests to nowhere else")]
async fn its_policy_allows_requests_to_nowhere_else(world: &mut WebWorld) {
    only_these(
        world,
        "connect-src",
        &[
            "'self'",
            "https://www.google.com/recaptcha/",
            "https://cloudflareinsights.com",
        ],
    );
}

#[then("its policy allows images from nowhere else")]
async fn its_policy_allows_images_from_nowhere_else(world: &mut WebWorld) {
    only_these(world, "img-src", &["'self'", "data:"]);
}

#[then("its policy allows styles from nowhere else")]
async fn its_policy_allows_styles_from_nowhere_else(world: &mut WebWorld) {
    only_these(world, "style-src", &["'self'"]);
}

#[then("its policy allows frames from nowhere else")]
async fn its_policy_allows_frames_from_nowhere_else(world: &mut WebWorld) {
    only_these(
        world,
        "frame-src",
        &["'self'", "https://www.google.com/recaptcha/"],
    );
}

#[then("it asks that another site is told only the site's address")]
async fn it_asks_that_another_site_is_told_only_the_sites_address(world: &mut WebWorld) {
    assert_eq!(
        header(world, "referrer-policy"),
        "strict-origin-when-cross-origin"
    );
}

/// The features the permissions policy names, each with the places it allows it from.
fn permitted(world: &WebWorld) -> Vec<(String, String)> {
    header(world, "permissions-policy")
        .split(',')
        .filter_map(|part| part.trim().split_once('='))
        .map(|(feature, places)| (feature.trim().to_owned(), places.trim().to_owned()))
        .collect()
}

#[then(expr = "it may not ask for the {string}")]
async fn it_may_not_ask_for_the(world: &mut WebWorld, thing: String) {
    let permitted = permitted(world);
    let places = permitted
        .iter()
        .find(|(feature, _)| *feature == thing)
        .map(|(_, places)| places.as_str());
    // An empty list is how the policy says nowhere, this site included.
    assert_eq!(places, Some("()"), "{permitted:?}");
}

#[then("it keeps its window from the pages of other sites")]
async fn it_keeps_its_window_from_the_pages_of_other_sites(world: &mut WebWorld) {
    assert_eq!(header(world, "cross-origin-opener-policy"), "same-origin");
}
