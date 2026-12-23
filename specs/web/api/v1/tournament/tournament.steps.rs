//! The public API's answer for one tournament (`tournament.feature`), asked as an app asks, by its
//! id or by where its page is: plain requests, with the key as a bearer token when it has one.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::{tournament_id_of, within};
use crate::api_v1_api_of_apps::{
    answered, asked, bearer, remember_key_shown_by, said_as_text, scene_of, the_mark_it_gave,
    with_that_key,
};
use crate::support::asking::http::client;
use crate::support::running::control::session_for;
use crate::support::world::{MadeTournament, WebWorld};

fn tournament_called<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was made."))
}

fn last_tournament(world: &WebWorld) -> String {
    world
        .last_tournament
        .clone()
        .expect("No tournament was made last.")
}

// Where the API tells of a tournament, which is also where it is asked for.
fn href_of_tournament(world: &WebWorld, name: &str) -> String {
    let id = tournament_id_of(world, name);
    format!(
        "/api/v1/tournaments/{}",
        id.strip_prefix("tournament/").unwrap_or(&id)
    )
}

async fn read(world: &mut WebWorld, path: &str, headers: &[(String, String)]) {
    asked(world, path, headers).await;
}

#[given(expr = "the tournament {string} is read with that key")]
#[when(expr = "the tournament {string} is read with that key")]
async fn read_with_that_key(world: &mut WebWorld, name: String) {
    scene_of(world).earlier = None;
    let path = href_of_tournament(world, &name);
    let headers = with_that_key(world);
    read(world, &path, &headers).await;
}

#[when(expr = "the tournament {string} is read with no key")]
async fn read_with_no_key(world: &mut WebWorld, name: String) {
    let path = href_of_tournament(world, &name);
    read(world, &path, &[]).await;
}

#[when(expr = "the tournament {string} is read with the key {string}")]
async fn read_with_the_key(world: &mut WebWorld, name: String, key: String) {
    let path = href_of_tournament(world, &name);
    read(world, &path, &bearer(&key)).await;
}

#[when("a tournament there is not is read with that key")]
async fn a_tournament_there_is_not_is_read(world: &mut WebWorld) {
    let headers = with_that_key(world);
    read(world, "/api/v1/tournaments/not-a-tournament", &headers).await;
}

#[when(expr = "the tournament {string} is read again with that key and the mark it gave")]
async fn read_again_with_the_mark(world: &mut WebWorld, name: String) {
    let mark = the_mark_it_gave(world);
    let path = href_of_tournament(world, &name);
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    read(world, &path, &headers).await;
}

#[when(expr = "the tournament {string} is read again with that key and the date it gave")]
async fn read_again_with_the_date(world: &mut WebWorld, name: String) {
    let date = answered(world)
        .header("last-modified")
        .expect("The API gave no date.")
        .to_owned();
    let path = href_of_tournament(world, &name);
    let mut headers = with_that_key(world);
    headers.push(("if-modified-since".to_owned(), date));
    read(world, &path, &headers).await;
}

// Where the API finds the tournament whose page is at `address`, written as "2026/ac/spring-open".
fn at_address(address: &str) -> String {
    format!("/api/v1/tournaments/at/{address}")
}

#[given(expr = "the tournament at {string} is read with that key")]
#[when(expr = "the tournament at {string} is read with that key")]
async fn read_at_with_that_key(world: &mut WebWorld, address: String) {
    scene_of(world).earlier = None;
    let headers = with_that_key(world);
    read(world, &at_address(&address), &headers).await;
}

#[when(expr = "the tournament at {string} is read with no key")]
async fn read_at_with_no_key(world: &mut WebWorld, address: String) {
    read(world, &at_address(&address), &[]).await;
}

#[when(expr = "the tournament at {string} is read with the key {string}")]
async fn read_at_with_the_key(world: &mut WebWorld, address: String, key: String) {
    read(world, &at_address(&address), &bearer(&key)).await;
}

#[when(expr = "the tournament at {string} is read again with that key and the mark it gave")]
async fn read_at_again_with_the_mark(world: &mut WebWorld, address: String) {
    let mark = the_mark_it_gave(world);
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    read(world, &at_address(&address), &headers).await;
}

