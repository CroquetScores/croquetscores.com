//! What the admin's player dialogs offer a manager as they type, and the flags they choose from
//! (`modal_dialogs/player/`): the world ranking players a name typed may be, each with their
//! country, what players already added represent, and every flag a player can fly.
//!
//! Each is answered to any reader signed in, since none says anything of a tournament: the world
//! rankings are published, and what players represent is shown on the public pages.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingMatching;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::WorldRankingPlayersMatching;
use croquetscores_domain::text::{by_name, by_name_in};
use croquetscores_domain::tournaments::value_objects::flags::Flags;

use super::{asked_once, flag_as_seen, listed_as, signed_in_or_refused};
use crate::api::v1::conditional::{object, or_null, text};
use crate::languages::page_words::speaking_of;
use crate::serving::assets::Assets;
use crate::serving::errors::{Failed, not_there};
use crate::writing::country_order::{CountryToChoose, in_country_groups};

/// The router given, with the routes that offer what a player dialog offers on it. A flag is
/// answered with where its image is among `assets`.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_offered(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    router
        .route(
            "/api/site/world-rankings/{sport}/players",
            get(world_ranking_players).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/representing",
            get(representing).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/flags",
            get(move |request: Request| async move { flags(&assets, &request) })
                .fallback(|| async { not_there() }),
        )
}

// The world ranking players of a sport a name typed may be, and whether the world rankings know
// it. Asked more than once, what was typed is a list rather than text, and is taken as nothing
// typed, as a field sent as anything but text is.
async fn world_ranking_players(
    State(mediator): State<Arc<Mediator>>,
    Path(sport): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    if let Err(refused) = signed_in_or_refused(request.extensions()) {
        return Ok(refused);
    }
    let matching = mediator
        .query(WorldRankingPlayersMatching {
            sport,
            typed: asked_once(request.uri().query(), "typed").unwrap_or_default(),
        })
        .await?;
    // The country is named here, in the reader's language, as a flag is, rather than in the
    // admin: the names of the countries are in the site's languages and nowhere else. A country
    // the site has no code for is kept as the rankings wrote it (`world_rankings/website.rs`), and
    // has no name in any language, so it is answered as it was written rather than not at all:
    // it still tells two players of one name apart.
    let speaking = speaking_of(request.extensions());
    let players: Vec<String> = matching
        .players
        .iter()
        .map(|player| {
            object(&[
                ("id", text(&player.id)),
                ("name", text(&player.name)),
                (
                    "country",
                    or_null(player.country.as_ref().map(|country| {
                        let key = format!("country.{country}");
                        if speaking.knows(&key) {
                            text(&speaking.say(&key, &HashMap::new()))
                        } else {
                            text(country)
                        }
                    })),
                ),
            ])
        })
        .collect();
    Ok(listed_as(&object(&[
        ("players", format!("[{}]", players.join(","))),
        ("known", matching.known.to_string()),
    ])))
}

// What players have been added representing that a text typed may be the start of.
async fn representing(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    if let Err(refused) = signed_in_or_refused(request.extensions()) {
        return Ok(refused);
    }
    let found = mediator
        .query(RepresentingMatching {
            typed: asked_once(request.uri().query(), "typed").unwrap_or_default(),
        })
        .await?;
    Ok(listed_as(&object(&[(
        "representing",
        texts(&found.representing),
    )])))
}

// Text, each written as JSON writes it, in a list.
fn texts(each: &[String]) -> String {
    let written: Vec<String> = each.iter().map(|one| text(one)).collect();
    format!("[{}]", written.join(","))
}

// A flag as the list of them holds it, kept with its code and name so that it can be put among
// the groups of countries.
struct FlagAsSeen {
    code: String,
    name: String,
    written: String,
}

impl CountryToChoose for FlagAsSeen {
    fn code(&self) -> &str {
        &self.code
    }

    fn name(&self) -> &str {
        &self.name
    }
}

// Every flag a player can fly, in the groups the countries are offered in (country_order.rs): a
// flag is the flag of a place, and a reader looks for one where they look for the place. The
// groups are kept apart so that whoever draws the list can draw the line between them.
fn flags(assets: &Assets, request: &Request) -> Response {
    if let Err(refused) = signed_in_or_refused(request.extensions()) {
        return refused;
    }
    let speaking = speaking_of(request.extensions());
    let every: Vec<FlagAsSeen> = Flags::there_are()
        .all()
        .into_iter()
        .filter_map(|flag| {
            let code = flag.name().to_owned();
            Some(FlagAsSeen {
                name: speaking.say(&format!("country.{code}"), &HashMap::new()),
                written: flag_as_seen(request.extensions(), assets, &code)?,
                code,
            })
        })
        .collect();
    // Every language the site offers is one ICU can order by; one it could not is ordered as
    // English is, rather than the list being refused for it.
    let groups = match by_name_in(speaking.language.tag) {
        Ok(in_order) => in_country_groups(every, in_order),
        Err(_) => in_country_groups(every, by_name),
    };
    let written: Vec<String> = groups
        .iter()
        .map(|group| {
            let flags: Vec<&str> = group.iter().map(|flag| flag.written.as_str()).collect();
            format!("[{}]", flags.join(","))
        })
        .collect();
    listed_as(&object(&[("groups", format!("[{}]", written.join(",")))]))
}
