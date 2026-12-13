//! The steps of `page_description.feature`: a page's title, its description and its preview, read
//! from the markup the site sends for a page asked for with a plain request
//! (`support/public_pages.rs`).
use cucumber::{given, then};

use crate::support::public_pages::{MetaBy, ask_for, meta_content, page_asked, title_of};
use crate::support::world::WebWorld;

/// The home page's description, kept for the steps that say a page says what another does.
struct HomeDescription(String);

fn description_of(world: &WebWorld) -> String {
    meta_content(world, MetaBy::Name, "description").expect("The page has no description.")
}

fn preview_of(world: &WebWorld, property: &str) -> String {
    meta_content(world, MetaBy::Property, &format!("og:{property}"))
        .unwrap_or_else(|| panic!("The preview has no {property}."))
}

#[then(expr = "its title is {string}")]
async fn its_title_is(world: &mut WebWorld, title: String) {
    assert_eq!(title_of(world), title);
}

#[then(expr = "its title ends with {string}")]
async fn its_title_ends_with(world: &mut WebWorld, end: String) {
    let title = title_of(world);
    assert!(title.ends_with(&end), "{title} does not end so.");
}

#[then(expr = "its description names {string}")]
async fn its_description_names(world: &mut WebWorld, text: String) {
    let description = description_of(world);
    assert!(
        description.contains(&text),
        "{description} does not name {text}."
    );
}

#[then(expr = "its description does not name {string}")]
async fn its_description_does_not_name(world: &mut WebWorld, text: String) {
    let description = description_of(world);
    assert!(
        !description.to_lowercase().contains(&text.to_lowercase()),
        "{description} names {text}."
    );
}

// The country as the language's own words say it. Written out here as the TypeScript step writes
// it, since this specs crate reads nothing of the site's words.
#[then(expr = "its description names the country as it is said in {string}")]
async fn its_description_names_the_country_as_it_is_said_in(
    world: &mut WebWorld,
    language: String,
) {
    assert_eq!(language, "cs", "Only Czech is read here.");
    let said = "Nový Zéland";
    let description = description_of(world);
    assert!(
        description.contains(said),
        "{description} does not name {said}."
    );
}

#[given(expr = "the home page is asked for at {string}")]
async fn the_home_page_is_asked_for_at(world: &mut WebWorld, address: String) {
    ask_for(world, "/", &address, None).await;
    let home = description_of(world);
    world.keep(HomeDescription(home));
}

#[then("its description is the home page's")]
async fn its_description_is_the_home_pages(world: &mut WebWorld) {
    let HomeDescription(home) = world
        .kept::<HomeDescription>()
        .expect("The home page was not asked for.");
    assert_eq!(&description_of(world), home);
}

#[then(expr = "its description is no longer than {int} characters")]
async fn its_description_is_no_longer_than_characters(world: &mut WebWorld, most: usize) {
    let description = description_of(world);
    assert!(
        description.chars().count() <= most,
        "{description} is {} characters long.",
        description.chars().count()
    );
}

#[then("its description ends with an ellipsis")]
async fn its_description_ends_with_an_ellipsis(world: &mut WebWorld) {
    let description = description_of(world);
    assert!(description.ends_with('…'), "{description}");
}

// Cut between words: the last word left is a whole word of what the description was made from,
// and not the start of one. What it was made from is the tournament's name, its sport and the
// country it is played in, which the scenario says.
#[then("its description is cut between two words")]
async fn its_description_is_cut_between_two_words(world: &mut WebWorld) {
    let description = description_of(world);
    let kept: String = {
        let mut characters = description.chars();
        characters.next_back();
        characters.collect()
    };
    let name = regex::Regex::new(r"<title>([^<]*) — ")
        .expect("the pattern")
        .captures(&page_asked(world).body)
        .map(|found| found[1].replace("&amp;", "&"))
        .expect("The page has no title to read the name from.");
    let made_from = [
        name.as_str(),
        "Association Croquet",
        "South Georgia and the South Sandwich Islands",
    ]
    .join(" ");
    let whole_words: Vec<&str> = made_from.split(' ').collect();
    let last = kept.split(' ').next_back().unwrap_or_default();
    let last = last.strip_suffix(',').unwrap_or(last);
    assert!(
        whole_words.contains(&last),
        "{last} is the start of a word."
    );
    assert!(!kept.ends_with(' '), "The description ends in a space.");
}

#[then("the page has no element made from the name")]
async fn the_page_has_no_element_made_from_the_name(world: &mut WebWorld) {
    assert!(!page_asked(world).body.contains("<b>Open</b>"));
}

#[then(expr = "its preview title is {string}")]
async fn its_preview_title_is(world: &mut WebWorld, title: String) {
    assert_eq!(preview_of(world, "title"), title);
}

#[then("its preview description is its description")]
async fn its_preview_description_is_its_description(world: &mut WebWorld) {
    assert_eq!(preview_of(world, "description"), description_of(world));
}

#[then(expr = "its preview address is {string}")]
async fn its_preview_address_is(world: &mut WebWorld, address: String) {
    assert_eq!(preview_of(world, "url"), address);
}

#[then(expr = "its preview type is {string}")]
async fn its_preview_type_is(world: &mut WebWorld, kind: String) {
    assert_eq!(preview_of(world, "type"), kind);
}

#[then(expr = "its preview site is {string}")]
async fn its_preview_site_is(world: &mut WebWorld, site: String) {
    assert_eq!(preview_of(world, "site_name"), site);
}

#[then(expr = "its preview language is {string}")]
async fn its_preview_language_is(world: &mut WebWorld, locale: String) {
    assert_eq!(preview_of(world, "locale"), locale);
}

#[then("it has no preview picture")]
async fn it_has_no_preview_picture(world: &mut WebWorld) {
    assert_eq!(meta_content(world, MetaBy::Property, "og:image"), None);
}

#[then("its card is a summary")]
async fn its_card_is_a_summary(world: &mut WebWorld) {
    assert_eq!(
        meta_content(world, MetaBy::Name, "twitter:card").as_deref(),
        Some("summary")
    );
}

#[then("it has no description")]
async fn it_has_no_description(world: &mut WebWorld) {
    assert_eq!(meta_content(world, MetaBy::Name, "description"), None);
}

#[then("it has no preview")]
async fn it_has_no_preview(world: &mut WebWorld) {
    assert_eq!(meta_content(world, MetaBy::Property, "og:title"), None);
}
