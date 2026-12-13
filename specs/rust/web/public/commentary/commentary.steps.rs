//! A commentary's page, in a real browser: its comments as they are drawn, and the box its writer
//! writes the next one in, typed in as a reader types and sent by its button. The TypeScript
//! steps are `specs/web/public/commentary/commentary.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded. With scripting, a comment can be added to the page in place, after it has loaded, so
//! what reads a comment waits for it to be there before reading it.
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::protocol::{
    FetchOptions, FulfillOptions, GetByRoleOptions, Request, Route, WaitForOptions, WaitUntil,
};
use playwright_rs::{AriaRole, Locator};
use tokio::sync::oneshot;
use url::Url;

use crate::support::browser::with_scripting;
use crate::support::languages::unmarked;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::world::WebWorld;

fn comments(world: &WebWorld) -> Locator {
    world.page().locator("main .comments > .comment")
}

/// The comment the step names by its place.
///
/// # Panics
///
/// Where the place is not one a step names.
fn comment_at(world: &WebWorld, which: &str) -> Locator {
    if which == "last" {
        return comments(world).last();
    }
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == which)
        .unwrap_or_else(|| panic!("There is no {which} comment."));
    comments(world).nth(i32::try_from(at).expect("a small number"))
}

fn comment_box(world: &WebWorld) -> Locator {
    world.page().locator("main .comment-box")
}

/// The words exactly, rather than anything whose words hold them, as a pattern Playwright reads
/// in a selector.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    pattern_in_selector(&format!(r"^\s*{escaped}\s*$"))
}

// Waited for a moment to be there, and not refused for being late: the step that follows says
// whether it is there, and says it better.
async fn settled(found: &Locator) {
    // Said by the step that waited.
    let _ = found
        .first()
        .wait_for(WaitForOptions::builder().timeout(5000.0).build())
        .await;
}

// Read once it is there, which a comment added in place is only shortly after it was sent.
async fn text_of(found: &Locator) -> String {
    found
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("It never came: {failure}"));
    unmarked(
        &found
            .text_content()
            .await
            .expect("the text read")
            .unwrap_or_default(),
    )
    .trim()
    .to_owned()
}

/// What was typed into the box last, kept by this module rather than on the world, which has no
/// business knowing what a comment is.
struct TypedIn(String);

async fn type_comment(world: &mut WebWorld, text: &str) {
    comment_box(world)
        .fill(text, None)
        .await
        .unwrap_or_else(|failure| panic!("The comment could not be typed: {failure}"));
    world.keep(TypedIn(text.to_owned()));
}

/// What the page was answered with, or that it went elsewhere first.
enum Answered {
    /// The status of the post's answer, and whether the page was loaded again for it.
    Post {
        status: u16,
        navigation: bool,
    },
    Navigated,
}

/// Waits until the page is answered for what it posts, as [`sent`] waits for it: the post
/// answered with something other than a way elsewhere (the page loaded again for it, the comment
/// or what is wrong with it to add in place, or an error), or else the page going elsewhere, as a
/// writer signed out since is sent to sign in.
///
/// Playwright for Rust waits for no response by a test of it, nor says what request a response
/// answered, so a post is watched for as it finishes, which is when its answer is all in.
async fn answer_to_the_post(world: &WebWorld) -> impl Future<Output = Answered> + use<> {
    let page = world.page();
    let (tell, told) = oneshot::channel::<(u16, bool)>();
    let tell = Arc::new(Mutex::new(Some(tell)));
    page.on_request_finished(move |request: Request| {
        let tell = tell.clone();
        async move {
            if request.method() != "POST" {
                return Ok(());
            }
            let navigation = request.is_navigation_request();
            let status = request
                .response()
                .await?
                .map_or(0, |response| response.status());
            if (navigation || !(300..400).contains(&status))
                && let Some(tell) = tell.lock().expect("who to tell").take()
            {
                let _ = tell.send((status, navigation));
            }
            Ok(())
        }
    })
    .await
    .expect("the page watched");
    let navigated = page
        .expect_event("framenavigated", Some(f64::from(u32::MAX)))
        .await
        .expect("the page watched");
    async move {
        tokio::select! {
            answer = told => {
                let (status, navigation) = answer.expect("the post answered");
                Answered::Post { status, navigation }
            }
            _ = navigated.wait() => Answered::Navigated,
        }
    }
}

