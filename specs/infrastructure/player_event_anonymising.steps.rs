//! The steps of `player_event_anonymising.feature`, carried out against the Postgres event store,
//! on a database of the scenario's own, rewriting a player's events as the site's store does. Each
//! event is written as the site would write it down and appended through that store, so that what
//! is kept is what the site would keep; nothing is projected but by a rebuild of the read models,
//! so that what a read model holds is what the rewritten events make. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_domain::events::{Event, Kind};
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::player_event_anonymising::{PlayerEventAnonymising, REWRITTEN};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::rebuild_read_models::{
    ReadModelsRebuild, RebuildProgress, Rebuilding, StreamsAndEvents,
};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use database::ScenarioDatabase;
use serde_json::{Value, json};

/// The moment every event happened at.
const AT: &str = "2026-10-13T10:00:00.000Z";
/// Who did whatever a scenario says was done.
const BY: &str = "account/00000000-0000-4000-8000-000000000001";
/// The key email addresses are hashed with by the rebuild, which is any key at all here.
const KEY: &str = "a key for the scenarios";

/// Every kind of tournament event that holds no player's name: none of these is rewritten. A new
/// kind goes here, or with its fields in `REWRITTEN` in `player_event_anonymising.rs` if it holds a
/// player's name, slug or world ranking name. One that holds what a person wrote, a commentary's
/// comment or a manager note, is here, since it holds no name kept as one.
const HOLDING_NO_PLAYER_NAME: &[&str] = &[
    "tournament-created",
    "tournament-updated",
    "tournament-archived",
    "tournament-restored",
    "tournament-player-archived",
    "tournament-player-moved",
    "tournament-players-spaced-out",
    "tournament-player-restored",
    "tournament-block-added",
    "tournament-block-updated",
    "tournament-knockout-added",
    "tournament-knockout-updated",
    "tournament-swiss-added",
    "tournament-swiss-updated",
    "tournament-competition-made-block",
    "tournament-competition-made-knockout",
    "tournament-competition-made-swiss",
    "tournament-manager-added",
    "tournament-manager-removed",
    "tournament-scorer-added",
    "tournament-scorer-removed",
    "tournament-competition-archived",
    "tournament-competition-restored",
    "tournament-competition-moved",
    "tournament-competitions-spaced-out",
    "tournament-team-added",
    "tournament-team-updated",
    "tournament-team-archived",
    "tournament-team-restored",
    "tournament-team-moved",
    "tournament-teams-spaced-out",
    "tournament-team-player-archived",
    "tournament-team-player-restored",
    "tournament-team-player-moved",
    "tournament-team-players-spaced-out",
    "tournament-test-added",
    "tournament-test-updated",
    "competition-player-entered",
    "competition-player-moved",
    "competition-players-spaced-out",
    "competition-player-withdrawn",
    "competition-player-withdrawal-reversed",
    "competition-player-carry-forward-changed",
    "competition-player-removed",
    "competition-bye-moved",
    "competition-bye-removed",
    "competition-game-added",
    "competition-game-archived",
    "competition-game-moved",
    "competition-game-restored",
    "competition-game-withdrawn",
    "competition-game-withdrawal-reversed",
    "competition-game-corrected",
    "commentary-started",
    "commentary-title-changed",
    "commentary-comment-added",
    "commentary-comment-edited",
    "commentary-comment-deleted",
    "manager-note-added",
    "manager-note-edited",
    "manager-note-deleted",
    "tournament-player-anonymised",
    "tournament-team-player-anonymised",
];

/// A kind made up for the scenarios, which is only ever what a scenario says of it.
const A_KIND: &str = "tournament-example-happened";

/// A player the scenario kept: the stream of their tournament, their team where they are in one,
/// and their id.
#[derive(Debug, Clone)]
struct Player {
    tournament: String,
    team: Option<String>,
    id: String,
}

/// An event as it is kept: its stream, its version there, its kind and what it says.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    stream: String,
    version: i32,
    name: String,
    data: Value,
}

