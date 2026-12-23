//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: the list's help icon.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::attached;
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::{AriaRole, Locator};

fn list_help(world: &WebWorld) -> Locator {
    world.page().locator(".tournaments-bar a.dialog-help")
}

async fn list_help_drawn(world: &WebWorld) -> Locator {
    let help = list_help(world);
    help.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The list has no help icon: {failure}"));
    help
}

#[then(expr = "the list's help icon leads to {string}")]
async fn the_lists_help_icon_leads_to(world: &mut WebWorld, address: String) {
    let help = list_help_drawn(world).await;
    assert_eq!(
        help.get_attribute("href")
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be read: {failure}")),
        Some(address)
    );
}

#[then("the list's help icon opens another tab")]
async fn the_lists_help_icon_opens_another_tab(world: &mut WebWorld) {
    let help = list_help_drawn(world).await;
    assert_eq!(
        help.get_attribute("target")
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be read: {failure}")),
        Some("_blank".to_owned())
    );
}

#[then(expr = "the list has a help icon called {string}")]
async fn the_list_has_a_help_icon_called(world: &mut WebWorld, name: String) {
    assert_eq!(
        world
            .page()
            .locator(".tournaments-bar")
            .get_by_role(AriaRole::Link, Some(exact_role(&name)))
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be counted: {failure}")),
        1
    );
}

#[then(expr = "the list's help icon is level with {string}")]
async fn the_lists_help_icon_is_level_with(world: &mut WebWorld, label: String) {
    let icon = list_help_drawn(world)
        .await
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The help icon could not be measured: {failure}"));
    let button = world
        .page()
        .locator(".tournaments-bar")
        .get_by_role(AriaRole::Link, Some(exact_role(&label)));
    attached(&button).await;
    let button = button
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be measured: {failure}"));
    let (Some(icon), Some(button)) = (icon, button) else {
        panic!("One of them is not drawn.");
    };
    // On the same row: the icon's middle falls within the button's height.
    let middle = icon.y + icon.height / 2.0;
    assert!(
        middle >= button.y && middle <= button.y + button.height,
        "The icon's middle is {middle} pixels down, and {label} runs from {} to {}.",
        button.y,
        button.y + button.height
    );
}
