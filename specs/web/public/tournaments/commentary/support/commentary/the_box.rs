//! The steps of `commentary.feature`, in `public/tournaments/commentary/commentary.steps.rs`: the
//! box.

use crate::support::world::WebWorld;
use cucumber::{given, then, when};

use super::{TypedIn, comment_box, comments, sent, text_of, type_comment};

#[then(regex = r"^the page (offers|does not offer) a box to write a comment$")]
async fn the_page_offers_a_box_to_write_a_comment(world: &mut WebWorld, offers: String) {
    assert_eq!(
        comment_box(world).count().await.expect("the boxes counted"),
        usize::from(offers == "offers")
    );
}

#[then(expr = "the comment box is {int} lines tall")]
async fn the_comment_box_is_lines_tall(world: &mut WebWorld, lines: u32) {
    assert_eq!(
        comment_box(world)
            .get_attribute("rows")
            .await
            .expect("the box read"),
        Some(lines.to_string())
    );
}

// Later in the page than the last comment, which is where it is read.
#[then("the comment box comes after the last comment")]
async fn the_comment_box_comes_after_the_last_comment(world: &mut WebWorld) {
    let last = comments(world)
        .last()
        .bounding_box()
        .await
        .expect("the comment measured");
    let at = comment_box(world)
        .bounding_box()
        .await
        .expect("the box measured");
    let (Some(last), Some(at)) = (last, at) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        at.y >= last.y + last.height,
        "The comment box is not beneath the last comment."
    );
}

#[given(expr = "the comment {string} is typed")]
async fn the_comment_is_typed(world: &mut WebWorld, text: String) {
    type_comment(world, &text).await;
}

#[given(expr = "a comment of {int} characters is typed")]
async fn a_comment_of_characters_is_typed(world: &mut WebWorld, length: usize) {
    type_comment(world, &"a".repeat(length)).await;
}

// A character that takes four bytes to keep, and twelve to send in a form, the most any one
// character takes: a comment of them at the most a comment may be is the largest a comment's
// form can be.
#[given(expr = "a comment of {int} characters each four bytes long is typed")]
#[when(expr = "a comment of {int} characters each four bytes long is typed")]
async fn a_comment_of_characters_each_four_bytes_long_is_typed(
    world: &mut WebWorld,
    length: usize,
) {
    type_comment(world, &"😀".repeat(length)).await;
}

// Filling a box takes away what it held first, as a reader selecting it all and typing over it
// does.
#[given(expr = "the comment {string} is typed in place of what it held")]
async fn the_comment_is_typed_in_place_of_what_it_held(world: &mut WebWorld, text: String) {
    type_comment(world, &text).await;
}

#[given(expr = "a comment of {int} characters is typed in place of what it held")]
async fn a_comment_of_characters_is_typed_in_place_of_what_it_held(
    world: &mut WebWorld,
    length: usize,
) {
    type_comment(world, &"a".repeat(length)).await;
}

#[given("the comment is submitted")]
#[when("the comment is submitted")]
async fn the_comment_is_submitted(world: &mut WebWorld) {
    let button = world.page().locator("main .comment-form button");
    sent(world, || async move {
        button
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The comment could not be sent: {failure}"));
    })
    .await;
}

async fn box_holds(world: &WebWorld) -> String {
    comment_box(world)
        .input_value(None)
        .await
        .expect("the box read")
}

#[then("the comment box is empty")]
async fn the_comment_box_is_empty(world: &mut WebWorld) {
    assert_eq!(box_holds(world).await, "");
}

#[then(expr = "the comment box holds {string}")]
async fn the_comment_box_holds(world: &mut WebWorld, text: String) {
    assert_eq!(box_holds(world).await, text);
}

#[then("the comment box holds what was typed")]
async fn the_comment_box_holds_what_was_typed(world: &mut WebWorld) {
    let TypedIn(typed) = world
        .kept::<TypedIn>()
        .expect("Nothing was typed into the comment box.");
    assert_eq!(&box_holds(world).await, typed);
}

// Beneath it, and read out with it.
#[then(expr = "the comment box says {string}")]
async fn the_comment_box_says(world: &mut WebWorld, words: String) {
    world
        .page()
        .locator("main .comment-box[aria-describedby]")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The comment box says nothing: {failure}"));
    let id = comment_box(world)
        .get_attribute("aria-describedby")
        .await
        .expect("the box read")
        .expect("The comment box says nothing.");
    let said = text_of(&world.page().locator(format!("#{id}"))).await;
    assert_eq!(said, words);
}
