//! `GET /api/v1/tournaments/formats`: the formats a tournament may be played in, for apps
//! (formats.feature), as `formats.ts` answers it for the TypeScript site. It says what the site's
//! own page for a new tournament says of them, so that an app and the page offer the same choices.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::header::VARY;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::tournaments::value_objects::tournament_formats::formats_offered;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{object, send_conditionally, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::tournaments::asked_in;
use crate::api::v1::{refusal, with_headers};
use crate::language::{offered_as, speaking_in, speaking_of};
use crate::site::website_of;

/// The formats the website asked offers, each by the name it is made by, its name in the reader's
/// language, and whether it is played by teams and draws level tests.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where the mediator does, as `Mediator::query` says.
pub async fn formats(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match counted(&mediator, &allowances, &parts, Asks::Choices).await {
            Ok(counted) => counted,
            Err(refused) => return refused,
        };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }

    // Said in the address, a language is a choice and not a hint as a browser's list is, so one
    // the site does not have is refused instead of answered in another that the app did not ask
    // for. Said twice, no one language was chosen, and it is refused as one the site does not
    // have.
    let mut speaking = speaking_of(&parts.extensions);
    let asked = asked_in(parts.uri.query());
    if let Some(language) = asked.get("language") {
        let Some(chosen) = offered_as(language, speaking.offered) else {
            return with_headers(
                refusal(
                    StatusCode::BAD_REQUEST,
                    "Formats.LanguageNotOffered",
                    "The site has no such language: give the tag of one it offers, such as de.",
                    Some("language"),
                ),
                &headers,
            );
        };
        speaking = speaking_in(chosen, speaking.offered);
    }
    let nothing = HashMap::new();

    // The code is the name a format is made by (createTournament.feature), so that what an app
    // reads here is what it sends there. Only the name a person is shown is in their language.
    let formats: Vec<String> = formats_offered(website_of(&parts.extensions).site())
        .iter()
        .map(|format| {
            object(&[
                ("code", text(format.name())),
                (
                    "name",
                    text(&speaking.say(&format!("format.{}", format.code()), &nothing)),
                ),
                ("teams", format.is_team_format().to_string()),
                ("drawsLevelTests", format.draws_level_tests().to_string()),
            ])
        })
        .collect();
    let said = object(&[("formats", format!("[{}]", formats.join(",")))]);

    // Said to whoever asks in a language, so that what one language is told is not kept for
    // another. The site's remembered language outranks the header, so the cookie that holds it is
    // named too. There is no date to say it changed by: the list changes only when the site does,
    // which the mark shows.
    let mut answer = send_conditionally(&parts.headers, said, None);
    answer
        .headers_mut()
        .insert(VARY, HeaderValue::from_static("Accept-Language, Cookie"));
    with_headers(answer, &headers)
}
