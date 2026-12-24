//! Where a reader without scripting is sent from a page that cannot be used without it: the
//! register page and the forgot password page, which are guarded by reCAPTCHA. It says why, and
//! offers the way back for when scripting is on, and the way home. Which of the two they came from
//! is in the address, and one that names neither is about registering, as the page always was. It
//! needs no scripting itself, and nobody signed in.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::routing::get;

use crate::languages::page_words::speaking_of;
use crate::public::accounts::forgot_password::FORGOT_PASSWORD_PATH;
use crate::public::accounts::register::REGISTER_PATH;
use crate::public::{PublicPages, given_once, words_in_the_shell};
use crate::serving::site::site_name_of;
use crate::writing::escape::escape;

/// Where the page is.
pub const JAVA_SCRIPT_REQUIRED_PATH: &str = "/account/java-script-required";

/// Where the page is for a reader who came to ask for a way back in.
pub const JAVA_SCRIPT_REQUIRED_FOR_A_WAY_BACK_IN: &str =
    "/account/java-script-required?for=forgot-password";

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
            let (path, explanation, back, back_to) =
                if given_once(request.uri(), "for").as_deref() == Some("forgot-password") {
                    (
                        JAVA_SCRIPT_REQUIRED_FOR_A_WAY_BACK_IN,
                        "javaScriptRequired.forgotPassword.explanation",
                        FORGOT_PASSWORD_PATH,
                        "javaScriptRequired.forgotPassword.back",
                    )
                } else {
                    (
                        JAVA_SCRIPT_REQUIRED_PATH,
                        "javaScriptRequired.explanation",
                        REGISTER_PATH,
                        "javaScriptRequired.register",
                    )
                };
            let body = format!(
                r#"          <h1>{}</h1>
          <p>{}</p>
          <p><a href="{back}">{}</a></p>
          <p><a href="/">{}</a></p>"#,
                escape(&title),
                escape(&speaking.say(explanation, &nothing)),
                escape(&speaking.say(back_to, &nothing)),
                escape(&home),
            );
            words_in_the_shell(&pages, extensions, path, &title, &body)
        }),
    )
}
