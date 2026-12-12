//! A sport's page in a year, as `yearSport.ts` is for the TypeScript site: the twelve months of the
//! year, each closed, and the way to load one month's tournaments of the sport alone when it is
//! pressed, with the filter that narrows them to a country and a region of it, and the years there
//! are tournaments of the sport in as the secondary navigation, with this one marked among them
//! (yearSport.feature). It is a year's page with a sport of its own, so it is drawn by year.rs.
//!
//! The sport is the page's, named by its address, so the filter offers none to choose, and every
//! year leads to the sport's page in that year. An address whose sport is no sport, or one the
//! website does not offer, is not found: no tournament of the website could be at it.

use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::errors::not_there;
use crate::public::PublicPages;
use crate::public::year::{month_of, year_page};
use crate::site::website_of;

// The page, by its year and its sport, and a month's tournaments under it. None is held to being a
// year, a sport or a month by the route, so each says so itself.
const YEAR_SPORT_PATH: &str = "/{year}/{sport}";
const MONTH_PATH: &str = "/{year}/{sport}/months/{month}";

/// The router given, with the page and its months on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_year_sport_page(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let for_months = Arc::clone(pages);
    let pages = Arc::clone(pages);
    router
        .route(
            YEAR_SPORT_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<(String, String)>, PathRejection>,
                      request: Request| async move {
                    let (parts, _) = request.into_parts();
                    let sport = asked.ok().and_then(|Path((year, code))| {
                        sport_of(website_of(&parts.extensions), &code).map(|sport| (year, sport))
                    });
                    let Some((year, sport)) = sport else {
                        return Ok(not_there());
                    };
                    year_page(&pages, &mediator, &year, Some(sport), &parts).await
                },
            ),
        )
        .route(
            MONTH_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<(String, String, String)>, PathRejection>,
                      request: Request| async move {
                    let (parts, _) = request.into_parts();
                    let sport = asked.ok().and_then(|Path((year, code, month))| {
                        sport_of(website_of(&parts.extensions), &code)
                            .map(|sport| (year, sport, month))
                    });
                    let Some((year, sport, month)) = sport else {
                        return Ok(not_there());
                    };
                    month_of(&for_months, &mediator, &year, &month, Some(sport), &parts).await
                },
            ),
        )
}

// Exactly as a sport's code is written, as it is in a tournament's address, and one the website
// offers.
fn sport_of(website: Website, code: &str) -> Option<Sport> {
    sports_offered(website.site())
        .iter()
        .copied()
        .find(|sport| sport.code() == code)
}
