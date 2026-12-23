//! The world and steps of the world rankings' players, in
//! `support/world_rankings/world_ranking_players.rs`: a tournament's players.

use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use cucumber::{given, then};
use world_ranking_tables::{identifier_of, table_of};

use super::{Players, sport_called, world_ranking_tables};

// A tournament of `sport` played in `country`, put straight into the tournaments' read model.
async fn a_tournament(connection: &mut sqlx::PgConnection, sport: &str, country: &str) -> String {
    let tournament = format!("tournament/{}", uuid::Uuid::new_v4());
    sqlx::query(
        "insert into tournaments
           (tournament_id, website, name, starts, finishes, address, country, sport, changed_at,
            created_at)
         values ($1, 'croquetscores.com', 'A Tournament', '2026-10-03', '2026-10-04',
                 'Somewhere', $2, $3, now(), now())",
    )
    .bind(&tournament)
    .bind(country)
    .bind(sport)
    .execute(connection)
    .await
    .expect("a tournament");
    tournament
}

/// Put straight into the tables the tournaments' read models keep them in, without the events that
/// would have made them, since what is kept of the rankings' players is what the scenario is about.
/// One tournament to a scenario, and one player of it.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not take the tournament or the
/// player.
#[given(
    regex = r#"^a player "([^"]*)"(?: representing "([^"]*)")? of a tournament of the sport "([^"]*)" played in "([^"]*)"$"#
)]
async fn a_player_of_a_tournament(
    world: &mut Players,
    name: String,
    representing: String,
    sport: String,
    country: String,
) {
    let mut connection = world.standing().await.database.connect().await;
    let tournament = a_tournament(&mut connection, &sport, &country).await;
    sqlx::query(
        "insert into tournament_players
           (player_id, tournament_id, name, world_ranking_name, representing)
         values ($1, $2, $3, $3, $4)",
    )
    .bind(format!("tournament-player/{}", uuid::Uuid::new_v4()))
    .bind(&tournament)
    .bind(&name)
    .bind((!representing.is_empty()).then_some(representing))
    .execute(&mut connection)
    .await
    .expect("a player");
}

/// A player of a team, put straight into the read models as `a_player_of_a_tournament` puts a
/// tournament's player: one tournament to a scenario, one team of it, and one player of that.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or does not take the tournament, the
/// team or the player.
#[given(
    regex = r#"^a player "([^"]*)" of a team of a tournament of the sport "([^"]*)" played in "([^"]*)"$"#
)]
async fn a_player_of_a_team(world: &mut Players, name: String, sport: String, country: String) {
    let mut connection = world.standing().await.database.connect().await;
    let tournament = a_tournament(&mut connection, &sport, &country).await;
    let team = format!("team/{}", uuid::Uuid::new_v4());
    sqlx::query(
        "insert into tournament_teams (team_id, tournament_id, name, short_name, position)
         values ($1, $2, 'A Team', 'AT', 10000)",
    )
    .bind(&team)
    .bind(&tournament)
    .execute(&mut connection)
    .await
    .expect("a team");
    sqlx::query(
        "insert into tournament_team_players
           (player_id, team_id, name, world_ranking_name, position)
         values ($1, $2, $3, $3, 10000)",
    )
    .bind(format!("team-player/{}", uuid::Uuid::new_v4()))
    .bind(&team)
    .bind(&name)
    .execute(&mut connection)
    .await
    .expect("a team player");
}

/// The id of the one tournament player or team player called `name`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or the tables cannot be read; and
/// where not exactly one is called `name`.
pub(super) async fn id_of_any_tournament_player(world: &mut Players, name: &str) -> String {
    let mut outside = world.standing().await.database.connect().await;
    let ids: Vec<String> = sqlx::query_scalar(
        "select player_id from tournament_players where name = $1
         union all
         select player_id from tournament_team_players where name = $1",
    )
    .bind(name)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(ids.len(), 1, "{name} was not kept once.");
    ids.into_iter().next().expect("one")
}

/// The ids the one tournament player is kept with, a column for each sport.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says;
/// where the table cannot be read; and where not exactly one tournament player is called `name`.
async fn ids_of_tournament_player(
    world: &mut Players,
    name: &str,
) -> (Option<String>, Option<String>) {
    let mut outside = world.standing().await.database.connect().await;
    let rows: Vec<(Option<String>, Option<String>)> = sqlx::query_as(
        "select ac_world_ranking_id, gc_world_ranking_id from tournament_players where name = $1",
    )
    .bind(name)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(rows.len(), 1, "{name} was not kept.");
    rows.into_iter().next().expect("one")
}

/// Checks the tournament player `name` is kept with the id of the player `number` of the sport
/// `said`, in that sport's column alone.
///
/// # Panics
///
/// Where there is no world ranking list for `said`; where the scenario's database cannot be made or
/// reached, or a table cannot be read; where the rankings know no player `number`; where not
/// exactly one tournament player is called `name`; or where they are kept with other ids.
#[then(
    regex = r#"^the tournament player "([^"]*)" is kept with the id of the (association|golf) croquet player (\d+)$"#
)]
async fn is_kept_with_the_id(world: &mut Players, name: String, said: String, number: i32) {
    let sport = sport_called(&said);
    let (table, identifier) = (table_of(sport), identifier_of(sport));
    let mut outside = world.standing().await.database.connect().await;
    let ids: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select {identifier} from {table} where world_ranking_id = $1"
    )))
    .bind(number)
    .fetch_all(&mut outside)
    .await
    .expect("a read");
    assert_eq!(ids.len(), 1, "The rankings know no player {number}.");
    // Only the sport's own column is filled in.
    let id = ids.into_iter().next();
    let expected = match sport {
        WorldRankingSport::AssociationCroquet => (id, None),
        WorldRankingSport::GolfCroquet => (None, id),
    };
    assert_eq!(ids_of_tournament_player(world, &name).await, expected);
}

/// Checks the tournament player `name` is kept with no world ranking id of either sport.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or the table cannot be read; where not
/// exactly one tournament player is called `name`; or where they are kept with an id.
#[then(regex = r#"^the tournament player "([^"]*)" is kept with no world ranking id$"#)]
async fn is_kept_with_no_id(world: &mut Players, name: String) {
    assert_eq!(ids_of_tournament_player(world, &name).await, (None, None));
}
