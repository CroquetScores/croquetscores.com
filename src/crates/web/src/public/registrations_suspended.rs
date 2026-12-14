//! Where a reader registering is sent when reCAPTCHA cannot be reached to judge them, as
//! `registrationsSuspended.ts` is for the TypeScript site. It says registering is suspended for now
//! and to try again later, and says it to everybody alike. Nothing stays suspended: each
//! registration asks afresh, so this page stops being where anybody is sent the moment reCAPTCHA
//! answers again.
//!
//! It needs no scripting and nobody signed in.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::routing::get;

use crate::escape::escape;
use crate::language::speaking_of;
use crate::public::{PublicPages, words_in_the_shell};
use crate::site::site_name_of;

/// Where the page is.
pub const REGISTRATIONS_SUSPENDED_PATH: &str = "/account/registrations-suspended";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_registrations_suspended_page<S>(
    router: Router<S>,
    pages: Arc<PublicPages>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        REGISTRATIONS_SUSPENDED_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let nothing = HashMap::new();
            let title = speaking.say("registrationsSuspended.title", &nothing);
            let home = speaking.say(
                "registrationsSuspended.home",
                &HashMap::from([("siteName", site_name_of(extensions))]),
            );
            let body = format!(
                r#"          <h1>{}</h1>
          <p>{}</p>
          <p>{}</p>
          <p><a href="/">{}</a></p>"#,
                escape(&title),
                escape(&speaking.say("registrationsSuspended.explanation", &nothing)),
                escape(&speaking.say("registrationsSuspended.tryAgainLater", &nothing)),
                escape(&home),
            );
            words_in_the_shell(
                &pages,
                extensions,
                REGISTRATIONS_SUSPENDED_PATH,
                &title,
                &body,
            )
        }),
    )
}