#[derive(Debug, Default, World)]
struct Anonymising {
    database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    /// How many events each stream holds, so that the next is appended after them.
    versions: HashMap<String, u64>,
    /// The tournaments made, by what they are called, the first made first.
    tournaments: Vec<(String, String)>,
    /// The teams made, by what they are called.
    teams: HashMap<String, String>,
    /// The players kept, by each name they have been called, the last kept last.
    players: Vec<(String, Player)>,
    /// The player last kept or anonymised.
    last_player: Option<Player>,
    /// The competition made, and the stream it is kept in.
    competition: Option<(String, String)>,
    /// What the next player is to have, beside their name.
    to_have: serde_json::Map<String, Value>,
    /// The events that added and last updated a player, where they are kept.
    added: Option<(String, i32)>,
    updated: Option<(String, i32)>,
    /// What the event that added the player said as it was kept.
    added_as_kept: Option<Value>,
    /// Events recorded but not yet kept, and the stream they are for.
    recorded: Vec<Event>,
    /// Every event, as it was noted.
    noted: Vec<Row>,
    /// Whether the transaction keeping the next anonymising is made to fail once it is kept.
    failing: bool,
    /// What keeping the last event was refused with.
    refusal: Option<String>,
    /// The names the players of a tournament read back are held by.
    held: Option<Vec<String>>,
    // The kinds of tournament event, as a scenario says them.
    known: Vec<String>,
    a_kind: Option<String>,
    rewritten: Vec<String>,
    holding_nothing: Vec<String>,
    not_accounted_for: Option<Vec<String>>,
    fields: Option<Vec<(String, String)>>,
}

fn stream_of(kind: &str) -> String {
    format!("{kind}/{}", uuid::Uuid::new_v4())
}

/// `said`, with who did it and when. What it says is not there is left out, as the site leaves out
/// what an event does not say.
///
/// # Panics
///
/// Where `said` is not a JSON object.
fn stamped(said: &Value) -> Value {
    let mut data = json!({ "createdBy": BY, "occurredAt": AT });
    data.as_object_mut().expect("an object").extend(
        said.as_object()
            .expect("an object")
            .iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(key, value)| (key.clone(), value.clone())),
    );
    data
}

/// The event `name` saying `said`, as the site reads one back.
///
/// # Panics
///
/// Where `said` is not what an event called `name` says.
fn event(name: &str, said: &Value) -> Event {
    Event::from_stored(name, &stamped(said))
        .unwrap_or_else(|refused| panic!("{name} is not an event: {refused:?}"))
}

fn slug_of(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// What it is the field of an event is called, as the scenarios say it.
///
/// # Panics
///
/// Where it is no field the scenarios speak of.
fn field_of(said: &str) -> &'static str {
    match said {
        "name" => "name",
        "slug" => "slug",
        "world ranking name" => "worldRankingName",
        "what the player represents" => "representing",
        "the player's handicap" => "handicap",
        "the player's flag" => "flag",
        "the player's place" => "order",
        "the player's id" => "playerId",
        other => panic!("No field is called {other}."),
    }
}

/// Fails the transaction it is returned from, once the anonymising is kept.
#[derive(Debug)]
struct Planted;

impl std::fmt::Display for Planted {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "The transaction was made to fail.")
    }
}

impl std::error::Error for Planted {}

/// Told nothing of how far a rebuild has got, since the scenarios ask only what it made.
struct Untold;

#[async_trait]
impl RebuildProgress for Untold {
    async fn counted(&mut self, _total: StreamsAndEvents) {}

    async fn done(&mut self, _completed: StreamsAndEvents) {}
}

impl Anonymising {
    /// The scenario's database, made the first time it is asked for, with a unit of work on it.
    ///
    /// # Panics
    ///
    /// Where the database cannot be made, as `ScenarioDatabase::create` says.
    async fn database(&mut self) -> &ScenarioDatabase {
        if self.database.is_none() {
            let database = ScenarioDatabase::create().await;
            self.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
            self.database = Some(database);
        }
        self.database.as_ref().expect("made")
    }

    async fn unit_of_work(&mut self) -> Arc<UnitOfWork> {
        self.database().await;
        Arc::clone(self.unit_of_work.as_ref().expect("made"))
    }

