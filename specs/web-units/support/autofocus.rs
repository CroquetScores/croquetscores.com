//! Waiting for the browser to take the reader where a page's autofocus says
//! (`specs/web-units/support/autofocus.ts`).
//!
//! A browser does not move focus as the page loads: it gathers what asks for autofocus and moves
//! focus when it next draws the page, which can come after the load a step waits for. A step that
//! asked straight away found the reader still on the page's body now and then, when the browser was
//! slow to draw, though focus always arrived.
//!
//! So a step asks from here, and waits only until focus has left the body. It does not wait for
//! focus to reach whatever the step expects: focus that lands somewhere else is answered at once,
//! and the step says where it went.
//!
//! Asked again and again from here rather than by a timer in the page, because a scenario's browser
//! has scripting switched off unless a step asks for it.
use std::time::{Duration, Instant};

use crate::browser::Browsing;

/// How long a browser is given to draw the page and move focus.
const PATIENCE: Duration = Duration::from_secs(2);
const BETWEEN: Duration = Duration::from_millis(25);

const FOCUS_HAS_MOVED: &str = "() => {
  const active = document.activeElement;
  return active !== null && active !== document.body && active !== document.documentElement;
}";

/// Returns once the browser has moved focus off the page's body, or once it has been given long
/// enough to, whichever comes first. Either way the step then asks where focus is, and fails if it
/// is not where it should be.
///
/// # Panics
///
/// As `Browsing::evaluate` does: where the page cannot be asked whether focus has moved.
pub async fn autofocus_settled(browsing: &Browsing) {
    let give_up_at = Instant::now() + PATIENCE;
    while Instant::now() < give_up_at {
        if browsing.evaluate::<_, bool>(FOCUS_HAS_MOVED, &()).await {
            return;
        }
        tokio::time::sleep(BETWEEN).await;
    }
}
