//! The steps of `commentary.feature`, in `public/tournaments/commentary/commentary.steps.rs`: the
//! focus.

use crate::support::locales::languages::unmarked;
use crate::support::running::held_back::hold_back;
use crate::support::world::WebWorld;
use cucumber::{given, then};

use super::the_commentary::way_to;
use super::what_the_server_answers::the_comments;
use super::{comment_at, comments, exactly, text_of};

#[given(
    regex = r"^the way to (edit|delete) the (first|second|third|last) comment is given the focus$"
)]
async fn the_way_to_the_comment_is_given_the_focus(
    world: &mut WebWorld,
    way: String,
    which: String,
) {
    way_to(world, &way, &which)
        .focus()
        .await
        .unwrap_or_else(|failure| panic!("The way to {way} could not be focused: {failure}"));
}

#[then(regex = r"^the way to (edit|delete) the (first|second|third|last) comment has the focus$")]
async fn the_way_to_the_comment_has_the_focus(world: &mut WebWorld, way: String, which: String) {
    // Told apart by where it leads and what it is, which no other link on the page has both of.
    let focused: String = world
        .page()
        .evaluate(
            "(() => { const active = document.activeElement; return active ? active.className + ' ' + active.getAttribute('href') : ''; })()",
            (),
        )
        .await
        .expect("the focus read");
    let found = way_to(world, &way, &which);
    let class = found
        .get_attribute("class")
        .await
        .expect("the way read")
        .unwrap_or_default();
    let href = found
        .get_attribute("href")
        .await
        .expect("the way read")
        .unwrap_or_default();
    assert_eq!(
        focused,
        format!("{class} {href}"),
        "It does not have the focus."
    );
}

// What the server keeps of the next comment sent, as it would, with its answer kept back until
// the scenario lets it through.
#[given("the answer to the next comment sent is held back")]
async fn the_answer_to_the_next_comment_sent_is_held_back(world: &mut WebWorld) {
    hold_back(world, "POST", the_comments).await;
}

// Pressed and not waited on, for a scenario that holds the answer back.
#[given("the Add comment button is pressed")]
async fn the_add_comment_button_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("main .comment-form-add button")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The Add comment button could not be pressed: {failure}"));
}

#[then(expr = "the comment {string} is shown once")]
async fn the_comment_is_shown_once(world: &mut WebWorld, text: String) {
    assert_eq!(
        comments(world)
            .locator(format!(
                ".comment-text >> internal:has-text={}",
                exactly(&text)
            ))
            .count()
            .await
            .expect("the comments counted"),
        1
    );
}

/// `text` as JavaScript's `decodeURI` reads it: every escape decoded but those of the characters
/// an address keeps for itself, which stay escaped.
fn decode_uri(text: &str) -> String {
    const KEPT: &[u8] = b";/?:@&=+$,#";
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match byte {
            Some(byte) if !KEPT.contains(&byte) => {
                decoded.push(byte);
                at += 3;
            }
            _ => {
                decoded.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8(decoded).unwrap_or_else(|_| text.to_owned())
}

// Where the theme and the language a reader chooses on the page send them back to once chosen.
#[then(expr = "the theme and the language chosen return to {string}")]
async fn the_theme_and_the_language_chosen_return_to(world: &mut WebWorld, path: String) {
    let fields = world
        .page()
        .locator(r#"form input[name="return"]"#)
        .all()
        .await
        .expect("the fields found");
    assert!(
        !fields.is_empty(),
        "The page offers no choice of theme or language."
    );
    for field in fields {
        let each = field
            .get_attribute("value")
            .await
            .expect("the field read")
            .unwrap_or_else(|| "null".to_owned());
        assert_eq!(decode_uri(&each), path);
    }
}

// A line of what the comment says as it is laid out, line breaks and all.
#[then(regex = r#"^the (first|second|third|last) comment shows the line "(.*)"$"#)]
async fn the_comment_shows_the_line(world: &mut WebWorld, which: String, line: String) {
    let said = comment_at(world, &which).locator(".comment-text");
    said.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The comment never came: {failure}"));
    let lines: Vec<String> = unmarked(&said.inner_text().await.expect("the comment read"))
        .split('\n')
        .map(|each| each.trim().to_owned())
        .collect();
    assert!(lines.contains(&line), "It shows {lines:?}.");
}

#[then(regex = r"^the (first|second|third|last) comment draws no numbered list$")]
async fn the_comment_draws_no_numbered_list(world: &mut WebWorld, which: String) {
    assert_eq!(
        comment_at(world, &which)
            .locator(".comment-text ol")
            .count()
            .await
            .expect("the lists counted"),
        0
    );
}

#[then(regex = r"^the (first|second|third|last) comment has no link$")]
async fn the_comment_has_no_link(world: &mut WebWorld, which: String) {
    assert_eq!(
        comment_at(world, &which)
            .locator(".comment-text a")
            .count()
            .await
            .expect("the links counted"),
        0
    );
}

#[then(regex = r#"^the (first|second|third|last) comment's code says "(.*)"$"#)]
async fn the_comments_code_says(world: &mut WebWorld, which: String, text: String) {
    assert_eq!(
        text_of(&comment_at(world, &which).locator(".comment-text code")).await,
        text
    );
}

#[then(regex = r#"^the (first|second|third|last) comment's code shows the line "(.*)"$"#)]
async fn the_comments_code_shows_the_line(world: &mut WebWorld, which: String, line: String) {
    let code = comment_at(world, &which)
        .locator(".comment-text code")
        .first();
    code.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The code never came: {failure}"));
    let lines: Vec<String> = code
        .text_content()
        .await
        .expect("the code read")
        .unwrap_or_default()
        .split('\n')
        .map(|each| each.trim().to_owned())
        .collect();
    assert!(lines.contains(&line), "It shows {lines:?}.");
}

#[then(regex = r"^the (first|second|third|last) comment draws nothing bold$")]
async fn the_comment_draws_nothing_bold(world: &mut WebWorld, which: String) {
    let said = comment_at(world, &which).locator(".comment-text");
    said.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The comment never came: {failure}"));
    assert_eq!(
        said.locator("strong, b")
            .count()
            .await
            .expect("the bold counted"),
        0
    );
}

// What the comment's script would have done, had it run: the page's title set to "ran".
#[then("nothing the comment says has run")]
async fn nothing_the_comment_says_has_run(world: &mut WebWorld) {
    assert_ne!(world.page().title().await.expect("the title read"), "ran");
}