    /// The site's store, rewriting a player's events as they are anonymised.
    fn store(unit_of_work: &Arc<UnitOfWork>) -> PostgresEventStore<SiteEvents> {
        PostgresEventStore::sealed(
            Arc::clone(unit_of_work),
            SiteEvents,
            Arc::new(PlayerEventAnonymising::new(Arc::clone(unit_of_work))),
        )
    }

    /// Appends `events` to `stream` through the site's store, in a transaction, expecting the
    /// stream to hold `ahead` more events than it does, and keeps what it was refused with. Where
    /// the transaction is to fail, it fails once they are kept.
    ///
    /// # Panics
    ///
    /// Where it fails other than by a refusal or the failure planted.
    async fn append_ahead(&mut self, stream: &str, events: Vec<Event>, ahead: u64) {
        let unit_of_work = self.unit_of_work().await;
        let store = Self::store(&unit_of_work);
        let expected = self.versions.get(stream).copied().unwrap_or_default() + ahead;
        let failing = std::mem::take(&mut self.failing);
        let count = events.len() as u64;
        let outcome = unit_of_work
            .in_transaction(|| async {
                store.append_events(stream, expected, &events).await?;
                if failing {
                    return Err(Box::new(Planted) as Failure);
                }
                Ok(())
            })
            .await;
        self.refusal = None;
        match outcome {
            Ok(()) => *self.versions.entry(stream.to_owned()).or_default() += count,
            Err(failure) if failure.is::<Planted>() => {}
            Err(failure) => {
                let refused = failure
                    .downcast_ref::<Refused>()
                    .unwrap_or_else(|| panic!("It failed: {failure}"));
                self.refusal = Some(refused.code().to_owned());
            }
        }
    }

    async fn append(&mut self, stream: &str, events: Vec<Event>) {
        self.append_ahead(stream, events, 0).await;
    }

    /// Keeps `name` saying `said` in `stream`, and answers the version it was kept as.
    ///
    /// # Panics
    ///
    /// Where it is not kept.
    async fn keep(&mut self, stream: &str, name: &str, said: &Value) -> i32 {
        self.append(stream, vec![event(name, said)]).await;
        assert!(self.refusal.is_none(), "{:?}", self.refusal);
        i32::try_from(self.versions[stream]).expect("a version")
    }

    /// The tournament made as `name`.
    ///
    /// # Panics
    ///
    /// Where none was.
    fn tournament_called(&self, name: &str) -> String {
        self.tournaments
            .iter()
            .find(|(called, _)| called == name)
            .unwrap_or_else(|| panic!("No tournament called {name} was made."))
            .1
            .clone()
    }

    /// The first tournament made.
    fn the_tournament(&self) -> String {
        self.tournaments.first().expect("a tournament").1.clone()
    }

    /// The player kept as `name`.
    ///
    /// # Panics
    ///
    /// Where none was.
    fn player(&self, name: &str) -> Player {
        self.players
            .iter()
            .rev()
            .find(|(called, _)| called == name)
            .map_or_else(
                || panic!("No player called {name} was kept."),
                |(_, player)| player.clone(),
            )
    }

    /// Every event kept, stream by stream, each in order.
    async fn rows(&mut self) -> Vec<Row> {
        let pool = self.database().await.pool();
        let rows: Vec<(String, i32, String, Value)> = sqlx::query_as(
            "select stream_id, version, name, data from events order by stream_id, version",
        )
        .fetch_all(&pool)
        .await
        .expect("read");
        rows.into_iter()
            .map(|(stream, version, name, data)| Row {
                stream,
                version,
                name,
                data,
            })
            .collect()
    }

    /// What the event kept as `version` of `stream` says.
    async fn data_of(&mut self, (stream, version): (String, i32)) -> Value {
        self.rows()
            .await
            .into_iter()
            .find(|row| row.stream == stream && row.version == version)
            .unwrap_or_else(|| panic!("Nothing is kept as {version} of {stream}."))
            .data
    }

