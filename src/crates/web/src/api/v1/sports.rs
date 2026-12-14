//! `GET /api/v1/tournaments/sports`: the sports the site offers, for apps (sports.feature), as
//! `sports.ts` answers it for the TypeScript site. It follows the list's conventions
//! (tournaments.rs): a key that was sent and does not work is refused and having none is not, and
//! an answer carries a mark so that one the app has is answered not modified.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{object, send_conditionally, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::tournaments::asked_in;
use crate::api::v1::{refusal, with_headers};
use crate::language::{language_named, offered_as, speaking_in, speaking_of};
use crate::site::website_of;

/// The sports the website asked offers, each by its code and its name in the language the address
/// asks for.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where the mediator does, as `Mediator::query` says.
pub async fn sports(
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

    // Named in the language asked for with `language`, and in English where none is, found by its
    // tag and not by being first, so that reordering the languages does not change what an app
    // that asks for none is told. Not the language the browser asks for, which an app's request
    // carries by accident of the library it is made with, and which would make the same address
    // answer differently from one app to the next. A language the site does not offer is refused
    // rather than answered in English, so that a mistyped one is found out by the app's author and
    // not by their users. One said twice is no one language, and is refused as one not offered.
    let offered = speaking_of(&parts.extensions).offered;
    let asked = asked_in(parts.uri.query());
    let found = match asked.get("language") {
        None => offered_as("en", offered).or_else(|| offered.first()),
        Some(language) => language_named(language, offered),
    };
    let Some(found) = found else {
        return with_headers(
            refusal(
                StatusCode::BAD_REQUEST,
                "Sports.LanguageNotOffered",
                "The site does not offer that language.",
                Some("language"),
            ),
            &headers,
        );
    };
    let speaking = speaking_in(found, offered);
    let nothing = HashMap::new();

    let sports: Vec<String> = sports_offered(website_of(&parts.extensions).site())
        .iter()
        .map(|sport| {
            object(&[
                ("code", text(sport.code())),
                (
                    "name",
                    text(&speaking.say(&format!("sport.{}", sport.code()), &nothing)),
                ),
            ])
        })
        .collect();

    // By its mark alone: there is no date a list of sports changed on, since it changes only when
    // the site does.
    let said = object(&[("sports", format!("[{}]", sports.join(",")))]);
    with_headers(send_conditionally(&parts.headers, said, None), &headers)
}
