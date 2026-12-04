// The steps of what a search finds, over the world of the tournaments the read models hold, in
// support/held_tournaments.rs, beside the steps of what is in a tournament, in
// support/kept_contents.rs, whose players these are: players of a team added and changed by events
// made as the tournament would make them, a competition renamed and archived under another name,
// and the search's tables of players and of names read back. Included by the steps of
// search_by_website.feature.
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use cucumber::{given, when};
use serde_json::{Value, json};

use crate::held_tournaments::HeldTournaments;

// Whoever manages, where nothing turns on it.
const MANAGER: &str = "account/123e4567-e89b-42d3-a456-426614174000";

// Every change is made at the same moment, unless a scenario says when.
const AT: &str = "2026-09-26T10:00:00.000Z";

impl HeldTournaments {
    // An event of the team player `called`, at `at`, saying who they are and their team's, and
    // `more`.
    async fn team_player_event(&mut self, called: &str, name: &str, at: &str, more: &Value) {
        let (_, tournament, now) = self.the_player_made(called);
        let mut said = json!({
            "createdBy": MANAGER,
            "occurredAt": at,
            "teamId": now["teamId"],
            "playerId": now["playerId"],
        });
        for (field, value) in more.as_object().expect("fields") {
            said[field] = value.clone();
        }
        let tournament = tournament.clone();
        self.append_to(&tournament, name, &said).await;
    }
}

#[given(expr = "the search read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_search = true;
    world.standing().await;
}

// Players of a team -------------------------------------------------------------------------------

// Of a team of their own, since which team is nothing a search keeps.
#[given(expr = "the team player {string} is added to {string}")]
async fn team_player_added(world: &mut HeldTournaments, called: String, tournament: String) {
    let player = json!({
        "teamId": format!("team/{}", uuid::Uuid::new_v4()),
        "playerId": TeamPlayerId::mint().value(),
        "name": called,
    });
    let mut said = player.clone();
    said["createdBy"] = json!(MANAGER);
    said["occurredAt"] = json!(AT);
    said["slug"] = json!(Slug::from_name(&called).expect("a slug").as_str());
    said["order"] = json!(1);
    world
        .players_made
        .push((called, tournament.clone(), player));
    world
        .append_to(&tournament, "tournament-team-player-added", &said)
        .await;
}

#[given(expr = "the team player {string} is renamed {string}")]
async fn team_player_renamed(world: &mut HeldTournaments, called: String, renamed: String) {
    let name = json!({ "name": renamed });
    world
        .team_player_event(&called, "tournament-team-player-updated", AT, &name)
        .await;
    // Called by their new name from here on.
    let made = world.the_player_made(&called);
    made.0.clone_from(&renamed);
    made.2["name"] = json!(renamed);
}

#[given(expr = "the team player {string} is archived at {string}")]
async fn team_player_archived_at(world: &mut HeldTournaments, called: String, at: String) {
    let order = json!({ "order": 1 });
    world
        .team_player_event(&called, "tournament-team-player-archived", &at, &order)
        .await;
}

#[given(expr = "the team player {string} is restored at {string}")]
async fn team_player_restored_at(world: &mut HeldTournaments, called: String, at: String) {
    world
        .team_player_event(&called, "tournament-team-player-restored", &at, &json!({}))
        .await;
}

// Written straight into the table, as a row a fault left there would be.
#[given(expr = "a player is kept for a search that no event says")]
async fn a_player_no_event_says(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    sqlx::query(
        "insert into search_by_website_players (player_id, folded_name, person, changed_at)
         values ($1, 'nobody said', 'nobody-said', now())",
    )
    .bind(format!("tournament-player/{}", uuid::Uuid::new_v4()))
    .execute(&standing.database.pool())
    .await
    .expect("kept");
}

// Competitions -----------------------------------------------------------------------------------

// Each of the kinds a search keeps, as the competitions of support/held_tournaments.rs are added.
#[given(regex = r#"^"(.*)" has a (block|knockout|swiss) "(.*)"$"#)]
async fn has_a_competition(
    world: &mut HeldTournaments,
    called: String,
    kind: String,
    name: String,
) {
    world.competition_added(&called, &name, &kind, true).await;
}

// Said again whole, with its new name, by the update of its own kind.
#[given(expr = "the competition {string} of {string} is renamed {string} at {string}")]
async fn competition_renamed_at(
    world: &mut HeldTournaments,
    name: String,
    called: String,
    renamed: String,
    at: String,
) {
    world
        .competition_updated(&called, &name, &at, |now| now["name"] = json!(renamed))
        .await;
}

#[given(expr = "{string} has its competition {string} archived as {string}")]
async fn competition_archived_as(
    world: &mut HeldTournaments,
    called: String,
    name: String,
    renamed: String,
) {
    world
        .competition_archived(&called, &name, Some(&renamed))
        .await;
}

