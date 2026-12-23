//! The id the site gave the world ranking player of a tournament's player, looked for by the name
//! the rankings know them by in the table of the tournament's sport, and again when the rankings'
//! players are kept (`postgres/world_ranking_players.feature`).

use std::collections::HashMap;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use sqlx::{AssertSqlSafe, PgConnection};

use crate::world_rankings::countries_of_lists::{country_named_in_list, country_of_letters};

// Statements here are built with `AssertSqlSafe`, since a table's name cannot be a bound value. That is
// safe because every name in one comes from the functions below, chosen by the sport's enum, and
// none from anything a caller or a reader typed.
// Written out rather than made from the sport, so that nothing a caller says is ever part of a
// statement. A sport not here has no rankings' players.
const fn rankings_of(sport: WorldRankingSport) -> (&'static str, &'static str) {
    match sport {
        WorldRankingSport::AssociationCroquet => {
            ("ac_world_ranking_players", "ac_world_ranking_id")
        }
        WorldRankingSport::GolfCroquet => ("gc_world_ranking_players", "gc_world_ranking_id"),
    }
}

/// A player of the rankings who has the name looked for, and where they are from.
#[derive(Debug, Clone)]
pub struct Known {
    /// The site's own id for them.
    pub id: String,
    /// The site's code for where they are from, where it is said.
    pub country: Option<String>,
}

// The site's code for the country a person typed, as a player represents it or a team is called
// it: its name, its two letters or its three, in any case. Nothing where it is not a country, as a
// club's name is not.
fn country_code_of(typed: &str) -> Option<String> {
    let letters = typed.trim();
    if letters.is_empty() {
        return None;
    }
    country_of_letters(letters)
        .or_else(|| country_named_in_list(letters))
        .map(|country| country.code().to_owned())
}

/// The id of the one of `known` the player is, or nothing where the rankings do not know them or
/// where nothing says which of several they are.
///
/// One player of the name is the player, whatever they represent. Where two or more have it they
/// are told apart by what the player represents, where that is a country one of them is from, and
/// failing that by the country the tournament is played in. A guess would give a player the games
/// of another, so where neither says which, there is no id.
///
/// # Panics
///
/// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
#[must_use]
pub fn id_among(
    known: &[Known],
    represents: &[String],
    tournament_country: Option<&str>,
) -> Option<String> {
    match known {
        [] => return None,
        [only] => return Some(only.id.clone()),
        _ => {}
    }
    let from_one_of = |countries: &[String]| {
        let from: Vec<&Known> = known
            .iter()
            .filter(|each| {
                each.country
                    .as_ref()
                    .is_some_and(|country| countries.contains(country))
            })
            .collect();
        match from.as_slice() {
            [only] => Some(only.id.clone()),
            _ => None,
        }
    };
    let represented: Vec<String> = represents
        .iter()
        .filter_map(|each| country_code_of(each))
        .collect();
    from_one_of(&represented)
        .or_else(|| tournament_country.and_then(|country| from_one_of(&[country.to_owned()])))
}

/// The rankings' players of the tournament's `sport` who have one of `names`, by the name they have:
/// what the ids of a tournament's players are looked for among (`ids_among`). Read for every name
/// the events of a tournament handed over together say, rather than for each player, since a read
/// sends the writes kept back before it, and a read for each player sent a tournament's players'
/// writes a few at a time (`read_models/rebuild.feature`). Nothing for a sport with no rankings'
/// players.
///
/// # Errors
///
/// The database's own failure.
pub async fn known_by_name(
    connection: &mut PgConnection,
    sport: Option<&str>,
    names: &[String],
) -> Result<HashMap<String, Vec<Known>>, Failure> {
    let Some(rankings) = sport.and_then(|code| code.parse::<WorldRankingSport>().ok()) else {
        return Ok(HashMap::new());
    };
    let (table, id) = rankings_of(rankings);
    let listed: Vec<(String, String, Option<String>)> = sqlx::query_as(AssertSqlSafe(format!(
        "select name, {id}, country from {table} where name = any($1)"
    )))
    .bind(names)
    .fetch_all(&mut *connection)
    .await?;
    let mut known: HashMap<String, Vec<Known>> = HashMap::new();
    for (name, id, country) in listed {
        known.entry(name).or_default().push(Known { id, country });
    }
    Ok(known)
}

