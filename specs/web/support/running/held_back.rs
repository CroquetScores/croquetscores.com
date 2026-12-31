//! What the server answers the page, held back until the scenario lets it through, or taken and
//! answered some other way. Here rather than beside one feature, because a page that must not act
//! on an answer it has not had is found in more than one place.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, when};
use playwright_rs::protocol::{FetchOptions, FulfillOptions, Route};
use tokio::sync::oneshot;
use url::Url;

use super::super::world::WebWorld;

/// Whether a path is the one a scenario means.
pub type Asks = fn(&str) -> bool;

/// A request fetched by the scenario itself does not go through the context's route that says
/// which website the browser is addressing, so it says so again; without it the server places the
/// request on development, where the tournament is not, and answers that it is not there. Nor does
/// it carry the Sec-Fetch-Site a browser puts on its own requests and a script cannot read back,
/// so the page's own post, which is from this site, says that it is.
pub fn asked_as(extra_headers: &HashMap<String, String>, route: &Route) -> HashMap<String, String> {
    let mut headers = route.request().headers();
    headers.extend(
        extra_headers
            .iter()
            .map(|(name, value)| (name.clone(), value.clone())),
    );
    headers.insert("sec-fetch-site".to_owned(), "same-origin".to_owned());
    headers
}

/// What is done with the request taken.
pub type Take = Arc<
    dyn Fn(Route) -> std::pin::Pin<Box<dyn Future<Output = playwright_rs::Result<()>> + Send>>
        + Send
        + Sync,
>;

/// Takes the next request made by `method` to a path `asks` holds of, and passes every other on.
/// Playwright for Rust's route has no test of the address and no `times`, so every request is seen
/// and every other passed on; and `times` would not do in any case: it counts each request the
/// handler is shown, the ones passed on among them, so a page asking for its comments again before
/// a comment is sent would use the one turn up, and the comment then be sent unheld. Once it has
/// taken its request it passes on every other, which is as good as being taken away.
///
/// # Panics
///
/// Where the page will not be routed.
pub async fn take_next_request(world: &WebWorld, method: &'static str, asks: Asks, take: Take) {
    let taken = Arc::new(AtomicBool::new(false));
    world
        .page()
        .route("**/*", move |route| {
            let taken = taken.clone();
            let take = take.clone();
            async move {
                let request = route.request();
                let path = Url::parse(&request.url()).map_or_default(|url| url.path().to_owned());
                if !asks(&path) || request.method() != method || taken.swap(true, Ordering::SeqCst)
                {
                    return route.fallback(None).await;
                }
                take(route).await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}

/// Lets an answer held back through, and says once it has been.
pub type LetThrough = oneshot::Sender<oneshot::Sender<()>>;

/// What the server answers as things are when the page asks, kept back until
/// the scenario lets it through. What is kept is the promise of the answer, made when the scenario
/// holds it back, since the server may not have answered by the time the scenario lets it through
/// when it is busy.
#[derive(Default)]
pub struct HeldBack(Mutex<Option<oneshot::Receiver<LetThrough>>>);

/// Holds back the answer to the next request made by `method` to a path `asks` holds of.
///
/// # Panics
///
/// Where the page will not be routed.
pub async fn hold_back(world: &mut WebWorld, method: &'static str, asks: Asks) {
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
    take_next_request(world, method, asks, take).await;
}

/// Whether an answer is being held back, so that the page is waiting and will be until it is let
/// through.
pub fn is_held_back(world: &WebWorld) -> bool {
    world
        .kept::<HeldBack>()
        .is_some_and(|HeldBack(held)| held.lock().expect("what was held back").is_some())
}

/// Waits until the server has answered what is being held back, and so has done what it was asked,
/// though the page has not been told.
///
/// # Panics
///
/// Where nothing is being held back, or the server has not answered in ten seconds.
pub async fn has_been_answered(world: &WebWorld) {
    let answered = || {
        let HeldBack(held) = world.kept::<HeldBack>().expect("No answer was held back.");
        held.lock()
            .expect("what was held back")
            .as_ref()
            .is_some_and(|awaited| !awaited.is_empty())
    };
    for _ in 0..200 {
        if answered() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("The server never answered what was to be held back.");
}

#[given("the answer held back is let through")]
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
