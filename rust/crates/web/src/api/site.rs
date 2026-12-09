//! `/api/site`: JSON, for the website's own pages, as `src/web/api/site/index.ts` is for the
//! TypeScript site, and not for apps, which have an API of their own. Its routes arrive here as
//! the features that ask them are converted (#1178).
//!
//! The first is the one errors.feature sends a body it cannot read to, changing a key's limits.
//! It is brought whole, with the operation it sends, rather than as an address that only reads a
//! body, so that nothing here answers otherwise than the TypeScript site would. No reader can be
//! signed in to the Rust site yet, since it has no sessions, so for now every body it can read is
//! refused as nobody's; its own feature, apiKeys.feature, comes with signing in.
//!
//! The second is the health check, which unknownHost.feature asks from an address that is no
//! website's. The third is the question put to the help, which the panel at the top of the help
//! asks as it is typed (helpSearch.feature).

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::change_api_key_limits::ChangeApiKeyLimits;
use croquetscores_application::operations::help::search_help::SearchHelp;
use croquetscores_domain::accounts::account::AccountId;
use serde_json::{Value, json};

use crate::errors::Failed;
use crate::help_search::{HELP_SEARCH_API_PATH, answer_help_question};
use crate::language::speaking_of;
use crate::public::help::help_address_of;
use crate::reader::reader_of;
use crate::request_body::{number_of, said_in, text_of};
use crate::requested_at::RequestedAt;

/// The router given, with the routes of `/api/site` on it, each sending what it is asked to the
/// mediator the router holds.
pub fn register_api_site(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router
        .route("/api/site/health", get(health))
        .route("/api/site/api-keys/limits", post(change_api_key_limits))
        .route(HELP_SEARCH_API_PATH, post(search_help))
}

// A question put to the help, answered with the pages most likely to answer it
// (helpSearch.feature). Open to anybody, as the help is: nothing it answers with is not on a page
// anyone can read. In the language the reader reads, and in the first language where that has
// nothing to say, as the first page of the help answers its form.
async fn search_help(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let speaking = speaking_of(&parts.extensions);
    let answered = answer_help_question(
        said.get("query").and_then(Value::as_str),
        speaking.language.tag,
        speaking.offered.first().map(|first| first.tag),
        |tag, rules, query| mediator.query(SearchHelp { tag, rules, query }),
        help_address_of,
    )
    .await?;
    let (status, sent) = match answered {
        Ok(answers) => (
            StatusCode::OK,
            json!({
                "results": answers
                    .iter()
                    .map(|answer| json!({
                        "title": answer.title,
                        "url": answer.url,
                        "snippet": answer.snippet,
                        "score": answer.score,
                    }))
                    .collect::<Vec<_>>(),
            }),
        ),
        Err(refused) => (StatusCode::BAD_REQUEST, json!({ "error": refused.code() })),
    };
    Ok((
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        sent.to_string(),
    )
        .into_response())
}

// That the process is up and answering, for a load balancer or an uptime probe, which call it by
// an address that is no website's: the placing lets it through for that (site.rs). It reads
// nothing, the database included, so that a site whose database is down is not taken for one
// that is.
async fn health() -> Response {
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        r#"{"status":"ok"}"#,
    )
        .into_response()
}

// Only what the reader is signed in to can be asked about, so nobody signed in is refused before
// anything is looked up.
fn signed_in_or_refused(extensions: &Extensions) -> Result<AccountId, Response> {
    reader_of(extensions).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            r#"{"error":"NotSignedIn"}"#,
        )
            .into_response()
    })
}

// The limits of a key changed, the key named in the body by the id the list gave it, since an id
// has a slash in it and an address has no place for one (apiKeys.feature). The body is read before
// the reader is asked, as Fastify reads it before any handler of the TypeScript site's.
async fn change_api_key_limits(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let command = ChangeApiKeyLimits::new(
        reader.value(),
        text_of(&said, "keyId"),
        number_of(&said, "perMinute"),
        number_of(&said, "perDay"),
        requested_at.moment(),
    );
    mediator.send(command).await?;
    Ok((StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response())
}
