//! The steps of `commentary.feature`, in `public/tournaments/commentary/commentary.steps.rs`: the
//! commentary.

use crate::support::browsing::browser::with_scripting;
use crate::support::browsing::matching::exact_role;
use crate::support::on_pages::pages::{loaded, opened};
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::{AriaRole, Locator};

use super::{comment_at, comment_box, exactly, sent, settled, text_of};

#[then(expr = "the commentary is shown as written by {string}")]
async fn the_commentary_is_shown_as_written_by(world: &mut WebWorld, writer: String) {
    assert_eq!(
        text_of(&world.page().locator("main .commentary-writer")).await,
        writer
    );
}

#[then(regex = r"^the commentary page (says|does not say) there are no comments$")]
async fn the_commentary_page_says_there_are_no_comments(world: &mut WebWorld, says: String) {
    let none = world.page().locator("main .comments-none");
    if says == "says" {
        settled(&none).await;
    }
    assert_eq!(
        none.count().await.expect("the words counted"),
        usize::from(says == "says")
    );
}

// Something the page holds only while it is not loaded again, so that a page drawn again, which
// would be a new one, is told from the one remembered.
#[given("the page as it is now is remembered")]
async fn the_page_as_it_is_now_is_remembered(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<serde_json::Value>("globalThis.rememberedByTheScenario = true", ())
        .await
        .expect("the page marked");
}

#[then("the page is the one remembered")]
async fn the_page_is_the_one_remembered(world: &mut WebWorld) {
    let remembered: bool = world
        .page()
        .evaluate("globalThis.rememberedByTheScenario === true", ())
        .await
        .expect("the page asked");
    assert!(remembered, "The page has been drawn again.");
}

#[then(regex = r#"^the (first|second|third|last) comment says "(.*)"$"#)]
async fn the_comment_says(world: &mut WebWorld, which: String, text: String) {
    let said = comment_at(world, &which).locator(".comment-text");
    // A comment drawn again since the page loaded, as one asked for again is, says what it says
    // only once it has been drawn, so it is given a moment.
    settled(&said.locator(format!("internal:has-text={}", exactly(&text)))).await;
    assert_eq!(text_of(&said).await, text);
}

#[then(regex = r#"^the (first|second|third|last) comment draws "(.*)" bold$"#)]
async fn the_comment_draws_bold(world: &mut WebWorld, which: String, text: String) {
    let bold = comment_at(world, &which).locator(".comment-text strong");
    assert_eq!(text_of(&bold).await, text);
}

fn link_in(world: &WebWorld, which: &str, name: &str) -> Locator {
    comment_at(world, which)
        .locator(".comment-text")
        .get_by_role(AriaRole::Link, Some(exact_role(name)))
}

#[then(regex = r#"^the (first|second|third|last) comment's link "(.*)" leads to "(.*)"$"#)]
async fn the_comments_link_leads_to(
    world: &mut WebWorld,
    which: String,
    name: String,
    href: String,
) {
    assert_eq!(
        link_in(world, &which, &name)
            .get_attribute("href")
            .await
            .expect("the link read"),
        Some(href)
    );
}

// Marked as somebody else's, which a search engine gives nothing to.
#[then(
    regex = r#"^the (first|second|third|last) comment's link "(.*)" is marked as not vouched for$"#
)]
async fn the_comments_link_is_marked_as_not_vouched_for(
    world: &mut WebWorld,
    which: String,
    name: String,
) {
    let rel = link_in(world, &which, &name)
        .get_attribute("rel")
        .await
        .expect("the link read")
        .unwrap_or_default();
    let marks: Vec<&str> = rel.split_whitespace().collect();
    assert!(marks.contains(&"nofollow"), "It is marked {rel}.");
    assert!(marks.contains(&"ugc"), "It is marked {rel}.");
}

#[then(regex = r#"^the (first|second|third|last) comment was written "(.*)" ago$"#)]
async fn the_comment_was_written_ago(world: &mut WebWorld, which: String, ago: String) {
    assert_eq!(
        text_of(&comment_at(world, &which).locator(".comment-ago")).await,
        ago
    );
}

#[then(regex = r"^the (first|second|third|last) comment (says|does not say) it has been edited$")]
async fn the_comment_says_it_has_been_edited(world: &mut WebWorld, which: String, says: String) {
    let edited = comment_at(world, &which).locator(".comment-edited");
    assert_eq!(
        edited.count().await.expect("the marks counted"),
        usize::from(says == "says")
    );
    if says == "says" {
        assert_eq!(text_of(&edited).await, "edited");
    }
}

