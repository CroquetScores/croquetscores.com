//! What is the page of the tournaments between two days' own. What its list shares with the home
//! page's and a year's is said in `specs/web-units/support/tournamentLists.ts`. The TypeScript
//! steps are `specs/web/public/tournaments-in-days/tournamentsInDays.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::support::tournament_lists::rows;
use crate::support::world::WebWorld;

/// What a scenario said of the days and the page.
#[derive(Default)]
struct Said<'a> {
    from: Option<&'a str>,
    to: Option<&'a str>,
    page: Option<u32>,
}

/// The address the page is at, with whatever of the days and the page a scenario said, written
/// as an address writes them.
fn address_of(world: &WebWorld, said: &Said<'_>) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    if let Some(from) = said.from {
        query.append_pair("from", from);
    }
    if let Some(to) = said.to {
        query.append_pair("to", to);
    }
    if let Some(page) = said.page {
        query.append_pair("page", &page.to_string());
    }
    let written = query.finish();
    if written.is_empty() {
        format!("{}/tournaments", world.base_url)
    } else {
        format!("{}/tournaments?{written}", world.base_url)
    }
}

async fn open(world: &WebWorld, said: &Said<'_>) {
    world
        .page()
        .goto(&address_of(world, said), None)
        .await
        .unwrap_or_else(|failure| panic!("The tournaments would not open: {failure}"));
}

#[given("the tournaments are open")]
async fn the_tournaments_are_open(world: &mut WebWorld) {
    open(world, &Said::default()).await;
}

#[when("the tournaments are opened")]
async fn the_tournaments_are_opened(world: &mut WebWorld) {
    open(world, &Said::default()).await;
}

#[given(expr = "the tournaments from {string} to {string} are open")]
async fn the_tournaments_from_to_are_open(world: &mut WebWorld, from: String, to: String) {
    let said = Said {
        from: Some(&from),
        to: Some(&to),
        page: None,
    };
    open(world, &said).await;
}

#[when(expr = "the tournaments from {string} to {string} are opened")]
async fn the_tournaments_from_to_are_opened(world: &mut WebWorld, from: String, to: String) {
    let said = Said {
        from: Some(&from),
        to: Some(&to),
        page: None,
    };
    open(world, &said).await;
}

#[given(expr = "the tournaments from {string} to {string} are open at page {int}")]
async fn the_tournaments_from_to_are_open_at_page(
    world: &mut WebWorld,
    from: String,
    to: String,
    page: u32,
) {
    let said = Said {
        from: Some(&from),
        to: Some(&to),
        page: Some(page),
    };
    open(world, &said).await;
}

#[when(expr = "the tournaments from {string} to {string} are opened at page {int}")]
async fn the_tournaments_from_to_are_opened_at_page(
    world: &mut WebWorld,
    from: String,
    to: String,
    page: u32,
) {
    let said = Said {
        from: Some(&from),
        to: Some(&to),
        page: Some(page),
    };
    open(world, &said).await;
}

#[when(expr = "the tournaments are opened from {string} only")]
async fn the_tournaments_are_opened_from_only(world: &mut WebWorld, from: String) {
    let said = Said {
        from: Some(&from),
        ..Said::default()
    };
    open(world, &said).await;
}

#[when(expr = "the tournaments are opened to {string} only")]
async fn the_tournaments_are_opened_to_only(world: &mut WebWorld, to: String) {
    let said = Said {
        to: Some(&to),
        ..Said::default()
    };
    open(world, &said).await;
}

fn field_of(world: &WebWorld, field: &str) -> Locator {
    world.page().locator(format!(
        r#"form.tournament-filter input[name="{}"]"#,
        field.to_lowercase()
    ))
}

async fn value_of(found: &Locator) -> String {
    found
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The field could not be read: {failure}"))
}

// The days are chosen in the filter's own fields, whatever language their labels are in.
#[given(regex = r#"^"(.*)" is chosen as (From|To)$"#)]
#[when(regex = r#"^"(.*)" is chosen as (From|To)$"#)]
async fn is_chosen_as(world: &mut WebWorld, day: String, field: String) {
    field_of(world, &field)
        .fill(&day, None)
        .await
        .unwrap_or_else(|failure| panic!("{day} could not be chosen as {field}: {failure}"));
}