// Written straight into the table, as a row a fault left there would be.
#[given(regex = r"^a (tournament|competition) is kept for a search that no event says$")]
async fn name_no_event_says(world: &mut HeldTournaments, kind: String) {
    let standing = world.standing().await;
    let (table, id) = if kind == "tournament" {
        ("search_by_website_tournament_names", "tournament_id")
    } else {
        ("search_by_website_competitions", "competition_id")
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into {table} ({id}, folded_name, changed_at)
         values ($1, 'nobody said', now())"
    )))
    .bind(format!("nobody/{}", uuid::Uuid::new_v4()))
    .execute(&standing.database.pool())
    .await
    .expect("kept");
}

// What is held ------------------------------------------------------------------------------------

// Every row of the table, each by the name the scenario calls its player, so that a row no player
// of the scenario's has is counted too.
#[when(expr = "the players a search finds are read back")]
async fn read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
        "select player_id, folded_name, person,
                round(extract(epoch from changed_at) * 1000)::bigint
           from search_by_website_players",
    )
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
    world.players_held = rows
        .into_iter()
        .map(|(id, folded, person, changed)| {
            let called = world
                .players_made
                .iter()
                .find(|(_, _, made)| made["playerId"] == id)
                .map_or_else(|| id.clone(), |(called, _, _)| called.clone());
            json!({
                "name": called,
                "foldedName": folded,
                "person": person,
                "changedAt": changed,
            })
        })
        .collect();
}

#[cucumber::then(expr = "the player {string} is held as found by {string}")]
fn held_as_found_by(world: &mut HeldTournaments, name: String, folded: String) {
    assert_eq!(world.held_player(&name)["foldedName"], folded);
}

#[cucumber::then(expr = "the player {string} is held as the person {string}")]
fn held_as_the_person(world: &mut HeldTournaments, name: String, person: String) {
    assert_eq!(world.held_player(&name)["person"], person);
}

// The names -------------------------------------------------------------------------------------

#[when(expr = "the names a search finds are read back")]
async fn names_read_back(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    world.search_names_held = sqlx::query_as(
        "select 'tournament', folded_name, round(extract(epoch from changed_at) * 1000)::bigint
           from search_by_website_tournament_names
          union all
         select 'competition', folded_name, round(extract(epoch from changed_at) * 1000)::bigint
           from search_by_website_competitions",
    )
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
}

impl HeldTournaments {
    // When the name `folded` of a `kind` last changed, as it was read back, or nothing where no
    // such name is held.
    fn name_held(&self, kind: &str, folded: &str) -> Option<i64> {
        self.search_names_held
            .iter()
            .find(|(each, name, _)| each == kind && name == folded)
            .map(|(_, _, changed)| *changed)
    }
}

#[cucumber::then(regex = r#"^a (tournament|competition) is held as found by "(.*)"$"#)]
fn a_name_is_held(world: &mut HeldTournaments, kind: String, folded: String) {
    assert!(
        world.name_held(&kind, &folded).is_some(),
        "{:?}",
        world.search_names_held
    );
}

#[cucumber::then(regex = r#"^no (tournament|competition) is held as found by "(.*)"$"#)]
fn no_name_is_held(world: &mut HeldTournaments, kind: String, folded: String) {
    assert!(
        world.name_held(&kind, &folded).is_none(),
        "{:?}",
        world.search_names_held
    );
}

#[cucumber::then(regex = r"^(\d+) (tournament|competition)s? (?:is|are) held to be found$")]
fn so_many_names_held(world: &mut HeldTournaments, count: usize, kind: String) {
    let held = world
        .search_names_held
        .iter()
        .filter(|(each, _, _)| *each == kind)
        .count();
    assert_eq!(held, count, "{:?}", world.search_names_held);
}

#[cucumber::then(
    regex = r#"^the (tournament|competition) found by "(.*)" is held as last changed at "(.*)"$"#
)]
fn name_last_changed_at(world: &mut HeldTournaments, kind: String, folded: String, at: String) {
    let at = croquetscores_domain::read_only_date::ReadOnlyDate::from_iso_string(&at)
        .expect("a moment")
        .to_millis();
    assert_eq!(world.name_held(&kind, &folded), Some(at));
}

#[cucumber::then(
    regex = r#"^the (tournament|competition) found by "(.*)" is held as last changed no later than now$"#
)]
async fn name_last_changed_by_now(world: &mut HeldTournaments, kind: String, folded: String) {
    let held = world.name_held(&kind, &folded).expect("held");
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&standing.database.pool())
        .await
        .expect("now");
    assert!(held <= now, "{held} is later than now.");
}
