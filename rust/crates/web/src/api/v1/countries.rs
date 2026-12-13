//! `GET /api/v1/countries`: the countries there are and the regions of each, for apps
//! (countries.feature), as `countries.ts` answers it for the TypeScript site. It was only at
//! `/api/site/tournaments/new`, which is for the signed-in reader of the website's own form and
//! carries much else.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::text::{by_name, by_name_in};
use croquetscores_domain::tournaments::value_objects::countries::Countries;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{object, send_conditionally, text};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::tournaments::asked_in;
use crate::api::v1::{refusal, with_headers};
use crate::language::{Speaking, offered_as, speaking_in, speaking_of};

/// Every country, named in the language the address asks for, with its regions. A key that was
/// sent and does not work is refused, and having none is not, as the list of tournaments does.
///
/// # Panics
///
/// Where the request was never spoken to, as `speaking_of` says; where the reader's language, and
/// the one it falls back to, have no words for a key it says, as `Speaking::say` does; or where the
/// mediator does, as `Mediator::query` says; or where `countries_spoken_in` does, as it says.
/// Otherwise never in practice: the domain's tables of countries make countries, as
/// `Countries::there_are` says.
pub async fn countries(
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

    // Only what the address says chooses the language. The cookie and the browser's headers that
    // choose it for the site's pages are not looked at, so that an app which did not ask is
    // answered as it was the last time. A language the site does not offer is refused rather than
    // answered in English, which an app would show without knowing it was not the one asked. A
    // language said twice is no one language, and is refused as one not offered.
    let offered = speaking_of(&parts.extensions).offered;
    let asked = asked_in(parts.uri.query());
    let chosen = match asked.get("language") {
        // English is looked for by its tag and not taken as the site's first language, which is
        // only the one it falls back to and could be another.
        None => offered_as("en", offered).or_else(|| offered.first()),
        Some(language) => offered_as(language, offered),
    };
    let Some(chosen) = chosen else {
        return with_headers(
            refusal(
                StatusCode::BAD_REQUEST,
                "Countries.LanguageUnknown",
                "The site has no language with that tag.",
                Some("language"),
            ),
            &headers,
        );
    };

    // By its mark alone: nothing says when the list last changed, since it changes only when the
    // site is deployed.
    let said = object(&[(
        "countries",
        countries_spoken_in(&speaking_in(chosen, offered)),
    )]);
    with_headers(send_conditionally(&parts.headers, said, None), &headers)
}

/// Every country by its code, named and put in order as `speaking`'s language has it, as JSON. A
/// region is named as it was recorded, since there are hundreds, most already in their own
/// country's language.
///
/// # Panics
///
/// Where the domain's tables of countries are not ones that make countries, which is a fault in
/// them (`Countries::there_are`). Otherwise never in practice: only where `by_name` does, and it
/// says why it does not.
fn countries_spoken_in(speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let mut named: Vec<(String, String)> = Countries::there_are()
        .all()
        .into_iter()
        .map(|country| {
            let name = speaking.say(&format!("country.{}", country.code()), &nothing);
            let regions: Vec<String> = country
                .regions()
                .iter()
                .map(|region| {
                    object(&[("code", text(region.code())), ("name", text(region.name()))])
                })
                .collect();
            let said = object(&[
                ("code", text(country.code())),
                ("name", text(&name)),
                ("regions", format!("[{}]", regions.join(","))),
            ]);
            (name, said)
        })
        .collect();
    // Every language the site offers is one ICU can order by; one it could not is ordered as
    // English is, rather than the list being refused for it.
    match by_name_in(speaking.language.tag) {
        Ok(in_order) => named.sort_by(|one, other| in_order(&one.0, &other.0)),
        Err(_) => named.sort_by(|one, other| by_name(&one.0, &other.0)),
    }
    let countries: Vec<String> = named.into_iter().map(|(_, said)| said).collect();
    format!("[{}]", countries.join(","))
}