    /// Adds a player called `name` to `tournament` as `id`, with whatever they are to have.
    async fn add_player(&mut self, tournament: &str, name: &str, id: String) {
        let order = self.players.len() + 1;
        let mut said = json!({
            "playerId": id,
            "name": name,
            "slug": slug_of(name),
            "worldRankingName": null,
            "order": order,
        });
        said.as_object_mut()
            .expect("an object")
            .extend(std::mem::take(&mut self.to_have));
        let version = self
            .keep(tournament, "tournament-player-added", &said)
            .await;
        self.added = Some((tournament.to_owned(), version));
        self.added_as_kept = Some(self.data_of((tournament.to_owned(), version)).await);
        let player = Player {
            tournament: tournament.to_owned(),
            team: None,
            id,
        };
        self.players.push((name.to_owned(), player.clone()));
        self.last_player = Some(player);
    }

    /// Adds a player called `name` to the team `team` as `id`, with whatever they are to have.
    async fn add_team_player(&mut self, team: &str, name: &str, id: String) {
        let tournament = self.the_tournament();
        let team = self.teams[team].clone();
        let mut said = json!({
            "teamId": team,
            "playerId": id,
            "name": name,
            "slug": slug_of(name),
            "worldRankingName": null,
            "order": 1,
        });
        said.as_object_mut()
            .expect("an object")
            .extend(std::mem::take(&mut self.to_have));
        let version = self
            .keep(&tournament, "tournament-team-player-added", &said)
            .await;
        self.added = Some((tournament.clone(), version));
        self.added_as_kept = Some(self.data_of((tournament.clone(), version)).await);
        let player = Player {
            tournament,
            team: Some(team),
            id,
        };
        self.players.push((name.to_owned(), player.clone()));
        self.last_player = Some(player);
    }

    /// The event updating `player`, now called `name`, known to the world rankings as `ranked` and
    /// tied to the world ranking player `tied`.
    fn update_of(player: &Player, name: &str, ranked: Option<&str>, tied: Option<&str>) -> Event {
        match &player.team {
            Some(team) => event(
                "tournament-team-player-updated",
                &json!({
                    "teamId": team,
                    "playerId": player.id,
                    "name": name,
                    "worldRankingName": ranked,
                    "worldRankingPlayerId": tied,
                }),
            ),
            None => event(
                "tournament-player-updated",
                &json!({
                    "playerId": player.id,
                    "name": name,
                    "representing": null,
                    "handicap": null,
                    "flag": null,
                    "worldRankingName": ranked,
                    "worldRankingPlayerId": tied,
                }),
            ),
        }
    }

    /// Keeps `player`, called `name`, as updated to be called `called`, known to the world rankings
    /// as `ranked` and tied to the world ranking player `tied`.
    async fn update(&mut self, name: &str, called: &str, ranked: Option<&str>, tied: Option<&str>) {
        let player = self.player(name);
        let version = {
            self.append(
                &player.tournament.clone(),
                vec![Self::update_of(&player, called, ranked, tied)],
            )
            .await;
            assert!(self.refusal.is_none(), "{:?}", self.refusal);
            i32::try_from(self.versions[&player.tournament]).expect("a version")
        };
        self.updated = Some((player.tournament.clone(), version));
        self.players.push((called.to_owned(), player.clone()));
        self.last_player = Some(player);
    }

    /// The event recording that `player` was anonymised.
    fn anonymising_of(player: &Player) -> Event {
        match &player.team {
            Some(team) => event(
                "tournament-team-player-anonymised",
                &json!({ "teamId": team, "playerId": player.id }),
            ),
            None => event(
                "tournament-player-anonymised",
                &json!({ "playerId": player.id }),
            ),
        }
    }

    /// Keeps the anonymising of the player kept as `name`, `ahead` of what its stream holds.
    async fn anonymise(&mut self, name: &str, ahead: u64) {
        let player = self.player(name);
        let stream = player.tournament.clone();
        self.append_ahead(&stream, vec![Self::anonymising_of(&player)], ahead)
            .await;
        self.last_player = Some(player);
    }
}

// The scene --------------------------------------------------------------------------------------

#[given(expr = "an event store in Postgres")]
async fn a_store(world: &mut Anonymising) {
    world.database().await;
}

