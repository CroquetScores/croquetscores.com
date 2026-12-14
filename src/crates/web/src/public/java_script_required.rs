//! Where a reader without scripting is sent from a page that cannot be used without it, the
//! register page, which is guarded by reCAPTCHA, as `javaScriptRequired.ts` is for the TypeScript
//! site. It says why, and offers the way back for when scripting is on, and the way home. It needs
//! no scripting itself, and nobody signed in.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::routing::get;

use crate::escape::escape;
use crate::language::speaking_of;
use crate::public::register::REGISTER_PATH;
use crate::public::{PublicPages, words_in_the_shell};
use crate::site::site_name_of;

/// Where the page is.
pub const JAVA_SCRIPT_REQUIRED_PATH: &str = "/account/java-script-required";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_java_script_required_page<S>(
    router: Router<S>,
    pages: Arc<PublicPages>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        JAVA_SCRIPT_REQUIRED_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let nothing = HashMap::new();
            let title = speaking.say("javaScriptRequired.title", &nothing);
            let home = speaking.say(
                "javaScriptRequired.home",
                &HashMap::from([("siteName", site_name_of(extensions))]),
            );
            let body = format!(
                r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="{REGISTER_PATH}">{}</a></p>
          <p><a href="/">{}</a></p>"#,
                escape(&title),
                escape(&speaking.say("javaScriptRequired.explanation", &nothing)),
                escape(&speaking.say("javaScriptRequired.register", &nothing)),
                escape(&home),
            );
            words_in_the_shell(&pages, extensions, JAVA_SCRIPT_REQUIRED_PATH, &title, &body)
        }),
    )
}
