//! Where the language choice in the footer posts. It records the choice and sends the reader back
//! where they were, which is what makes it work with no scripting, as the theme's does
//! (theme.rs). Which language a page is in is read from the cookie this keeps, by the layer in
//! the site's `languages/page_words.rs`.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use axum::routing::post;
use serde_json::Value;

use crate::languages::page_words::{LANGUAGE_COOKIE, offered_as, speaking_of};
use crate::public::site_pages::theme::{A_YEAR, KEPT_BY_THE_SERVER, sent_back, unrecognised};
use crate::requests::body::said_in;
use crate::serving::errors::Failed;

/// Where the choice is posted.
pub const LANGUAGE_PATH: &str = "/language";

/// The router given, with the choice of language on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_language_route<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(LANGUAGE_PATH, post(choose))
}

async fn choose(request: Request) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    // Only a language the site offers, by its tag in any case, as the cookie is read back. Anything
    // else would be kept in the cookie and passed over on every page after, which is a choice that
    // did nothing and said so nowhere.
    let offered = speaking_of(&parts.extensions).offered;
    let Some(language) = said
        .get("language")
        .and_then(Value::as_str)
        .and_then(|tag| offered_as(tag, offered))
    else {
        return Ok(unrecognised("Language.Unrecognised"));
    };
    // Kept as the theme's is, and for the same reasons, under the tag the site offers it by.
    let cookie = format!(
        "{LANGUAGE_COOKIE}={}; Max-Age={A_YEAR}; {KEPT_BY_THE_SERVER}",
        language.tag
    );
    Ok(sent_back(&said, &cookie))
}