/// Keeps a tournament created as `name`.
///
/// # Panics
///
/// Where it is not kept.
#[given(regex = r#"^(?:a|another) tournament is kept as created as "([^"]*)"$"#)]
async fn a_tournament(world: &mut Anonymising, name: String) {
    let stream = stream_of("tournament");
    let address = format!("2026/ac/{}", slug_of(&name));
    world
        .keep(
            &stream,
            "tournament-created",
            &json!({
                "website": "croquetscores.com",
                "name": name,
                "starts": "2026-10-03T00:00:00.000Z",
                "finishes": "2026-10-04T00:00:00.000Z",
                "format": "Standard",
                "sport": "ac",
                "country": "au",
                "national": false,
                "international": false,
                "address": address,
            }),
        )
        .await;
    world.tournaments.push((name, stream));
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut Anonymising, ranked: String) {
    world
        .to_have
        .insert("worldRankingName".to_owned(), Value::String(ranked));
}

#[given(expr = "the player is to be tied to the world ranking player {string}")]
fn to_be_tied_to(world: &mut Anonymising, tied: String) {
    world
        .to_have
        .insert("worldRankingPlayerId".to_owned(), Value::String(tied));
}

#[given(expr = "the player is to represent {string}")]
fn to_represent(world: &mut Anonymising, representing: String) {
    world
        .to_have
        .insert("representing".to_owned(), Value::String(representing));
}

#[given(expr = "the player is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut Anonymising, handicap: String) {
    world
        .to_have
        .insert("handicap".to_owned(), Value::String(handicap));
}

#[given(expr = "the player is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut Anonymising, flag: String) {
    world.to_have.insert("flag".to_owned(), Value::String(flag));
}

#[given(expr = "the player {string} is kept as added to the tournament as {string}")]
async fn player_added_as(world: &mut Anonymising, name: String, id: String) {
    let tournament = world.the_tournament();
    world.add_player(&tournament, &name, id).await;
}

#[given(expr = "the player {string} is kept as added to the tournament")]
async fn player_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    world
        .add_player(&tournament, &name, stream_of("tournament-player"))
        .await;
}

#[given(expr = "the player {string} is kept as added to that tournament")]
async fn player_added_to_that(world: &mut Anonymising, name: String) {
    let tournament = world.tournaments.last().expect("a tournament").1.clone();
    world
        .add_player(&tournament, &name, stream_of("tournament-player"))
        .await;
}

#[given(expr = "the team {string} is kept as added to the tournament")]
async fn team_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    let team = stream_of("team");
    world
        .keep(
            &tournament,
            "tournament-team-added",
            &json!({
                "teamId": team,
                "name": name,
                "shortName": "AUS",
                "slug": slug_of(&name),
                "flag": null,
                "order": 1,
            }),
        )
        .await;
    world.teams.insert(name, team);
}

#[given(expr = "the player {string} is kept as added to the team {string} as {string}")]
async fn team_player_added_as(world: &mut Anonymising, name: String, team: String, id: String) {
    world.add_team_player(&team, &name, id).await;
}

#[given(expr = "the player {string} is kept as added to the team {string}")]
async fn team_player_added(world: &mut Anonymising, name: String, team: String) {
    world
        .add_team_player(&team, &name, stream_of("team-player"))
        .await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be called "([^"]*)"$"#
)]
async fn updated_to_be_called(world: &mut Anonymising, name: String, called: String) {
    world.update(&name, &called, None, None).await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be known in the world rankings as "([^"]*)"$"#
)]
async fn updated_to_be_known_as(world: &mut Anonymising, name: String, ranked: String) {
    world.update(&name, &name, Some(&ranked), None).await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be tied to the world ranking player "([^"]*)"$"#
)]
async fn updated_to_be_tied_to(world: &mut Anonymising, name: String, tied: String) {
    world.update(&name, &name, None, Some(&tied)).await;
}

