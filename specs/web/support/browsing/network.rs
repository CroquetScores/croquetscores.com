//! What a scenario's page is asking the site, so that a step can wait until it has stopped, as
//! Playwright for JavaScript's `networkidle` waits. Playwright for Rust takes `networkidle` for the
//! page having loaded, which a page that goes on asking after it has loaded, as the admin does as
//! it starts, has long since done. So each page a scenario opens is watched from the start, and a
//! step waits on what was watched.
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use playwright_rs::protocol::WaitUntil;
use playwright_rs::{BrowserContext, Page, Request};

use super::super::world::WebWorld;

/// How many of the page's requests are still unanswered, and when the last was sent or answered.
struct Traffic {
    waiting: usize,
    last: Instant,
}

/// The requests of the scenario's page, as they are watched.
#[derive(Clone)]
struct Watched(Arc<Mutex<Traffic>>);

/// Watches every request `page` sends from now on, until it is answered or fails.
///
/// # Panics
///
/// Where the page cannot be watched.
async fn watch(page: &Page) -> Watched {
    let traffic = Arc::new(Mutex::new(Traffic {
        waiting: 0,
        last: Instant::now(),
    }));
    let watched = traffic.clone();
    page.on_request(move |request: Request| {
        let traffic = watched.clone();
        async move {
            {
                let mut now = traffic.lock().expect("the traffic");
                now.waiting += 1;
                now.last = Instant::now();
            }
            // Asked after apart from the watching, which every request the page sends waits on.
            tokio::spawn(async move {
                while request.existing_response().is_none() && request.failure().is_none() {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                let mut now = traffic.lock().expect("the traffic");
                now.waiting -= 1;
                now.last = Instant::now();
            });
            Ok(())
        }
    })
    .await
    .expect("the page watched");
    Watched(traffic)
}

/// Opens the scenario's page in `context`, watched from the start, in place of any it had.
///
/// # Panics
///
/// Where the browser will not open a page, or it cannot be watched.
pub async fn open_page(world: &mut WebWorld, context: &BrowserContext) {
    let page = context.new_page().await.expect("a page");
    world.keep(watch(&page).await);
    world.page = Some(page);
}

/// Waits until the scenario's page has asked nothing for half a second, as Playwright's
/// `networkidle` does, and for half a second at least: a step that has just pressed something
/// waits on what pressing it sends, which the page may not have sent yet. A page the scenario
/// opened some other way is waited on as Playwright for Rust waits.
///
/// # Panics
///
/// Where the page is still asking after half a minute.
pub async fn network_idle(world: &WebWorld) {
    let Some(Watched(traffic)) = world.kept::<Watched>() else {
        world
            .page()
            .wait_for_load_state(Some(WaitUntil::NetworkIdle))
            .await
            .unwrap_or_else(|failure| panic!("The page never fell quiet: {failure}"));
        return;
    };
    let asked = Instant::now();
    let until = asked + Duration::from_secs(30);
    let quiet_for = Duration::from_millis(500);
    loop {
        {
            let now = traffic.lock().expect("the traffic");
            if now.waiting == 0 && now.last.elapsed() >= quiet_for && asked.elapsed() >= quiet_for {
                return;
            }
        }
        assert!(Instant::now() < until, "The page never stopped asking.");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