// Whatever sends the box, then waited on until what it sent is answered and the page has settled:
// a comment added in place is answered without the page being loaded again, and one sent as a
// form is answered by the page that follows, so it is the answer to the post that is waited for,
// either way.
async fn sent<F, Fut>(world: &WebWorld, sending: F)
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
{
    let answered = answer_to_the_post(world).await;
    sending().await;
    let answer = answered.await;
    let page = world.page();
    // Answered in place, the page has what it needs once the answer is in: a step that reads what
    // it drew waits for it. A page loaded again is waited on until it has settled.
    let Answered::Post {
        status,
        navigation: false,
    } = answer
    else {
        page.wait_for_load_state(Some(WaitUntil::NetworkIdle))
            .await
            .expect("the page settled");
        return;
    };
    // An answer that is an error leaves the page to decide what to do next, and it is given a
    // moment to have done it, so that a page that sends the comment again is caught sending it
    // rather than missed.
    if status >= 400 && status != 422 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        page.wait_for_load_state(Some(WaitUntil::NetworkIdle))
            .await
            .expect("the page settled");
    }
}

// The commentary ------------------------------------------------------------------------------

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
        .evaluate::<(), serde_json::Value>("globalThis.rememberedByTheScenario = true", None)
        .await
        .expect("the page marked");
}

