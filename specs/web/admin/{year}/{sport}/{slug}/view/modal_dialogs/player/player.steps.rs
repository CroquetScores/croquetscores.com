//! The player dialog (`modal_dialogs/player/`), open over a tournament's page. What finds a field,
//! presses a button and reads a modal dialog is shared with the admin's other forms and dialogs;
//! these are what the player dialog adds.

// The steps, a module for each part.
#[path = "support/player/its_flag.rs"]
mod its_flag;
#[path = "support/player/laid_out.rs"]
mod laid_out;
#[path = "support/player/opened.rs"]
mod opened;
#[path = "support/player/the_byes_dialog.rs"]
mod the_byes_dialog;
#[path = "support/player/what_it_says.rs"]
mod what_it_says;
#[path = "support/player/what_was_kept.rs"]
mod what_was_kept;

pub use what_it_says::{all_marked, says_nothing_was_added, says_something, says_was_added};

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use playwright_rs::protocol::{Request, ResponseObject};
use tokio::sync::oneshot;
use url::Url;

use crate::support::world::WebWorld;

// The open dialog as a selector rather than a locator, for the page to be asked about and for the
// marks to be looked for within: the one `dialog_of` finds.
const OPEN: &str = "dialog[open]";

/// What a scenario is waiting to be answered: the next answer the page is given that `wanted`
/// takes, by its address and the method it was asked with. Listened for before what makes the
/// request is done, as Playwright's `waitForResponse` is begun, so that an answer that comes
/// quickly is not missed.
///
/// Playwright for Rust has a listener that cannot be taken away and no wait with a test of the
/// answer, so each listener is left in place, and does nothing once it has told of its answer.
/// An answer there does not say what it was asked with, so the requests `wanted` takes are noted
/// as they are sent, and the first answer to an address among them is the one told of. Not the
/// request's being finished, which is told of for some answers and not for others.
///
/// # Panics
///
/// Where the page cannot be listened to.
pub async fn next_answer(
    world: &WebWorld,
    wanted: impl Fn(&Url, &str) -> bool + Send + Sync + 'static,
) -> oneshot::Receiver<()> {
    let (tell, told) = oneshot::channel();
    let tell = Arc::new(Mutex::new(Some(tell)));
    let asked = Arc::new(Mutex::new(HashSet::<String>::new()));
    let noting = asked.clone();
    world
        .page()
        .on_request(move |request: Request| {
            let address = request.url();
            if Url::parse(&address).is_ok_and(|url| wanted(&url, &request.method())) {
                noting.lock().expect("what was asked").insert(address);
            }
            async { Ok(()) }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    world
        .page()
        .on_response(move |response: ResponseObject| {
            let taken = asked
                .lock()
                .expect("what was asked")
                .contains(response.url());
            let tell = tell.clone();
            async move {
                if taken && let Some(tell) = tell.lock().expect("who to tell").take() {
                    let _ = tell.send(());
                }
                Ok(())
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    told
}

/// Waits for the answer [`next_answer`] listens for, as long as Playwright waits for one.
///
/// # Panics
///
/// Where no such answer comes in thirty seconds.
pub async fn answered(told: oneshot::Receiver<()>) {
    tokio::time::timeout(Duration::from_secs(30), told)
        .await
        .expect("The site never answered.")
        .expect("The page stopped being listened to.");
}

// Opened ------------------------------------------------------------------------

// Its flag -------------------------------------------------------------------------

// What it says -----------------------------------------------------------------------

// Laid out ----------------------------------------------------------------------

// What was kept ------------------------------------------------------------------

// The dialog about byes ---------------------------------------------------------
