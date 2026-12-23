//! The steps of `help_pages.feature`: the help of every language, as the running site sends it
//! (the steps that read it are in `support/locales/help_of_every_language.rs`, since the page about
//! the home screen is held to the same thing).
use std::sync::LazyLock;

use cucumber::{then, when};
use regex::Regex;

use crate::support::locales::help_of_every_language::{each_read, read_each};
use crate::support::world::WebWorld;

#[when(expr = "the {string} tournament's {string} page of each is read")]
async fn the_tournaments_page_of_each_is_read(world: &mut WebWorld, kind: String, page: String) {
    read_each(
        world,
        &format!("tournament-managers/{kind}-tournament/{page}"),
    )
    .await;
}

#[when("the first page of each is read")]
async fn the_first_page_of_each_is_read(world: &mut WebWorld) {
    read_each(world, "").await;
}

static ARTICLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<article class="help"[^>]*>([\s\S]*?)</article>"#).expect("the pattern")
});
static HREF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<a href="([^"]*)""#).expect("the pattern"));
static ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<li>([\s\S]*?)</li>").expect("the pattern"));
static PARAGRAPH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<p>([\s\S]*?)</p>").expect("the pattern"));
static STARTS_WITH_THE_QUESTIONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(?:<h1>[^<]*</h1>\s*)?<h2 id="popular-questions">"#).expect("the pattern")
});

/// The article of a page, which is what the page's own words make: the panel to ask a question
/// in, and the shell around it, are the site's and not the help's.
fn article_of(page: &str) -> &str {
    ARTICLE
        .captures(page)
        .and_then(|found| found.get(1))
        .map_or("", |found| found.as_str())
}

/// The list that follows the heading with the bookmark `id`, as the stylesheet finds it, as the
/// HTML between that list's tags.
fn list_after<'a>(html: &'a str, id: &str) -> &'a str {
    Regex::new(&format!(
        r#"<h2 id="{}">[\s\S]*?</h2>\s*<ul>([\s\S]*?)</ul>"#,
        regex::escape(id)
    ))
    .expect("the pattern")
    .captures(html)
    .and_then(|found| found.get(1))
    .map_or_else(
        || panic!("There is no list after the bookmark {id}."),
        |found| found.as_str(),
    )
}

fn hrefs_in(html: &str) -> Vec<&str> {
    HREF.captures_iter(html)
        .map(|each| each.get(1).map_or("", |href| href.as_str()))
        .collect()
}

#[then(expr = "each has {int} popular questions")]
async fn each_has_popular_questions(world: &mut WebWorld, count: usize) {
    for read in each_read(world) {
        assert_eq!(
            hrefs_in(list_after(article_of(&read.page), "popular-questions")).len(),
            count,
            "{}",
            read.tag
        );
    }
}

const PLACES: [&str; 7] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh",
];

#[then(expr = "the {word} popular question of each leads to {string}")]
async fn the_popular_question_of_each_leads_to(
    world: &mut WebWorld,
    number: String,
    address: String,
) {
    let at = PLACES
        .iter()
        .position(|place| *place == number)
        .unwrap_or_else(|| panic!("There is no {number} question."));
    for read in each_read(world) {
        assert_eq!(
            hrefs_in(list_after(article_of(&read.page), "popular-questions"))
                .get(at)
                .copied(),
            Some(address.as_str()),
            "{}",
            read.tag
        );
    }
}

#[then(expr = "each has {int} subjects")]
async fn each_has_subjects(world: &mut WebWorld, count: usize) {
    for read in each_read(world) {
        assert_eq!(
            hrefs_in(list_after(article_of(&read.page), "subjects")).len(),
            count,
            "{}",
            read.tag
        );
    }
}

#[then(expr = "each has a subject leading to {string}")]
async fn each_has_a_subject_leading_to(world: &mut WebWorld, address: String) {
    for read in each_read(world) {
        assert!(
            hrefs_in(list_after(article_of(&read.page), "subjects")).contains(&address.as_str()),
            "{} has no subject leading to {address}.",
            read.tag
        );
    }
}

// A card is a title and, in a paragraph of its own beneath, its words: a list item of two
// paragraphs.
#[then("each subject of each has words under its title")]
async fn each_subject_of_each_has_words_under_its_title(world: &mut WebWorld) {
    for read in each_read(world) {
        let tag = &read.tag;
        let items: Vec<&str> = ITEM
            .captures_iter(list_after(article_of(&read.page), "subjects"))
            .map(|item| item.get(1).map_or("", |inside| inside.as_str()))
            .collect();
        assert_eq!(items.len(), 5, "{tag}");
        for item in items {
            let paragraphs: Vec<&str> = PARAGRAPH
                .captures_iter(item)
                .map(|paragraph| paragraph.get(1).map_or("", |inside| inside.as_str()))
                .collect();
            assert_eq!(paragraphs.len(), 2, "{tag}: {item}");
            assert!(!paragraphs[1].trim().is_empty(), "{tag}");
        }
    }
}

// Nothing before the first section: the sentence that said what the help was for is not on the
// page. The page's title is the site's to place, above the panel and not in the article, so the
// article begins with the popular questions.
#[then("each has the popular questions straight after its title")]
async fn each_has_the_popular_questions_straight_after_its_title(world: &mut WebWorld) {
    for read in each_read(world) {
        let article = article_of(&read.page).trim();
        assert!(
            STARTS_WITH_THE_QUESTIONS.is_match(article),
            "{}: {article}",
            read.tag
        );
    }
}
