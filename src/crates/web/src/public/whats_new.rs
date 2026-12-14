//! Where the alert about what's new posts the reader's choice, as `whatsNew.ts` among the public
//! pages is for the TypeScript site. It records the choice and sends the reader back where they
//! were, which is what makes it work with scripting switched off, as the theme's does
//! (whatsNew.feature).

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use axum::routing::post;
use serde_json::Value;

use crate::errors::Failed;
use crate::language::speaking_of;
use crate::public::PublicPages;
use crate::public::theme::{sent_back_keeping, unrecognised};
use crate::request_body::said_in;
use crate::whats_new::{AlertKind, Choice, WHATS_NEW_CHOICE_PATH, release_of, remembering_choice};

/// The router given, with the alert's choices on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_whats_new_route<S>(router: Router<S>, pages: Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        WHATS_NEW_CHOICE_PATH,
        post(move |request: Request| async move { choose(&pages, request).await }),
    )
}

async fn choose(pages: &PublicPages, request: Request) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let field = |name: &str| said.get(name).and_then(Value::as_str);
    let (Some(kind), Some(choice)) = (
        field("alert").and_then(|name| name.parse::<AlertKind>().ok()),
        field("choice").and_then(|name| name.parse::<Choice>().ok()),
    ) else {
        return Ok(unrecognised("WhatsNew.Unrecognised"));
    };
    // Asked of the help now rather than carried in the form, which anybody can write anything in.
    let first = speaking_of(&parts.extensions)
        .offered
        .first()
        .map(|first| first.tag);
    let released = release_of(&pages.help, first, kind)
        .await
        .map_err(|failure| Failed(Box::new(failure)))?;
    let cookie = remembering_choice(kind, choice, released.as_deref());
    Ok(sent_back_keeping(&said, cookie.as_deref()))
}
