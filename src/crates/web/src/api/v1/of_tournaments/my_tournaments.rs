//! What the admin's first page asks (`my_tournaments.feature`): the tournaments the caller manages
//! or scores that start in a year, `GET /api/v1/my/tournaments?year=2026`; the years they have any
//! in, `GET /api/v1/my/tournament-years`; and the names of the website's tournaments, for the form
//! that creates one to suggest from, `GET /api/v1/tournaments/names`.
//!
//! Each was at `/api/site`, where a key did not stand in for the session, and is only here now.
//! Whose a tournament is is the caller's own, by the key sent or else the reader signed in: nothing
//! a caller sends can name another account. A key is told what its account would be, the roles it
//! holds among it, since this only reads; one made for one tournament is told of that one alone, as
//! it may read no other.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfile;
use croquetscores_application::operations::tournaments::itself::tournament_years_of_account::TournamentYearsOfAccount;
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::{
    TournamentOfAccount, TournamentsOfAccount,
};
use croquetscores_application::operations::tournaments::websites::tournament_names_of_website::TournamentNamesOfWebsite;
use serde_json::{Map, Value, json};

use crate::api::v1::of_tournaments::tournaments::asked_in;
use crate::api::v1::rate_limit::{Allowances, Asks};
use crate::api::v1::writer::{asked_by_reader, read_for};
use crate::api::v1::{refusal, with_headers};
use crate::serving::site::website_of;

/// The tournaments the caller manages or scores that start in the year the address asks, as the
/// admin lists them, and whether the caller is an administrator, which the list offers a
/// tournament's events to: said once and not of every row, since it is the caller's.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn my_tournaments(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let asked = match asked_by_reader(&mediator, &allowances, request, Asks::Managed).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    // A year it cannot read is a request it could not understand and not a rule broken, so it is
    // refused as the request's and not as an operation's.
    let Some(year) = year_asked(asked.parts.uri.query()) else {
        return with_headers(
            refusal(
                StatusCode::BAD_REQUEST,
                "MyTournaments.YearUnreadable",
                "The year is four digits, such as 2026.",
                Some("year"),
            ),
            &asked.headers,
        );
    };
    let website = website_of(&asked.parts.extensions).host().to_owned();
    let read = async {
        let tournaments = mediator
            .query(TournamentsOfAccount {
                account: asked.reader.clone(),
                website,
                year,
            })
            .await?;
        let profile = mediator
            .query(AccountProfile {
                account: asked.reader.clone(),
            })
            .await?;
        let listed: Vec<Value> = tournaments
            .iter()
            .filter(|tournament| within(asked.limited_to.as_deref(), &tournament.id))
            .map(listed)
            .collect();
        Ok::<_, Failure>(
            json!({
                "tournaments": listed,
                "administrator": profile.is_some_and(|profile| profile.is_administrator),
            })
            .to_string(),
        )
    };
    read_for(read.await, &asked.headers)
}

/// The years the caller has a tournament starting in, the newest first, each once; for a key made
/// for one tournament, that one's year alone.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn my_tournament_years(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let asked = match asked_by_reader(&mediator, &allowances, request, Asks::Managed).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let website = website_of(&asked.parts.extensions).host().to_owned();
    let read = async {
        let years = mediator
            .query(TournamentYearsOfAccount {
                account: asked.reader.clone(),
                website: website.clone(),
            })
            .await?;
        let Some(limited_to) = asked.limited_to.as_deref() else {
            return Ok::<_, Failure>(json!({ "years": years }).to_string());
        };
        // The year of the one tournament such a key may read is found among the account's own,
        // which hold it wherever the key could have been made for it.
        let mut kept = Vec::new();
        for year in years {
            let tournaments = mediator
                .query(TournamentsOfAccount {
                    account: asked.reader.clone(),
                    website: website.clone(),
                    year,
                })
                .await?;
            if tournaments
                .iter()
                .any(|tournament| tournament.id == limited_to)
            {
                kept.push(year);
            }
        }
        Ok(json!({ "years": kept }).to_string())
    };
    read_for(read.await, &asked.headers)
}

/// What the website's tournaments are called, for the form that creates one to suggest a name
/// from. Matching what was typed to them is the form's, which has it as it is typed. Only for a
/// caller known by a key or a session, as only one may create a tournament, though the names are
/// those of the website's public pages; counted as a list a form chooses from.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn tournament_names(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let asked = match asked_by_reader(&mediator, &allowances, request, Asks::Choices).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let names = mediator
        .query(TournamentNamesOfWebsite {
            website: website_of(&asked.parts.extensions).host().to_owned(),
        })
        .await
        .map(|names| json!({ "names": names }).to_string());
    read_for(names, &asked.headers)
}

// Whether a tournament is one a caller limited to `limited_to` may be told of: any, where they are
// limited to none.
fn within(limited_to: Option<&str>, tournament: &str) -> bool {
    limited_to.is_none_or(|limited_to| limited_to == tournament)
}

// A year as an address writes one: four digits, the first not a nought. Asked more than once, it
// is read, its values joined by commas, which is never a year.
fn year_asked(query: Option<&str>) -> Option<i32> {
    let asked = asked_in(query);
    let year = asked.get("year")?;
    let bytes = year.as_bytes();
    let is_a_year = bytes.len() == 4 && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit);
    is_a_year.then(|| year.parse().ok()).flatten()
}

// A tournament as the list holds it, by the names the admin reads, with a region left out where
// there is none rather than said to be null.
fn listed(tournament: &TournamentOfAccount) -> Value {
    let mut said = Map::new();
    said.insert("id".into(), json!(tournament.id));
    said.insert("name".into(), json!(tournament.name));
    said.insert("starts".into(), json!(tournament.starts));
    said.insert("finishes".into(), json!(tournament.finishes));
    said.insert("address".into(), json!(tournament.address));
    said.insert("archived".into(), json!(tournament.archived));
    said.insert("country".into(), json!(tournament.country));
    if let Some(region) = &tournament.region {
        said.insert("region".into(), json!(region));
    }
    said.insert("worldRankings".into(), json!(tournament.world_rankings));
    said.insert("national".into(), json!(tournament.national));
    said.insert("international".into(), json!(tournament.international));
    said.insert("part".into(), json!(tournament.part.code()));
    Value::Object(said)
}
