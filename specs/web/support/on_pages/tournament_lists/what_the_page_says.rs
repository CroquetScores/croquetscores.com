//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`: what
//! the page says.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::browsing::page_reads::nth;
use super::super::super::world::WebWorld;
use cucumber::then;
use playwright_rs::{AriaRole, GetByRoleOptions, Locator};

use super::{list, read, row_of, rows};

#[then(regex = r#"^the content has (the|no) heading "(.*)"$"#)]
async fn the_content_has_the_heading(world: &mut WebWorld, which: String, heading: String) {
    let count = read(
        world
            .page()
            .locator("main")
            .get_by_role(
                AriaRole::Heading,
                Some(
                    GetByRoleOptions::default()
                        .name(heading.clone())
                        .exact(true),
                ),
            )
            .count()
            .await,
        "The headings could not be counted",
    );
    assert_eq!(count, usize::from(which == "the"), "{heading}");
}

#[then(
    regex = r#"^"(.*)" is (not )?in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn is_in_the(world: &mut WebWorld, tournament: String, not: String, name: String) {
    let count = read(
        row_of(world, &name, &tournament).count().await,
        "The rows could not be counted",
    );
    assert_eq!(count, usize::from(not.is_empty()), "{tournament}");
}

#[then(
    regex = r#"^the (first|second|third) of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is "(.*)"$"#
)]
async fn the_nth_of_is(world: &mut WebWorld, which: String, name: String, tournament: String) {
    let found = read(
        nth(&rows(world, &name), ordinal(&which))
            .locator(".tournament-name")
            .text_content()
            .await,
        "The row could not be read",
    );
    assert_eq!(found.as_deref(), Some(tournament.as_str()));
}

fn say_none(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator(".tournament-list-none")
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) say there are none$"
)]
async fn say_there_are_none(world: &mut WebWorld, name: String) {
    let count = read(
        say_none(world, &name).count().await,
        "The list could not be read",
    );
    assert_eq!(count, 1);
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) do not say there are none$"
)]
async fn do_not_say_there_are_none(world: &mut WebWorld, name: String) {
    let count = read(
        say_none(world, &name).count().await,
        "The list could not be read",
    );
    assert_eq!(count, 0);
}