#[then(regex = r#"^"(.*)" is (From|To)$"#)]
async fn is_from_or_to(world: &mut WebWorld, day: String, field: String) {
    assert_eq!(value_of(&field_of(world, &field)).await, day);
}

#[then("To is left empty")]
async fn to_is_left_empty(world: &mut WebWorld) {
    assert_eq!(value_of(&field_of(world, "to")).await, "");
}

// What the browser holds against To, and not the words it says it in, which are the browser's
// own and in the reader's language.
#[then("the filter's To is said to be too early")]
async fn the_filters_to_is_said_to_be_too_early(world: &mut WebWorld) {
    let too_early = field_of(world, "to")
        .evaluate::<bool, ()>("(to) => to.validity.rangeUnderflow", None)
        .await
        .unwrap_or_else(|failure| panic!("The field could not be read: {failure}"));
    assert!(too_early, "To is not said to be too early.");
}

#[then(regex = r#"^"(.*)" is the (country|region|sport) chosen$"#)]
async fn is_the_chosen(world: &mut WebWorld, words: String, field: String) {
    let chosen = world
        .page()
        .locator(format!(
            r#"form.tournament-filter select[name="{field}"] option:checked"#
        ))
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The {field} could not be read: {failure}"));
    assert_eq!(chosen, Some(words));
}

#[then(regex = r"^(\d+) of the days' tournaments (?:is|are) listed$")]
async fn of_the_days_tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let listed = rows(world, "days' tournaments")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be counted: {failure}"));
    assert_eq!(listed, count);
}

// Said by the page in the reader's language, so the words are the scenario's.
#[then(expr = "the page is said to be {string}")]
async fn the_page_is_said_to_be(world: &mut WebWorld, words: String) {
    drawn(world).await;
    let said = world
        .page()
        .locator(".tournament-pages .tournament-page")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(said.as_deref().map(str::trim), Some(words.as_str()));
}

#[then("no page is said")]
async fn no_page_is_said(world: &mut WebWorld) {
    drawn(world).await;
    let count = world
        .page()
        .locator(".tournament-pages")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The pages could not be counted: {failure}"));
    assert_eq!(count, 0);
}

/// The admin draws its list once it has been asked for, so a page is read only once it has a
/// row; the public pages are drawn whole, and have one already.
async fn drawn(world: &WebWorld) {
    world
        .page()
        .locator(".tournaments > .tournament, .tournament-list tbody tr")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No tournament was drawn: {failure}"));
}

fn way_to(world: &WebWorld, which: &str) -> Locator {
    world.page().locator(format!(
        r#".tournament-pages a[rel="{}"]"#,
        if which == "previous" { "prev" } else { "next" }
    ))
}

#[then(regex = r"^the way to turn to the (previous|next) page is (not )?offered$")]
async fn the_way_to_turn_to_the_page_is_offered(world: &mut WebWorld, which: String, not: String) {
    drawn(world).await;
    let count = way_to(world, &which)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The ways could not be counted: {failure}"));
    assert_eq!(count, usize::from(not.is_empty()));
}

async fn text_of(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default()
}

fn one_space_between(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

// What a sighted reader reads, arrows and all, with the space the markup puts between them taken
// as one.
#[then(regex = r#"^the way to turn to the (previous|next) page reads "(.*)"$"#)]
async fn the_way_to_turn_to_the_page_reads(world: &mut WebWorld, which: String, words: String) {
    drawn(world).await;
    assert_eq!(
        one_space_between(&text_of(&way_to(world, &which)).await),
        words
    );
}

// What a screen reader is told, which is the link without what is hidden from it.
#[then(regex = r#"^the way to turn to the (previous|next) page is named "(.*)"$"#)]
async fn the_way_to_turn_to_the_page_is_named(world: &mut WebWorld, which: String, name: String) {
    drawn(world).await;
    let link = way_to(world, &which);
    let mut said = text_of(&link).await;
    for hidden in link
        .locator(r#"[aria-hidden="true"]"#)
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("What is hidden could not be read: {failure}"))
    {
        said = said.replacen(&hidden, "", 1);
    }
    assert_eq!(one_space_between(&said), name);
}