#[then(regex = r"^the (first|second|third|last) comment (offers|does not offer) a way to edit it$")]
async fn the_comment_offers_a_way_to_edit_it(world: &mut WebWorld, which: String, offers: String) {
    assert_eq!(
        comment_at(world, &which)
            .locator(".comment-edit")
            .count()
            .await
            .expect("the ways counted"),
        usize::from(offers == "offers")
    );
}

// The pencil and the trash can, each found by what it is for.
const WAYS: [(&str, &str); 2] = [("edit", ".comment-edit"), ("delete", ".comment-delete")];

const SHAPES: [(&str, &str); 2] = [("pencil", ".icon-pencil"), ("trash can", ".icon-trash-can")];

/// The way to `way` the comment the step names.
///
/// # Panics
///
/// Where there is no such way.
pub(super) fn way_to(world: &WebWorld, way: &str, which: &str) -> Locator {
    let found = WAYS.iter().find(|(name, _)| *name == way).map_or_else(
        || panic!("There is no way to {way} a comment."),
        |(_, found)| *found,
    );
    comment_at(world, which).locator(found)
}

#[given(regex = r"^the way to (edit|delete) the (first|second|third|last) comment is pressed$")]
#[when(regex = r"^the way to (edit|delete) the (first|second|third|last) comment is pressed$")]
async fn the_way_to_the_comment_is_pressed(world: &mut WebWorld, way: String, which: String) {
    way_to(world, &way, &which)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to {way} could not be pressed: {failure}"));
    loaded(world).await;
}

#[then(
    regex = r"^the (first|second|third|last) comment (offers|does not offer) a way to delete it$"
)]
async fn the_comment_offers_a_way_to_delete_it(
    world: &mut WebWorld,
    which: String,
    offers: String,
) {
    assert_eq!(
        way_to(world, "delete", &which)
            .count()
            .await
            .expect("the ways counted"),
        usize::from(offers == "offers")
    );
}

// Drawn as the shape, and named for a reader who cannot see it.
#[then(
    regex = r#"^the way to (edit|delete) the (first|second|third|last) comment is a (pencil|trash can) named "(.*)"$"#
)]
async fn the_way_to_the_comment_is_a_shape_named(
    world: &mut WebWorld,
    way: String,
    which: String,
    shape: String,
    name: String,
) {
    let found = way_to(world, &way, &which);
    let drawn = SHAPES
        .iter()
        .find(|(each, _)| *each == shape)
        .map(|(_, drawn)| *drawn)
        .expect("a shape the step names");
    assert_eq!(
        found
            .locator(drawn)
            .count()
            .await
            .expect("the shapes counted"),
        1,
        "It is not drawn as a {shape}."
    );
    assert_eq!(
        comment_at(world, &which)
            .get_by_role(AriaRole::Link, Some(exact_role(&name)))
            .get_attribute("class")
            .await
            .expect("the link read"),
        found.get_attribute("class").await.expect("the way read")
    );
}

// To its right, on the same line, where a reader comes to it after the pencil.
#[then(
    regex = r"^the way to delete the (first|second|third|last) comment comes after the way to edit it$"
)]
async fn the_way_to_delete_the_comment_comes_after_the_way_to_edit_it(
    world: &mut WebWorld,
    which: String,
) {
    let pencil = way_to(world, "edit", &which)
        .bounding_box()
        .await
        .expect("the pencil measured");
    let trash = way_to(world, "delete", &which)
        .bounding_box()
        .await
        .expect("the trash can measured");
    let (Some(pencil), Some(trash)) = (pencil, trash) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        trash.x >= pencil.x + pencil.width,
        "The trash can is not after the pencil."
    );
}

#[given(expr = "the page at {string} is open with scripting on")]
#[when(expr = "the page at {string} is open with scripting on")]
async fn the_page_at_is_open_with_scripting_on(world: &mut WebWorld, path: String) {
    with_scripting(world, None).await;
    opened(world, &path).await;
}

// The page is sent away by the keys, so the next step waits for the page it is sent to.
#[when(regex = r"^(Control|Meta) and Enter are pressed in the comment box$")]
async fn and_enter_are_pressed_in_the_comment_box(world: &mut WebWorld, key: String) {
    let comment_box = comment_box(world);
    sent(world, || async move {
        comment_box
            .press(&format!("{key}+Enter"), None)
            .await
            .unwrap_or_else(|failure| panic!("The keys could not be pressed: {failure}"));
    })
    .await;
}

#[when("Enter is pressed in the comment box")]
async fn enter_is_pressed_in_the_comment_box(world: &mut WebWorld) {
    comment_box(world)
        .press("Enter", None)
        .await
        .unwrap_or_else(|failure| panic!("Enter could not be pressed: {failure}"));
}