#[given(expr = "the block {string} is kept as added to the tournament")]
async fn block_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    let competition = stream_of("competition");
    world
        .keep(
            &tournament,
            "tournament-block-added",
            &json!({
                "competitionId": competition,
                "name": name,
                "slug": slug_of(&name),
                "order": 1,
                "bestOf": 1,
                "rounds": 1,
                "handicap": false,
                "drawsAllowed": false,
                "worldRankings": true,
                "tieBreak": "other",
                "maximumHoops": 26,
                "advantage": false,
            }),
        )
        .await;
    world.competition = Some((name, competition));
}

#[given(expr = "the player {string} is kept as entered in {string}")]
async fn entered(world: &mut Anonymising, name: String, block: String) {
    let player = world.player(&name);
    let (called, competition) = world.competition.clone().expect("a competition");
    assert_eq!(called, block);
    world
        .keep(
            &competition,
            "competition-player-entered",
            &json!({
                "playerId": stream_of("competition-player"),
                "tournamentPlayerId": player.id,
                "order": 1,
            }),
        )
        .await;
}

#[given(expr = "the game of {string} beating {string} {int} to {int} is kept in {string}")]
async fn game_kept(
    world: &mut Anonymising,
    winner: String,
    loser: String,
    winner_score: u32,
    loser_score: u32,
    block: String,
) {
    let winner = world.player(&winner);
    let loser = world.player(&loser);
    let (called, competition) = world.competition.clone().expect("a competition");
    assert_eq!(called, block);
    world
        .keep(
            &competition,
            "competition-game-added",
            &json!({
                "gameId": stream_of("game"),
                "winnerId": winner.id,
                "winnerScore": winner_score.to_string(),
                "loserId": loser.id,
                "loserScore": loser_score.to_string(),
                "winnerMarked": false,
            }),
        )
        .await;
}

#[given(expr = "every event is noted")]
async fn noted(world: &mut Anonymising) {
    world.noted = world.rows().await;
}

#[given(expr = "the transaction keeping the anonymising fails once it is kept")]
fn fails_once_kept(world: &mut Anonymising) {
    world.failing = true;
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is updated to be called {string}, not yet kept")]
fn updated_not_kept(world: &mut Anonymising, name: String, called: String) {
    let player = world.player(&name);
    world
        .recorded
        .push(Anonymising::update_of(&player, &called, None, None));
    world.last_player = Some(player);
}

#[given(expr = "the player is anonymised, not yet kept")]
fn anonymised_not_kept(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    world.recorded.push(Anonymising::anonymising_of(&player));
}

// Anonymising ------------------------------------------------------------------------------------

#[given(regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as anonymised$"#)]
async fn was_kept_as_anonymised(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 0).await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
}

#[when(regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as anonymised$"#)]
async fn kept_as_anonymised(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 0).await;
}

#[when(expr = "the player {string} of {string} is kept as anonymised")]
async fn kept_as_anonymised_in(world: &mut Anonymising, name: String, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let player = world
        .players
        .iter()
        .find(|(called, player)| *called == name && player.tournament == stream)
        .map_or_else(
            || panic!("{tournament} has no player called {name}."),
            |(_, player)| player.clone(),
        );
    world
        .append(&stream, vec![Anonymising::anonymising_of(&player)])
        .await;
    world.last_player = Some(player);
}

/// Keeps the anonymising of the last player anonymised again, as the tournament would not, since
/// it records nothing for a player anonymised already.
#[when(expr = "the anonymising of the player is kept again, going around the tournament")]
async fn kept_again(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    world
        .append(
            &player.tournament.clone(),
            vec![Anonymising::anonymising_of(&player)],
        )
        .await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
}

#[when(expr = "the player {string} is anonymised expecting the stream to have been added to")]
async fn anonymised_expecting_more(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 1).await;
}

#[when(expr = "what the tournament recorded is kept")]
async fn recorded_kept(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    let recorded = std::mem::take(&mut world.recorded);
    world.append(&player.tournament, recorded).await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
    let version = i32::try_from(world.versions[&player.tournament]).expect("a version");
    world.updated = Some((player.tournament, version - 1));
}

#[when(expr = "the read models are rebuilt")]
async fn rebuilt(world: &mut Anonymising) {
    let unit_of_work = world.unit_of_work().await;
    let rebuild = ReadModelsRebuild::new(
        Arc::clone(&unit_of_work),
        Anonymising::store(&unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(KEY)),
        KEY,
    );
    rebuild.rebuild(&mut Untold).await.expect("rebuilt");
}

