//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`:
//! sorting, and the filter.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::world::WebWorld;
use cucumber::{given, then};
use playwright_rs::{AriaRole, GetByRoleOptions, WaitForOptions, WaitForState};

use super::opening_and_doing::filter_field;
use super::{heading_of, headings, read};

fn announced(how: &str) -> &'static str {
    match how {
        "ascending" | "smallest" => "ascending",
        "descending" | "largest" => "descending",
        _ => panic!("A column is not sorted {how}."),
    }
}

#[then(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is (?:marked|announced) as sorted (?:from the )?(smallest|largest|ascending|descending)$"#
)]
async fn the_column_is_marked_as_sorted(
    world: &mut WebWorld,
    column: String,
    name: String,
    how: String,
) {
    let sorted = read(
        heading_of(world, &name, &column)
            .get_attribute("aria-sort")
            .await,
        "The heading could not be read",
    );
    assert_eq!(sorted.as_deref(), Some(announced(&how)));
}

#[then(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is not marked as sorted$"#
)]
async fn the_column_is_not_marked_as_sorted(world: &mut WebWorld, column: String, name: String) {
    let sorted = read(
        heading_of(world, &name, &column)
            .get_attribute("aria-sort")
            .await,
        "The heading could not be read",
    );
    assert_eq!(sorted, None);
}

#[then(
    regex = r"^no column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is marked as sorted$"
)]
async fn no_column_is_marked_as_sorted(world: &mut WebWorld, name: String) {
    let count = read(
        headings(world, &name)
            .and_(&world.page().locator("[aria-sort]"))
            .count()
            .await,
        "The headings could not be counted",
    );
    assert_eq!(count, 0);
}

async fn arrow_of(world: &WebWorld, name: &str, column: &str) -> Option<char> {
    let said = read(
        heading_of(world, name, column).text_content().await,
        "The heading could not be read",
    )
    .unwrap_or_default();
    said.trim()
        .chars()
        .next()
        .filter(|first| ['↑', '↓'].contains(first))
}

#[then(
    regex = r#"^the heading "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) begins with an arrow pointing (up|down)$"#
)]
async fn the_heading_begins_with_an_arrow(
    world: &mut WebWorld,
    column: String,
    name: String,
    way: String,
) {
    assert_eq!(
        arrow_of(world, &name, &column).await,
        Some(if way == "up" { '↑' } else { '↓' })
    );
}

#[then(
    regex = r#"^the heading "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) has no arrow$"#
)]
async fn the_heading_has_no_arrow(world: &mut WebWorld, column: String, name: String) {
    assert_eq!(arrow_of(world, &name, &column).await, None);
}

async fn offered_in(world: &WebWorld, field: &str) -> Vec<String> {
    let found = filter_field(world, field);
    if read(found.count().await, "The filter could not be read") == 0 {
        return Vec::new();
    }
    read(
        found
            .locator(r#"option:not([value=""])"#)
            .all_text_contents()
            .await,
        "The choices could not be read",
    )
}

#[then(regex = r#"^"(.*)" is (not )?offered as a (country|region|sport)$"#)]
async fn is_offered_as_a(world: &mut WebWorld, choice: String, not: String, field: String) {
    let offered = offered_in(world, &field).await;
    assert_eq!(
        offered.contains(&choice),
        not.is_empty(),
        "The {field}s offered are {offered:?}."
    );
}

// The one place a page is drawn again by a script: the regions follow the country as it is
// chosen, from a list fetched once, so these two wait for it.
#[given(regex = r#"^"(.*)" is soon offered as a region$"#)]
#[then(regex = r#"^"(.*)" is soon offered as a region$"#)]
async fn is_soon_offered_as_a_region(world: &mut WebWorld, choice: String) {
    read(
        filter_field(world, "region")
            .get_by_role(
                AriaRole::Option,
                Some(GetByRoleOptions::default().name(choice.clone()).exact(true)),
            )
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .build(),
            )
            .await,
        &format!("{choice} was never offered as a region"),
    );
}

#[then("no region is soon offered")]
async fn no_region_is_soon_offered(world: &mut WebWorld) {
    read(
        filter_field(world, "region")
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Detached)
                    .build(),
            )
            .await,
        "The regions are still offered",
    );
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) country offered is "(.*)"$"#
)]
async fn the_nth_country_offered_is(world: &mut WebWorld, which: String, country: String) {
    let offered = offered_in(world, "country").await;
    assert_eq!(offered.get(ordinal(&which)), Some(&country));
}

#[then(regex = r"^the country list has (\d+) lines? drawn in it$")]
async fn the_country_list_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    let found = read(
        filter_field(world, "country").locator("hr").count().await,
        "The lines could not be counted",
    );
    assert_eq!(found, count);
}

#[then("no region is offered")]
async fn no_region_is_offered(world: &mut WebWorld) {
    assert_eq!(offered_in(world, "region").await, Vec::<String>::new());
}

#[then(regex = r"^the notice about tournaments before November 2026 is (not )?shown$")]
async fn the_notice_about_tournaments_before_november_2026_is_shown(
    world: &mut WebWorld,
    not: String,
) {
    let count = read(
        world
            .page()
            .locator(".tournament-filter-notice")
            .count()
            .await,
        "The notice could not be looked for",
    );
    assert_eq!(count, usize::from(not.is_empty()));
}

// Not even the list to choose one from, as on a sport's own page.
#[then("no sport is offered")]
async fn no_sport_is_offered(world: &mut WebWorld) {
    let count = read(
        filter_field(world, "sport").count().await,
        "The filter could not be read",
    );
    assert_eq!(count, 0);
}
