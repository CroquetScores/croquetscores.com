//! A commentary's page, in a real browser: its comments as they are drawn, and the box its writer
//! writes the next one in, typed in as a reader types and sent by its button.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded. With scripting, a comment can be added to the page in place, after it has loaded, so
//! what reads a comment waits for it to be there before reading it.

// The steps, a module for each part.
#[path = "support/commentary/the_box.rs"]
mod the_box;
#[path = "support/commentary/the_commentary.rs"]
mod the_commentary;
#[path = "support/commentary/the_focus.rs"]
mod the_focus;
#[path = "support/commentary/what_the_server_answers.rs"]
mod what_the_server_answers;
#[path = "support/commentary/window_and_time.rs"]
mod window_and_time;

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use playwright_rs::Locator;
use playwright_rs::protocol::{Request, WaitForOptions};
use tokio::sync::oneshot;

use crate::support::browsing::matching::escaped;
use crate::support::browsing::network::network_idle;
use crate::support::browsing::page_reads::nth;
use crate::support::locales::languages::unmarked;
use crate::support::on_pages::modal_dialog::pattern_in_selector;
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
    nth(&comments(world), at)
}

fn comment_box(world: &WebWorld) -> Locator {
    world.page().locator("main .comment-box")
}

/// The words exactly, rather than anything whose words hold them, as a pattern Playwright reads
/// in a selector.
fn exactly(words: &str) -> String {
    pattern_in_selector(&format!(r"^\s*{}\s*$", escaped(words)))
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
    // Answered in place, the page has what it needs once the answer is in: a step that reads what
    // it drew waits for it. A page loaded again is waited on until it has settled.
    let Answered::Post {
        status,
        navigation: false,
    } = answer
    else {
        network_idle(world).await;
        return;
    };
    // An answer that is an error leaves the page to decide what to do next, and it is given a
    // moment to have done it, so that a page that sends the comment again is caught sending it
    // rather than missed.
    if status >= 400 && status != 422 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        network_idle(world).await;
    }
}

// The commentary ------------------------------------------------------------------------------

// The box -------------------------------------------------------------------------------------

// The window ----------------------------------------------------------------------------------

// Time ----------------------------------------------------------------------------------------

// What the server answers, held back or spoilt ------------------------------------------------

// The focus -----------------------------------------------------------------------------------