/// Makes a key for the tournament the scenario calls `name` alone, as `address` makes one on the
/// page that makes them: by the year, the sport and the name of the tournament it is for, one that
/// may write there as well as read where `write` says so. `writer.steps.rs` makes the one that may
/// write.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`, or the site will not make the key.
pub async fn make_key_limited_to(world: &mut WebWorld, address: &str, name: &str, write: bool) {
    let kept = tournament_called(world, name);
    let year: String = kept.address.chars().take(4).collect();
    let sport = said_as_text(kept.request.get("sport"));
    let session = session_for(address).await;
    let mut form = vec![("label", "An app")];
    if write {
        form.push(("write", "on"));
    }
    form.extend([
        ("limit", "one"),
        ("year", &year),
        ("sport", &sport),
        ("tournamentName", name),
    ]);
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(form)
        .finish();
    let answer = client()
        .post(format!("{}/account/api-keys/new", world.base_url))
        .header("cookie", format!("session={session}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("the page that makes keys answered");
    assert_eq!(
        answer.status().as_u16(),
        200,
        "The site would not make the key."
    );
    let page = answer.text().await.unwrap_or_default();
    remember_key_shown_by(world, &page);
}

// A key made for one tournament, as its owner makes one: by the year, the sport and the name of the
// tournament it is for.
#[given(expr = "{string} has made a key limited to the tournament {string}")]
async fn has_made_a_key_limited_to_the_tournament(
    world: &mut WebWorld,
    address: String,
    name: String,
) {
    make_key_limited_to(world, &address, &name, false).await;
}

fn tournament_read(world: &WebWorld) -> &Value {
    &answered(world).body
}

fn listed<'a>(world: &'a WebWorld, field: &str) -> &'a Vec<Value> {
    tournament_read(world)
        .get(field)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("The API listed no {field}: {}", tournament_read(world)))
}

fn named_in<'a>(world: &'a WebWorld, field: &str, name: &str) -> &'a Value {
    listed(world, field)
        .iter()
        .find(|each| each.get("name") == Some(&json!(name)))
        .unwrap_or_else(|| panic!("{name} was not listed."))
}

#[then("the tournament read says its id")]
async fn the_tournament_read_says_its_id(world: &mut WebWorld) {
    let id = tournament_id_of(world, &last_tournament(world));
    assert_eq!(tournament_read(world).get("id"), Some(&json!(id)));
}

// A step for each field.
#[then(
    regex = r#"^the tournament read says (its name is|it starts on|it finishes on|its country is|its region is|its sport is|it last changed at) "([^"]*)"$"#
)]
async fn the_tournament_read_says_of_itself(world: &mut WebWorld, said: String, value: String) {
    let field = match said.as_str() {
        "its name is" => "name",
        "it starts on" => "starts",
        "it finishes on" => "finishes",
        "its country is" => "country",
        "its region is" => "region",
        "its sport is" => "sport",
        "it last changed at" => "changedAt",
        other => panic!("{other} is not something the tournament read says."),
    };
    assert_eq!(tournament_read(world).get(field), Some(&json!(value)));
}

#[then(expr = "the tournament read says its games are usually played to {int} hoops")]
async fn the_tournament_read_says_its_usual_maximum_hoops(world: &mut WebWorld, hoops: u32) {
    // A number, and not the number written as text.
    assert_eq!(
        tournament_read(world).get("usualMaximumHoops"),
        Some(&json!(hoops))
    );
}

#[then("the tournament read says it counts towards the world rankings")]
async fn the_tournament_read_says_it_counts(world: &mut WebWorld) {
    assert_eq!(
        tournament_read(world).get("countsTowardsWorldRankings"),
        Some(&json!(true))
    );
}

#[then("the tournament read says it does not count towards the world rankings")]
async fn the_tournament_read_says_it_does_not_count(world: &mut WebWorld) {
    // Said as false, and not left out.
    assert_eq!(
        tournament_read(world).get("countsTowardsWorldRankings"),
        Some(&json!(false))
    );
}

#[then("the tournament read says where it is found")]
async fn the_tournament_read_says_where_it_is_found(world: &mut WebWorld) {
    let address = &world
        .tournaments
        .get(&last_tournament(world))
        .expect("No tournament was made.")
        .address;
    assert_eq!(
        tournament_read(world).get("uri"),
        Some(&json!(format!("/{address}")))
    );
}

fn competition_made(world: &WebWorld, name: &str) -> String {
    world
        .competitions
        .get(&within(&last_tournament(world), name))
        .cloned()
        .unwrap_or_else(|| panic!("No competition called {name} was made."))
}

#[then(expr = "the tournament read lists the competition {string} with its id")]
async fn lists_the_competition_with_its_id(world: &mut WebWorld, name: String) {
    let id = competition_made(world, &name);
    assert_eq!(
        named_in(world, "competitions", &name).get("id"),
        Some(&json!(id))
    );
}

#[then(expr = "the competition {string} says its kind is {string}")]
async fn the_competition_says_its_kind_is(world: &mut WebWorld, name: String, kind: String) {
    assert_eq!(
        named_in(world, "competitions", &name).get("kind"),
        Some(&json!(kind))
    );
}

#[then(expr = "the competition {string} says its uri is {string}")]
async fn the_competition_says_its_uri_is(world: &mut WebWorld, name: String, uri: String) {
    assert_eq!(
        named_in(world, "competitions", &name).get("uri"),
        Some(&json!(uri))
    );
}

#[then(expr = "the competition {string} says its href is its own address in the API")]
async fn the_competition_says_its_href(world: &mut WebWorld, name: String) {
    let id = competition_made(world, &name);
    let href = format!(
        "{}/competitions/{}",
        href_of_tournament(world, &last_tournament(world)),
        id.strip_prefix("competition/").unwrap_or(&id)
    );
    assert_eq!(
        named_in(world, "competitions", &name).get("href"),
        Some(&json!(href))
    );
}

