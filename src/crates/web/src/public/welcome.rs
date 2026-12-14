//! Where registering ends, as `welcome.ts` is for the TypeScript site. It says an email is on its
//! way, and to follow it, and it says so to everyone alike: a page that read differently for an
//! address already registered would tell anyone who tried which addresses have accounts. So it
//! knows nothing of who arrives and shows nothing of them, not even the address they gave, which
//! could only reach it in its own address, where it would end up in logs and in the browser's
//! history (welcome.feature).
//!
//! It needs nobody signed in, and no scripting.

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
pub const WELCOME_PATH: &str = "/account/welcome";

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_welcome_page<S>(router: Router<S>, pages: Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        WELCOME_PATH,
        get(move |request: Request| async move {
            let extensions = request.extensions();
            let speaking = speaking_of(extensions);
            let nothing = HashMap::new();
            let title = speaking.say("welcome.title", &nothing);
            let home = speaking.say(
                "welcome.home",
                &HashMap::from([("siteName", site_name_of(extensions))]),
            );
            let body = format!(
                r#"          <h1>{}</h1>
          <p>{}</p>
          <p>{}</p>
          <p><a href="/">{}</a></p>"#,
                escape(&title),
                escape(&speaking.say("welcome.checkEmail", &nothing)),
                escape(&speaking.say("welcome.nothingArrived", &nothing)),
                escape(&home),
            );
            words_in_the_shell(&pages, extensions, WELCOME_PATH, &title, &body)
        }),
    )
}