#[then("the page is the one remembered")]
async fn the_page_is_the_one_remembered(world: &mut WebWorld) {
    let remembered: bool = world
        .page()
        .evaluate::<(), _>("globalThis.rememberedByTheScenario === true", None)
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
        .get_by_role(
            AriaRole::Link,
            Some(GetByRoleOptions::default().name(name).exact(true)),
        )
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
fn way_to(world: &WebWorld, way: &str, which: &str) -> Locator {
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
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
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
            .get_by_role(
                AriaRole::Link,
                Some(GetByRoleOptions::default().name(name.as_str()).exact(true)),
            )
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
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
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

// The box -------------------------------------------------------------------------------------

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
    let typed = typed.clone();
    assert_eq!(box_holds(world).await, typed);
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

// The window ----------------------------------------------------------------------------------

#[given("the page is scrolled to its top")]
async fn the_page_is_scrolled_to_its_top(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<(), serde_json::Value>("globalThis.scrollTo(0, 0)", None)
        .await
        .expect("the page scrolled");
}

/// How tall the browser's window is.
///
/// # Panics
///
/// Where the browser has no window size.
fn window_height(world: &WebWorld) -> f64 {
    f64::from(
        world
            .page()
            .viewport_size()
            .expect("The browser has no window size.")
            .height,
    )
}

// Its foot on the window's, to the pixel a browser rounds to.
#[then("the Add comment button is at the bottom of the window")]
async fn the_add_comment_button_is_at_the_bottom_of_the_window(world: &mut WebWorld) {
    let button = world
        .page()
        .locator("main .comment-form-add button")
        .bounding_box()
        .await
        .expect("the button measured")
        .expect("The Add comment button is not drawn.");
    let foot = button.y + button.height;
    let window = window_height(world);
    assert!(
        (foot - window).abs() <= 1.0,
        "The button's foot is at {foot}, and the window's at {window}."
    );
}

// Time ----------------------------------------------------------------------------------------

#[given("the browser has scripting on")]
async fn the_browser_has_scripting_on(world: &mut WebWorld) {
    with_scripting(world, None).await;
}

// The browser's clock moves only when the scenario says time passes, so that a quarter of a
// minute is a quarter of a minute without waiting one.
#[given("the browser's clock is held by the scenario")]
async fn the_browsers_clock_is_held_by_the_scenario(world: &mut WebWorld) {
    world
        .page()
        .clock()
        .expect("the browser's clock")
        .install(None)
        .await
        .expect("the browser's clock held");
}

// Moved on as Playwright's `fastForward` moves it, which fires each timer due in the time at most
// once: Playwright for Rust has no `runFor`, which would fire a repeating one as often as it fell
// due. The page asks for the comments every quarter of a minute, so no time a scenario passes has
// it due more than once.
async fn clock_moved_on(world: &WebWorld, milliseconds: u64) {
    world
        .page()
        .clock()
        .expect("the browser's clock")
        .fast_forward(milliseconds)
        .await
        .expect("the browser's clock moved on");
}

// Long enough for the page to ask for the comments again, and waited on until it has been
// answered.
#[given("a quarter of a minute passes")]
#[when("a quarter of a minute passes")]
async fn a_quarter_of_a_minute_passes(world: &mut WebWorld) {
    let (tell, told) = oneshot::channel::<()>();
    let tell = Arc::new(Mutex::new(Some(tell)));
    world
        .page()
        .on_request_finished(move |request: Request| {
            let tell = tell.clone();
            async move {
                let path = Url::parse(&request.url()).map_or_default(|url| url.path().to_owned());
                if request.method() == "GET"
                    && path.ends_with("/comments")
                    && let Some(tell) = tell.lock().expect("who to tell").take()
                {
                    let _ = tell.send(());
                }
                Ok(())
            }
        })
        .await
        .expect("the page watched");
    clock_moved_on(world, 15_000).await;
    tokio::time::timeout(Duration::from_secs(30), told)
        .await
        .expect("The page never asked for the comments again.")
        .expect("the page watched");
}

#[given(expr = "{int} seconds pass on the browser's clock")]
#[when(expr = "{int} seconds pass on the browser's clock")]
async fn seconds_pass_on_the_browsers_clock(world: &mut WebWorld, seconds: u64) {
    clock_moved_on(world, seconds * 1000).await;
}

// What the server answers, held back or spoilt ------------------------------------------------

// A request fetched by the scenario itself does not go through the context's route that says
// which website the browser is addressing, so it says so again; without it the server places the
// request on development, where the tournament is not, and answers that it is not there. Nor does
// it carry the Sec-Fetch-Site a browser puts on its own requests and a script cannot read back,
// so the page's own post, which is from this site, says that it is.
fn asked_as(extra_headers: &HashMap<String, String>, route: &Route) -> HashMap<String, String> {
    let mut headers = route.request().headers();
    headers.extend(extra_headers.clone());
    headers.insert("sec-fetch-site".to_owned(), "same-origin".to_owned());
    headers
}

/// What is done with the request taken.
type Take = Arc<
    dyn Fn(Route) -> std::pin::Pin<Box<dyn Future<Output = playwright_rs::Result<()>> + Send>>
        + Send
        + Sync,
>;

// Takes the next request to the comments made by `method`, and passes every other on. Playwright
// for Rust's route has no test of the address and no `times`, so every request is seen and every
// other passed on; and `times` would not do in any case: it counts each request the handler is
// shown, the ones passed on among them, so a page asking for the comments again before the
// comment is sent would use the one turn up, and the comment then be sent unheld. Once it has
// taken its request it passes on every other, which is as good as being taken away.
async fn take_next_request(world: &WebWorld, method: &'static str, take: Take) {
    let taken = Arc::new(AtomicBool::new(false));
    world
        .page()
        .route("**/*", move |route| {
            let taken = taken.clone();
            let take = take.clone();
            async move {
                let request = route.request();
                let path = Url::parse(&request.url()).map_or_default(|url| url.path().to_owned());
                if !path.ends_with("/comments")
                    || request.method() != method
                    || taken.swap(true, Ordering::SeqCst)
                {
                    return route.fallback(None).await;
                }
                take(route).await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}

// The next comment sent is kept by the server, as any is, and its answer then lost to an error,
// as one would be by a failure after it was kept.
#[given("the next comment sent is kept and answered with a server error")]
async fn the_next_comment_sent_is_kept_and_answered_with_a_server_error(world: &mut WebWorld) {
    let extra_headers = world.extra_headers.clone();
    let take: Take = Arc::new(move |route: Route| {
        let headers = asked_as(&extra_headers, &route);
        Box::pin(async move {
            route
                .fetch(FetchOptions::builder().headers(headers).build())
                .await?;
            route
                .fulfill(
                    FulfillOptions::builder()
                        .status(500)
                        .content_type("text/html")
                        .body_string("Something went wrong.")
                        .build(),
                )
                .await
        })
    });
    take_next_request(world, "POST", take).await;
}

/// Lets an answer held back through, and says once it has been.
type LetThrough = oneshot::Sender<oneshot::Sender<()>>;

/// What the server answers about the comments as they are when the page asks, kept back until
/// the scenario lets it through. What is kept is the promise of the answer, made when the scenario
/// holds it back, since the server may not have answered by the time the scenario lets it through
/// when it is busy.
#[derive(Default)]
struct HeldBack(Mutex<Option<oneshot::Receiver<LetThrough>>>);

// Holds back the answer to the next request to the comments made by `method`.
async fn hold_back(world: &mut WebWorld, method: &'static str) {
    let (hold, awaited) = oneshot::channel::<LetThrough>();
    world.keep(HeldBack(Mutex::new(Some(awaited))));
    let hold = Arc::new(Mutex::new(Some(hold)));
    let extra_headers = world.extra_headers.clone();
    let take: Take = Arc::new(move |route: Route| {
        let headers = asked_as(&extra_headers, &route);
        let hold = hold.lock().expect("what holds the answer").take();
        Box::pin(async move {
            let answer = route
                .fetch(FetchOptions::builder().headers(headers).build())
                .await?;
            let (let_through, let_go) = oneshot::channel::<oneshot::Sender<()>>();
            if let Some(hold) = hold {
                let _ = hold.send(let_through);
            }
            let done = let_go.await.ok();
            // Its body is already unpacked, so it is not said to be packed, nor its length as it
            // was packed.
            let headers: HashMap<String, String> = answer
                .headers()
                .iter()
                .filter(|(name, _)| {
                    !name.eq_ignore_ascii_case("content-encoding")
                        && !name.eq_ignore_ascii_case("content-length")
                })
                .cloned()
                .collect();
            let fulfilled = route
                .fulfill(
                    FulfillOptions::builder()
                        .status(answer.status())
                        .headers(headers)
                        .body(answer.body().to_vec())
                        .build(),
                )
                .await;
            if let Some(done) = done {
                let _ = done.send(());
            }
            fulfilled
        })
    });
    take_next_request(world, method, take).await;
}

#[given("the next answer about the comments is held back")]
async fn the_next_answer_about_the_comments_is_held_back(world: &mut WebWorld) {
    hold_back(world, "GET").await;
}

#[when("the answer held back is let through")]
async fn the_answer_held_back_is_let_through(world: &mut WebWorld) {
    let held = world
        .kept::<HeldBack>()
        .and_then(|HeldBack(held)| held.lock().expect("what was held back").take())
        .expect("No answer was held back.");
    let let_through = held.await.expect("The answer held back never came.");
    let (done, finished) = oneshot::channel();
    let_through
        .send(done)
        .expect("the answer held back is still waiting");
    finished.await.expect("the answer let through");
    // Long enough for the page to have read the answer and drawn it, were it going to: nothing on
    // the page says it has decided not to.
    tokio::time::sleep(Duration::from_millis(500)).await;
}

// The focus -----------------------------------------------------------------------------------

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
        .evaluate::<(), _>(
            "(() => { const active = document.activeElement; return active ? active.className + ' ' + active.getAttribute('href') : ''; })()",
            None,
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
    hold_back(world, "POST").await;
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
