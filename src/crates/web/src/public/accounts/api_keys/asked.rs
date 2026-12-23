//! The pages of a reader's API keys, in `public/accounts/api_keys.rs`: what is asked of the site
//! for them: the years and tournaments a key can be limited to, and the keys an account has.

use crate::page::form::Typed;
use crate::serving::errors::Failed;
use crate::serving::site::website_of;
use axum::http::Extensions;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::api_keys::api_keys_of_account::{
    ApiKeyShown, ApiKeysOfAccount,
};
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYear;
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;

use super::{EARLIEST_YEAR, LATEST_YEAR};

// The years the website the reader is on has tournaments in, the newest first, which are the years
// a key can be limited to a tournament of.
pub(super) async fn years_of(
    mediator: &Mediator,
    extensions: &Extensions,
) -> Result<Vec<i32>, Failed> {
    mediator
        .query(TournamentYears {
            website: website_of(extensions).host().to_owned(),
            sport: None,
        })
        .await
        .map_err(Failed)
}

// The tournaments of a year and a sport on the website the reader is on. Asked of a year that is
// none, or a sport that is none, as anything typed may be, it answers none. So does a sport the
// website does not offer, which the form offers all the same, since every sport is offered on
// every site: the website has no tournament of it, and asking would be refused rather than
// answered. A year is read as a number in decimal, with the spaces around it ignored.
pub(super) async fn tournaments_in(
    mediator: &Mediator,
    extensions: &Extensions,
    year: Option<&str>,
    sport: Option<&str>,
) -> Result<Vec<TournamentOfWebsite>, Failed> {
    let asked = year.and_then(|year| year.trim().parse::<f64>().ok());
    let Some(asked) = asked.filter(|asked| {
        asked.is_finite() && asked.fract() == 0.0 && (EARLIEST_YEAR..=LATEST_YEAR).contains(asked)
    }) else {
        return Ok(Vec::new());
    };
    let website = website_of(extensions);
    let Some(sport) = sport.filter(|sport| {
        sports_offered(website.site())
            .iter()
            .any(|each| each.code() == *sport)
    }) else {
        return Ok(Vec::new());
    };
    mediator
        .query(TournamentsInYear {
            website: website.host().to_owned(),
            year: asked,
            chose: FilterChosen {
                sport: Some(sport.to_owned()),
                ..FilterChosen::default()
            },
            month: None,
        })
        .await
        .map_err(Failed)
}

// The tournament the form says, where it says one, found by the year, the sport and the name as
// typed, which is compared as a reader would, without regard to capitals or the spaces around it.
// Where two have the one name, the one that starts first is the one meant.
pub(super) async fn tournament_said(
    mediator: &Mediator,
    extensions: &Extensions,
    typed: &Typed,
) -> Result<Option<TournamentOfWebsite>, Failed> {
    let name = typed
        .get("tournamentName")
        .map_or_default(|name| name.trim().to_lowercase());
    if name.is_empty() {
        return Ok(None);
    }
    let found = tournaments_in(
        mediator,
        extensions,
        typed.get("year").map(String::as_str),
        typed.get("sport").map(String::as_str),
    )
    .await?;
    Ok(found
        .into_iter()
        .find(|each| each.name.trim().to_lowercase() == name))
}

// The keys of `account` that have not been revoked. A key revoked is not shown: it is as good as
// gone to its owner, who can do nothing more with it.
pub(super) async fn keys_of(
    mediator: &Mediator,
    account: &str,
) -> Result<Vec<ApiKeyShown>, Failed> {
    Ok(mediator
        .query(ApiKeysOfAccount {
            account: account.to_owned(),
        })
        .await
        .map_err(Failed)?
        .into_iter()
        .filter(|key| !key.revoked)
        .collect())
}