#[then("the tournament read says its href is its own address in the API")]
async fn the_tournament_read_says_its_href(world: &mut WebWorld) {
    let href = href_of_tournament(world, &last_tournament(world));
    assert_eq!(tournament_read(world).get("href"), Some(&json!(href)));
}

#[then(expr = "the tournament read lists one competition whose uri is under {string}")]
async fn lists_one_competition_under(world: &mut WebWorld, start: String) {
    let competitions = listed(world, "competitions");
    assert_eq!(competitions.len(), 1);
    let uri = said_as_text(competitions[0].get("uri"));
    assert!(uri.starts_with(&start), "{uri}");
}

#[then(expr = "the competition {string} says it last changed at {string}")]
async fn the_competition_says_it_last_changed_at(
    world: &mut WebWorld,
    name: String,
    moment: String,
) {
    assert_eq!(
        named_in(world, "competitions", &name).get("changedAt"),
        Some(&json!(moment))
    );
}

#[then(expr = "the tournament read lists one competition of the kind {string}")]
async fn lists_one_competition_of_the_kind(world: &mut WebWorld, kind: String) {
    let competitions = listed(world, "competitions");
    assert_eq!(competitions.len(), 1);
    assert_eq!(competitions[0].get("kind"), Some(&json!(kind)));
}

fn says_a_mark(world: &WebWorld, field: &str, name: &str) {
    let mark = said_as_text(named_in(world, field, name).get("etag"));
    assert!(
        regex::Regex::new(r#"^"[^"]+"$"#)
            .expect("the pattern")
            .is_match(&mark),
        "{mark}"
    );
}

#[then(expr = "the competition {string} says a mark of itself")]
async fn the_competition_says_a_mark(world: &mut WebWorld, name: String) {
    says_a_mark(world, "competitions", &name);
}

#[then(expr = "the team {string} says a mark of itself")]
async fn the_team_says_a_mark(world: &mut WebWorld, name: String) {
    says_a_mark(world, "teams", &name);
}

#[then(expr = "the player {string} says a mark of themselves")]
async fn the_player_says_a_mark(world: &mut WebWorld, name: String) {
    says_a_mark(world, "players", &name);
}

#[then("the tournament read lists no competitions")]
async fn lists_no_competitions(world: &mut WebWorld) {
    assert_eq!(listed(world, "competitions"), &Vec::<Value>::new());
}

#[then(expr = "the tournament read lists the player {string} with their id")]
async fn lists_the_player_with_their_id(world: &mut WebWorld, name: String) {
    let id = world
        .players
        .get(&within(&last_tournament(world), &name))
        .cloned()
        .unwrap_or_else(|| panic!("No player called {name} was added."));
    assert_eq!(
        named_in(world, "players", &name).get("id"),
        Some(&json!(id))
    );
}

#[then("the tournament read lists no players")]
async fn lists_no_players(world: &mut WebWorld) {
    assert_eq!(listed(world, "players"), &Vec::<Value>::new());
}

#[then(expr = "the player {string} says their world ranking name is {string}")]
async fn the_player_says_their_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    said: String,
) {
    assert_eq!(
        named_in(world, "players", &name).get("worldRankingName"),
        Some(&json!(said))
    );
}

#[then(expr = "the player {string} says their handicap is the number {float}")]
async fn the_player_says_their_handicap_is(world: &mut WebWorld, name: String, said: f64) {
    // Strictly: "5" as a string is not the number 5. And exactly, as JavaScript's strict equality
    // compares two numbers.
    let handicap = named_in(world, "players", &name).get("handicap");
    #[expect(
        clippy::float_cmp,
        reason = "the handicap is to be the number said exactly, as JavaScript's strict equality \
                  compares two numbers"
    )]
    let is_it = handicap
        .and_then(Value::as_f64)
        .is_some_and(|number| number == said);
    assert!(is_it, "{handicap:?} is not the number {said}.");
}

#[then(expr = "the player {string} says they have no handicap")]
async fn the_player_says_they_have_no_handicap(world: &mut WebWorld, name: String) {
    // Said as null, and not left out.
    assert_eq!(
        named_in(world, "players", &name).get("handicap"),
        Some(&Value::Null)
    );
}

#[then(expr = "the player {string} says they represent {string}")]
async fn the_player_says_they_represent(world: &mut WebWorld, name: String, said: String) {
    assert_eq!(
        named_in(world, "players", &name).get("representing"),
        Some(&json!(said))
    );
}

#[then(expr = "the tournament read lists the team {string} with the player {string}")]
async fn lists_the_team_with_the_player(world: &mut WebWorld, team: String, player: String) {
    let players = named_in(world, "teams", &team)
        .get("players")
        .and_then(Value::as_array)
        .expect("The team listed no players.");
    assert!(
        players
            .iter()
            .any(|each| each.get("name") == Some(&json!(player))),
        "{player} was not in {team}."
    );
}
