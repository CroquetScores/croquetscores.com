//! `GET /api/v1/tournaments/{id}/permissions`: what the key sent, or the reader signed in where no
//! key is sent, may do in a tournament (permissions.feature), so that an app can tell the reader
//! they are neither a manager nor a scorer before they send a score, and not after a write is
//! refused.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::itself::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDo, WhatAKeyMayDoInTournament, WhatAReaderMayDoInTournament,
};
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::{key_of, refuse_key};
use crate::api::v1::conditional::{object, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::{admitted, refusal, with_headers};
use crate::readers::reader::reader_of;
use crate::serving::errors::Failed;

/// What the key sent may do in the tournament named by the part of its id after `tournament/`,
/// or, where none is sent, the reader signed in to the website. A key sent is judged alone, even
/// where a session came with it, as a change is (`writer.rs`), so that a key that does not work is
/// not mended by whoever happens to be signed in. Who is asking is known before anything else, and
/// a tournament there is not is told only once they are, so that a key that does not work learns
/// nothing of which tournaments there are.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn permissions(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let (mut parts, _) = request.into_parts();
    let Counted { headers, .. } =
        match admitted(&mediator, &allowances, &mut parts, Asks::Read).await {
            Ok(admitted) => admitted,
            Err(refused) => return refused,
        };
    // An address whose id could not be read is answered as axum answers one, once it is counted.
    let id = match id {
        Ok(Path(id)) => id,
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    let tournament = format!("tournament/{id}");
    let asked = if let Some(key) = key_of(&parts.headers) {
        mediator
            .query(WhatAKeyMayDoInTournament { key, tournament })
            .await
    } else if let Some(account) = reader_of(&parts.extensions) {
        mediator
            .query(WhatAReaderMayDoInTournament {
                account,
                tournament,
            })
            .await
            .map(Some)
    } else {
        return with_headers(refuse_key(false), &headers);
    };
    let answer = match asked {
        Ok(None) => refuse_key(true),
        Ok(Some(may)) => answered(may),
        Err(failure)
            if failure
                .downcast_ref::<Refused>()
                .map(Refused::code)
                .is_some_and(|code| {
                    code == "WhatAKeyMayDoInTournament.NoSuchTournament"
                        || code == "WhatAReaderMayDoInTournament.NoSuchTournament"
                }) =>
        {
            refusal(
                StatusCode::NOT_FOUND,
                "Tournament.NotFound",
                "There is no such tournament.",
                None,
            )
        }
        Err(failure) => Failed(failure).into_response(),
    };
    with_headers(answer, &headers)
}

/// What `may` says, to the key or the reader that asked and to nobody else, so it is neither kept
/// nor shared, and a cache in between is told the answer differs with the key and the session.
fn answered(may: WhatAKeyMayDo) -> Response {
    (
        [
            (CACHE_CONTROL, "no-store"),
            (VARY, "Authorization, Cookie"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        object(&[
            ("part", text(may.part.code())),
            ("mayRead", may.may_read.to_string()),
            ("mayWrite", may.may_write.to_string()),
        ]),
    )
        .into_response()
}
