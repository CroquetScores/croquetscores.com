//! The players the world rankings know, imported as an administrator asks from the page for it
//! (importWorldRankingPlayers.feature). Ported from the route of `src/web/api/site/index.ts` at
//! `/world-ranking-players/import`.
//!
//! It is answered as it goes, a line of JSON for each thing the import says, so that the page can
//! show each as it comes rather than all of them once both lists have been read. A refusal before
//! the import says anything is answered as any refusal is. A failure after that can only be a last
//! line, since what has been answered cannot be taken back.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayers;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::{
    ImportReport, Report,
};
use futures_util::stream;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::signed_in_or_refused;
use crate::errors::{Failed, not_there};
use crate::request_body::said_in;
use crate::requested_at::RequestedAt;
use crate::site::website_of;

/// The router given, with the route the import is asked at on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_world_ranking_import(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router.route(
        "/api/site/world-ranking-players/import",
        post(import).fallback(|| async { not_there() }),
    )
}

// The import run apart from the answer, so that the answer can begin with its first line while
// the rest of the lists are still being read. An import whose reader has gone carries on to the
// end, since every list it keeps is kept whole, and says no more.
async fn import(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    // The body read before the reader is asked, as Fastify reads it before any handler.
    let (parts, body) = request.into_parts();
    said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let (lines, mut said) = mpsc::unbounded_channel::<String>();
    // A reader that has gone has dropped the other end, and the line is then said to nobody.
    let report: Report = Arc::new(move |report| {
        let _ = lines.send(line_of(&report));
    });
    let command = ImportWorldRankingPlayers::new(
        reader.value(),
        report,
        requested_at.moment(),
        website_of(&parts.extensions).host(),
    );
    let mut importing = tokio::spawn(async move { mediator.send(command).await });
    // Whichever comes first, a line or the end, with a line preferred, since an import that ended
    // with something said is answered with what it said. The lines also end when the import does,
    // since it lets go of what it says them with, so an end with nothing said is the import's own
    // refusal, answered as any refusal is.
    let (first, importing) = tokio::select! {
        biased;
        Some(line) = said.recv() => (Some(line), Importing::Running(importing)),
        ended = &mut importing => {
            let ended = ended.unwrap_or_else(|panicked| Err(Box::new(panicked)));
            match (said.recv().await, ended) {
                (None, Err(failure)) => return Err(Failed(failure)),
                (line, ended) => (line, Importing::Ended(ended)),
            }
        },
    };
    let lines = stream::unfold(
        Following {
            first,
            said,
            importing: Some(importing),
        },
        |mut following| async move {
            let line = match following.first.take() {
                Some(line) => Some(line),
                None => following.said.recv().await,
            };
            if let Some(line) = line {
                return Some((Ok::<_, std::convert::Infallible>(line), following));
            }
            // Every line said, since the import has let go of what it says them with: a last line
            // where it failed, so that the page never stops without saying why.
            let ended = match following.importing.take()? {
                Importing::Running(running) => running
                    .await
                    .unwrap_or_else(|panicked| Err(Box::new(panicked))),
                Importing::Ended(ended) => ended,
            };
            let failure = ended.err()?;
            tracing::error!(error = %failure, "The import failed partway");
            let last = format!("{}\n", json!({ "kind": "failed", "code": "Unknown" }));
            Some((Ok(last), following))
        },
    );
    // Told to whatever stands in front of the site not to hold the answer back until it is whole,
    // as nginx and much else does unless told, which would leave the page saying nothing until
    // both lists were read.
    Ok((
        StatusCode::OK,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/x-ndjson; charset=utf-8"),
        ],
        [("x-accel-buffering", "no")],
        Body::from_stream(lines),
    )
        .into_response())
}

// What is left to answer once the first line is known: it, if it has not yet been answered, the
// lines still to come, and the import, until it has been asked how it ended.
struct Following {
    first: Option<String>,
    said: mpsc::UnboundedReceiver<String>,
    importing: Option<Importing>,
}

// The import, still running, or how it ended where that was known before the first line was
// answered, since a task that has ended cannot be asked again.
enum Importing {
    Running(JoinHandle<Result<(), Failure>>),
    Ended(Result<(), Failure>),
}

// A thing the import says, as the TypeScript site writes it: a line of JSON.
fn line_of(report: &ImportReport) -> String {
    let said = match report {
        ImportReport::Reading { sport } => json!({ "kind": "reading", "sport": sport.code() }),
        ImportReport::Read { sport, players } => {
            json!({ "kind": "read", "sport": sport.code(), "players": players })
        }
        ImportReport::Kept { sport, players } => {
            json!({ "kind": "kept", "sport": sport.code(), "players": players })
        }
        ImportReport::Refused {
            sport,
            code,
            message,
        } => json!({
            "kind": "refused",
            "sport": sport.code(),
            "code": code,
            "message": message,
        }),
        ImportReport::Finished => json!({ "kind": "finished" }),
    };
    format!("{said}\n")
}