/// The ids of the world ranking player a tournament's player is, in the columns of the two sports
/// in turn, association croquet's then golf croquet's: the one of the tournament's `sport` among
/// `known`, the rankings' players of that sport who have the name they are looked for by
/// (`id_among`), and none in the other. A sport with no rankings' players has neither.
///
/// # Panics
///
/// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
#[must_use]
pub fn ids_among(
    sport: Option<&str>,
    known: &[Known],
    represents: &[String],
    tournament_country: Option<&str>,
) -> (Option<String>, Option<String>) {
    let Some(rankings) = sport.and_then(|code| code.parse::<WorldRankingSport>().ok()) else {
        return (None, None);
    };
    let found = id_among(known, represents, tournament_country);
    match rankings {
        WorldRankingSport::AssociationCroquet => (found, None),
        WorldRankingSport::GolfCroquet => (None, found),
    }
}

// A tournament's player as looking for an id needs of them.
type Kept = (
    String,
    Option<String>,
    Vec<String>,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
);

// The two tables a tournament's players are kept in, as what looking for an id needs of each: for a
// player of a tournament what they represent, and for a player of a team what the team is called.
const SELECTED: &str = "
  select p.player_id as id, p.world_ranking_name as name,
         case when p.representing is null then array[]::text[]
              else array[p.representing] end as represents,
         t.country, t.sport,
         p.ac_world_ranking_id as ac, p.gc_world_ranking_id as gc
    from tournament_players p
    join tournaments t on t.tournament_id = p.tournament_id
   where ($1::text is null or t.sport = $1)
     and ($2::text is null or t.tournament_id = $2)
  union all
  select p.player_id, p.world_ranking_name, array[m.short_name, m.name],
         t.country, t.sport, p.ac_world_ranking_id, p.gc_world_ranking_id
    from tournament_team_players p
    join tournament_teams m on m.team_id = p.team_id
    join tournaments t on t.tournament_id = m.tournament_id
   where ($1::text is null or t.sport = $1)
     and ($2::text is null or t.tournament_id = $2)";

/// Looks for the id again of every player of the tournaments of `sport`, or of the tournament
/// `tournament` whichever sport it is, and keeps the ids that are not what they were. Done where
/// what the ids are looked for by has changed: the rankings' players, or the tournament's sport or
/// country, or what a team is called.
///
/// # Errors
///
/// The database's own failure.
///
/// # Panics
///
/// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
pub async fn look_for_ids_again(
    connection: &mut PgConnection,
    sport: Option<WorldRankingSport>,
    tournament: Option<&str>,
) -> Result<(), Failure> {
    let players: Vec<Kept> = sqlx::query_as(SELECTED)
        .bind(sport.map(WorldRankingSport::code))
        .bind(tournament)
        .fetch_all(&mut *connection)
        .await?;
    if players.is_empty() {
        return Ok(());
    }

    // The rankings' players are read once for the sport and not once for each player of it, since
    // a sport's whole tournaments are looked at at a time.
    let mut known: HashMap<String, HashMap<String, Vec<Known>>> = HashMap::new();
    for (.., played_sport, _, _) in &players {
        if known.contains_key(played_sport) {
            continue;
        }
        let mut by_name: HashMap<String, Vec<Known>> = HashMap::new();
        if let Ok(rankings) = played_sport.parse::<WorldRankingSport>() {
            let (table, id) = rankings_of(rankings);
            let listed: Vec<(String, String, Option<String>)> = sqlx::query_as(AssertSqlSafe(
                format!("select name, {id} as id, country from {table}"),
            ))
            .fetch_all(&mut *connection)
            .await?;
            for (name, id, country) in listed {
                by_name.entry(name).or_default().push(Known { id, country });
            }
        }
        known.insert(played_sport.clone(), by_name);
    }

    let mut ids = Vec::new();
    let mut acs = Vec::new();
    let mut gcs = Vec::new();
    for (id, name, represents, country, played_sport, was_ac, was_gc) in players {
        let found = name
            .as_ref()
            .and_then(|name| known.get(&played_sport)?.get(name))
            .and_then(|same| id_among(same, &represents, country.as_deref()));
        let (association, golf) = match played_sport.as_str() {
            "ac" => (found, None),
            "gc" => (None, found),
            _ => (None, None),
        };
        if was_ac != association || was_gc != golf {
            ids.push(id);
            acs.push(association);
            gcs.push(golf);
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    // A player's id is unique to its table, so the update of the one it is not in finds nothing.
    for table in ["tournament_players", "tournament_team_players"] {
        sqlx::query(AssertSqlSafe(format!(
            "update {table}
                set ac_world_ranking_id = given.ac, gc_world_ranking_id = given.gc
               from unnest($1::text[], $2::text[], $3::text[]) as given (id, ac, gc)
              where {table}.player_id = given.id"
        )))
        .bind(&ids)
        .bind(&acs)
        .bind(&gcs)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}
