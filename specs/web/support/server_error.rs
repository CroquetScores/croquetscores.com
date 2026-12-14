//! The next time the page asks for something, answered as the scenario says rather than as the
//! site would. Here rather than beside one feature, because more than one dialog asks for its list
//! when it opens, and a scenario for each says the same thing of the answer. The TypeScript
//! harness's was `specs/web/support/serverError.ts`.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use playwright_rs::protocol::FulfillOptions;
use regex::Regex;
use tokio::sync::oneshot;
use url::Url;

use super::world::WebWorld;

/// What a request is answered with in place of the site's own answer.
#[derive(Clone, Copy, Debug)]
pub struct Answer {
    /// Its HTTP status.
    pub status: u16,
    /// What its body is.
    pub content_type: &'static str,
    /// Its body.
    pub body: &'static str,
}

/// An error of the site's, with no code of its own: a page and not a reply.
pub const A_SERVER_ERROR: Answer = Answer {
    status: 500,
    content_type: "text/html",
    body: "Something went wrong.",
};

/// A reply that is well made but has nothing in it that was asked for.
pub const AN_EMPTY_REPLY: Answer = Answer {
    status: 200,
    content_type: "application/json",
    body: "{}",
};

/// Answers the next GET of an address whose path `asks` matches with `answer`, once only, as a
/// dialog asks when it opens. Nothing else is touched. Where `held_back` is given, the answer
/// waits until it is sent, or its sender dropped, so that the scenario can do something between
/// the dialog asking and being answered.
///
/// Every request is seen and all but the one are let through, since Playwright for Rust matches a
/// route by a pattern of the whole address and not by a test of its path, and answers a route as
/// often as it is matched rather than a number of times.
///
/// # Panics
///
/// Where the page will not be routed.
pub async fn answer_next_get(
    world: &WebWorld,
    asks: Regex,
    answer: Answer,
    held_back: Option<oneshot::Receiver<()>>,
) {
    let answered = Arc::new(AtomicBool::new(false));
    let held_back = Arc::new(Mutex::new(held_back));
    world
        .page()
        .route("**/*", move |route| {
            let asks = asks.clone();
            let answered = answered.clone();
            let held_back = held_back.clone();
            async move {
                let request = route.request();
                let path = Url::parse(&request.url())
                    .map_or_else(|_| String::new(), |url| url.path().to_owned());
                if request.method() != "GET"
                    || !asks.is_match(&path)
                    || answered.swap(true, Ordering::SeqCst)
                {
                    return route.fallback(None).await;
                }
                let held = held_back.lock().expect("what holds the answer back").take();
                if let Some(held) = held {
                    // A sender dropped lets the answer go as surely as one sent.
                    let _ = held.await;
                }
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .status(answer.status)
                            .content_type(answer.content_type)
                            .body_string(answer.body)
                            .build(),
                    )
                    .await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}
