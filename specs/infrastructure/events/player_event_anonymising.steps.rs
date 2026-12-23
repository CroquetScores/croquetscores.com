//! The steps of `player_event_anonymising.feature`, carried out against the Postgres event store,
//! on a database of the scenario's own, rewriting a player's events as the site's store does. Each
//! event is written as the site would write it down and appended through that store, so that what
//! is kept is what the site would keep; nothing is projected but by a rebuild of the read models,
//! so that what a read model holds is what the rewritten events make. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).

// The steps, each part of what the feature says in a module of its own.
#[path = "support/player_event_anonymising/anonymising.rs"]
mod anonymising;
#[path = "support/player_event_anonymising/commentaries.rs"]
mod commentaries;
#[path = "support/player_event_anonymising/every_kind.rs"]
mod every_kind;
#[path = "support/player_event_anonymising/kept_afterwards.rs"]
mod kept_afterwards;
#[path = "support/player_event_anonymising/scene.rs"]
mod scene;

use crate::database;

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::player_event_anonymising::PlayerEventAnonymising;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use croquetscores_infrastructure::read_models::rebuild::{RebuildProgress, StreamsAndEvents};
use cucumber::World;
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
/// player's name, slug or world ranking name, or in `WRITING_REWRITTEN` if it holds what a person
/// wrote of the tournament.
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
    "commentary-comment-deleted",
    "manager-note-deleted",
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
    /// The commentaries kept, by their tournament's stream and their title, each with its stream.
    commentaries: HashMap<(String, String), String>,
    /// The comment last kept: its commentary's stream and its id.
    comment: Option<(String, String)>,
    /// The events that added and last edited the comment, where they are kept.
    comment_added: Option<(String, i32)>,
    comment_edited: Option<(String, i32)>,
    /// The events that started and last retitled the commentary last kept, where they are kept.
    commentary_started: Option<(String, i32)>,
    commentary_retitled: Option<(String, i32)>,
    /// The notes kept, by their tournament's stream and the title they were added with, each with
    /// its stream.
    notes: HashMap<(String, String), String>,
    /// The events that added and last edited the note last kept, where they are kept.
    note_added: Option<(String, i32)>,
    note_edited: Option<(String, i32)>,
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
        "text" => "text",
        "title" => "title",
        "description" => "description",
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

    /// The stream of the commentary `title` of the tournament `tournament`, or of the first made
    /// where it is empty.
    ///
    /// # Panics
    ///
    /// Where none was kept.
    fn commentary(&self, title: &str, tournament: &str) -> String {
        let stream = if tournament.is_empty() {
            self.the_tournament()
        } else {
            self.tournament_called(tournament)
        };
        self.commentaries
            .get(&(stream, title.to_owned()))
            .unwrap_or_else(|| panic!("No commentary called {title} was kept."))
            .clone()
    }

    /// Keeps a comment saying `text` added to the commentary `commentary`.
    async fn add_comment(&mut self, commentary: &str, text: &str) {
        let id = stream_of("comment");
        let version = self
            .keep(
                commentary,
                "commentary-comment-added",
                &json!({ "commentId": id, "text": text }),
            )
            .await;
        self.comment = Some((commentary.to_owned(), id));
        self.comment_added = Some((commentary.to_owned(), version));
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

// Anonymising ------------------------------------------------------------------------------------

// What is kept afterwards ------------------------------------------------------------------------

// Every kind accounted for -----------------------------------------------------------------------

/// What the runner carries out of these steps: `player_event_anonymising.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/events/player_event_anonymising.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = Anonymising::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| world.database.take()) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}

// Commentaries ----------------------------------------------------------------------------------