#[when(expr = "the players of {string} are read back")]
async fn players_read_back(world: &mut Anonymising, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let pool = world.database().await.pool();
    world.held = Some(
        sqlx::query_scalar("select name from tournament_players where tournament_id = $1")
            .bind(stream)
            .fetch_all(&pool)
            .await
            .expect("read"),
    );
}

// What is kept afterwards ------------------------------------------------------------------------

#[then(
    regex = r"^the event that (added|updated) the player holds the (name|slug|world ranking name) (.*)$"
)]
async fn holds(world: &mut Anonymising, which: String, field: String, value: String) {
    let at = if which == "added" {
        world.added.clone()
    } else {
        world.updated.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    assert_eq!(
        data[field_of(&field)].as_str(),
        Some(value.trim_matches('"')),
        "{data}"
    );
}

#[then(expr = "the event that added the player holds no world ranking name")]
async fn holds_no_world_ranking_name(world: &mut Anonymising) {
    let at = world.added.clone().expect("the event was kept");
    let data = world.data_of(at).await;
    assert!(data["worldRankingName"].is_null(), "{data}");
}

#[then(regex = r"^the event that (added|updated) the player holds no world ranking player$")]
async fn holds_no_world_ranking_player(world: &mut Anonymising, which: String) {
    let at = if which == "added" {
        world.added.clone()
    } else {
        world.updated.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    // Left out, as a player tied to nobody's events leave it: one that is there and null is no
    // event the site can read back.
    assert!(data.get("worldRankingPlayerId").is_none(), "{data}");
}

#[then(regex = r"^the event that added the player still holds (.*) as it was kept$")]
async fn still_holds(world: &mut Anonymising, what: String) {
    let at = world.added.clone().expect("the event was kept");
    let data = world.data_of(at).await;
    let field = field_of(&what);
    let kept = world.added_as_kept.clone().expect("the event was kept");
    assert!(!kept[field].is_null(), "{field} was never kept");
    assert_eq!(data[field], kept[field]);
}

#[then(expr = "nothing kept of the tournament's events contains {string}")]
async fn nothing_contains(world: &mut Anonymising, words: String) {
    for row in world.rows().await {
        let data = row.data.to_string();
        assert!(!data.contains(&words), "{} holds it: {data}", row.name);
    }
}

#[then(expr = "every event that did not hold the name of {string} is kept exactly as it was noted")]
async fn kept_but_the_players(world: &mut Anonymising, name: String) {
    let player = world.player(&name);
    let rows = world.rows().await;
    let mut checked = 0;
    for noted in &world.noted {
        let rewritten = REWRITTEN.iter().any(|(kind, _)| *kind == noted.name)
            && noted.data["playerId"].as_str() == Some(player.id.as_str());
        if rewritten {
            continue;
        }
        assert!(rows.contains(noted), "{noted:?} is not kept as it was");
        checked += 1;
    }
    assert!(checked > 0, "nothing was checked");
}

#[then(expr = "the tournament's events are all still kept")]
async fn all_still_kept(world: &mut Anonymising) {
    let rows = world.rows().await;
    for noted in &world.noted {
        assert!(
            rows.iter()
                .any(|row| row.stream == noted.stream && row.version == noted.version),
            "{noted:?} was taken away"
        );
    }
    assert_eq!(rows.len(), world.noted.len() + 1);
}

#[then(expr = "the events of {string} are kept exactly as they were noted")]
async fn kept_in(world: &mut Anonymising, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let rows: Vec<Row> = world
        .rows()
        .await
        .into_iter()
        .filter(|row| row.stream == stream)
        .collect();
    let noted: Vec<Row> = world
        .noted
        .iter()
        .filter(|row| row.stream == stream)
        .cloned()
        .collect();
    assert!(!noted.is_empty(), "nothing of {tournament} was noted");
    assert_eq!(rows, noted);
}

#[then(expr = "every event before the second anonymising is kept exactly as it was noted")]
async fn kept_before_the_second(world: &mut Anonymising) {
    let rows = world.rows().await;
    assert!(!world.noted.is_empty(), "nothing was noted");
    assert_eq!(rows[..world.noted.len()], world.noted[..]);
    assert_eq!(rows.len(), world.noted.len() + 1);
}

#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut Anonymising) {
    assert!(!world.noted.is_empty(), "nothing was noted");
    assert_eq!(world.rows().await, world.noted);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn refused_with(world: &mut Anonymising, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held")]
fn is_held(world: &mut Anonymising, name: String) {
    let held = world.held.as_ref().expect("the players were read back");
    assert!(held.contains(&name), "{held:?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no player {string} is held")]
fn is_not_held(world: &mut Anonymising, name: String) {
    let held = world.held.as_ref().expect("the players were read back");
    assert!(!held.is_empty(), "no player is held");
    assert!(!held.contains(&name), "{held:?}");
}

// Every kind accounted for -----------------------------------------------------------------------

#[given(expr = "a kind of tournament event the site knows")]
fn a_kind(world: &mut Anonymising) {
    world.known = vec![A_KIND.to_owned()];
    world.a_kind = Some(A_KIND.to_owned());
}

#[given(expr = "every kind of tournament event the site knows")]
fn every_kind(world: &mut Anonymising) {
    world.known = Kind::ALL
        .iter()
        .map(|kind| kind.name())
        .filter(|name| !name.starts_with("account-"))
        .map(str::to_owned)
        .collect();
    world.rewritten = REWRITTEN
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    world.holding_nothing = HOLDING_NO_PLAYER_NAME
        .iter()
        .map(|kind| (*kind).to_owned())
        .collect();
}

#[given(expr = "anonymising does not rewrite it")]
fn not_rewritten(world: &mut Anonymising) {
    assert!(
        !world
            .rewritten
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "anonymising rewrites it")]
fn rewritten(world: &mut Anonymising) {
    let kind = world.a_kind.clone().expect("a kind");
    world.rewritten.push(kind);
}

#[given(expr = "it is not said to hold no player's name")]
fn not_said(world: &mut Anonymising) {
    assert!(
        !world
            .holding_nothing
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "it is said to hold no player's name")]
fn said(world: &mut Anonymising) {
    let kind = world.a_kind.clone().expect("a kind");
    world.holding_nothing.push(kind);
}

#[when(expr = "the kinds of tournament event are checked")]
fn checked(world: &mut Anonymising) {
    world.not_accounted_for = Some(
        world
            .known
            .iter()
            .filter(|kind| !world.rewritten.contains(kind) && !world.holding_nothing.contains(kind))
            .cloned()
            .collect(),
    );
}

#[then(expr = "the kind is named as not accounted for")]
fn the_kind_named(world: &mut Anonymising) {
    assert_eq!(world.not_accounted_for, Some(vec![A_KIND.to_owned()]));
}

#[then(expr = "nothing is named as not accounted for")]
fn nothing_named(world: &mut Anonymising) {
    assert_eq!(
        world.not_accounted_for,
        Some(Vec::new()),
        "A kind of tournament event is neither rewritten by anonymising nor said to hold no player's name. Add it with its fields to REWRITTEN in player_event_anonymising.rs if it holds a player's name, slug or world ranking name, and to HOLDING_NO_PLAYER_NAME here if not."
    );
}

#[when(expr = "the fields anonymising rewrites are listed")]
fn fields_listed(world: &mut Anonymising) {
    world.fields = Some(
        REWRITTEN
            .iter()
            .flat_map(|(kind, fields)| {
                fields
                    .iter()
                    .map(|field| ((*kind).to_owned(), (*field).to_owned()))
            })
            .collect(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (name|slug|world ranking name) of "([^"]*)" is among them$"#)]
fn among_them(world: &mut Anonymising, field: String, kind: String) {
    let fields = world.fields.as_ref().expect("the fields were listed");
    let wanted = (kind, field_of(&field).to_owned());
    assert!(
        fields.contains(&wanted),
        "{wanted:?} is not among {fields:?}"
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Anonymising::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| world.database.take()) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/infrastructure/player_event_anonymising.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
