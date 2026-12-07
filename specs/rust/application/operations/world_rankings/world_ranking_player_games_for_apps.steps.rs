// The steps of world_ranking_player_games_for_apps.feature: a mediator with the handler standing on
// games kept in memory. Which games are a player's is what keeps them, which the Rust port has no
// implementation of yet, so this feature says only what the asking makes of what it is handed:
// each sport's players by the id the site gave them, and each player's games in the order they
// were kept. Not a harness of cargo's: cucumber reads the feature and calls them, and there are no
// tests besides (AI.md section 1).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::world_rankings::world_ranking_player_games_for_apps::{
    WorldRankingPlayerGamesForApps, WorldRankingPlayerGamesForAppsHandler,
    WorldRankingPlayerGamesForAppsPage,
};
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_application::world_ranking_players::{
    KeptWorldRankingPlayerGame, WorldRankingPlayerGamesKept,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

// Kept as the contract says it is: by sport, then by player, every game of a player whatever it
// is, and nothing at all for a player not kept, which is not the same as a player with no games.
#[derive(Default)]
struct GamesKeptInMemory {
    players: Mutex<HashMap<(WorldRankingSport, String), Vec<KeptWorldRankingPlayerGame>>>,
}

impl GamesKeptInMemory {
    fn keep(&self, sport: WorldRankingSport, player_id: &str) {
        self.players
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((sport, player_id.to_owned()), Vec::new());
    }

    // Added to the player of whichever sport keeps them, association croquet's first.
    fn add(&self, player_id: &str, game: KeptWorldRankingPlayerGame) {
        let mut players = self.players.lock().unwrap_or_else(PoisonError::into_inner);
        let key = WorldRankingSport::BOTH
            .into_iter()
            .map(|sport| (sport, player_id.to_owned()))
            .find(|key| players.contains_key(key))
            .unwrap_or_else(|| panic!("The player {player_id} is not kept."));
        players.entry(key).or_default().push(game);
    }
}

#[async_trait]
impl WorldRankingPlayerGamesKept for GamesKeptInMemory {
    async fn changed_after(
        &self,
        sport: WorldRankingSport,
        player_id: &str,
        changed_since: Option<ReadOnlyDate>,
    ) -> Result<Option<Vec<KeptWorldRankingPlayerGame>>, Failure> {
        let players = self.players.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(players.get(&(sport, player_id.to_owned())).map(|games| {
            games
                .iter()
                .filter(|game| changed_since.is_none_or(|since| game.changed_at > since))
                .cloned()
                .collect()
        }))
    }
}

#[derive(World)]
#[world(init = Self::new)]
struct Telling {
    kept: Arc<GamesKeptInMemory>,
    mediator: Mediator,
    // The id the site gave each player a scenario names, kept or not, so that one not kept can
    // still be asked about.
    ids: HashMap<String, String>,
    page: f64,
    page_size: f64,
    changed_since: Option<ReadOnlyDate>,
    told: Option<Result<WorldRankingPlayerGamesForAppsPage, Failure>>,
}

impl std::fmt::Debug for Telling {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Telling")
            .field("ids", &self.ids)
            .field("page", &self.page)
            .field("page_size", &self.page_size)
            .field("changed_since", &self.changed_since)
            .field("told", &self.told)
            .finish_non_exhaustive()
    }
}

impl Telling {
    fn new() -> Self {
        Self {
            kept: Arc::new(GamesKeptInMemory::default()),
            mediator: Mediator::default(),
            ids: HashMap::new(),
            page: 1.0,
            page_size: 1.0,
            changed_since: None,
            told: None,
        }
    }

    fn id_of(&mut self, name: &str) -> String {
        let next = format!("player-{}", self.ids.len() + 1);
        self.ids.entry(name.to_owned()).or_insert(next).clone()
    }

    fn page_told(&self) -> &WorldRankingPlayerGamesForAppsPage {
        match &self.told {
            Some(Ok(page)) => page,
            Some(Err(failure)) => panic!("The games were refused: {failure}."),
            None => panic!("The games were not asked for."),
        }
    }
}

fn sport_called(sport: &str) -> WorldRankingSport {
    if sport == "association croquet" {
        WorldRankingSport::AssociationCroquet
    } else {
        WorldRankingSport::GolfCroquet
    }
}

fn at(moment: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(moment).unwrap_or_else(|_| panic!("{moment} is not a moment."))
}

// Everything but the id and the moment is the same for each, since what is told of a game is what
// keeps it and not the asking.
fn game_called(id: &str, changed_at: ReadOnlyDate) -> KeptWorldRankingPlayerGame {
    KeptWorldRankingPlayerGame {
        id: id.to_owned(),
        tournament_id: "a-tournament".to_owned(),
        competition_id: "a-competition".to_owned(),
        won: true,
        score: "26".to_owned(),
        opponent_score: "17".to_owned(),
        opponent_id: None,
        opponent_name: "An Opponent".to_owned(),
        drawn: false,
        archived: false,
        withdrawn: false,
        added_at: Some(changed_at),
        changed_at,
    }
}

#[given("the application's telling of world ranking players' games")]
fn stood_up(world: &mut Telling) {
    let kept: Arc<dyn WorldRankingPlayerGamesKept> = world.kept.clone();
    world
        .mediator
        .handle_query(WorldRankingPlayerGamesForAppsHandler::new(kept))
        .expect("The handler is registered once.");
}

// A number as the scenario writes it, so that a page can be one that is not whole, or too large to
// be told apart from the one after it.
#[given(regex = r"^the page of games asked for is (-?[\d.]+)$")]
fn page_asked(world: &mut Telling, page: f64) {
    world.page = page;
}

#[given(regex = r"^the page size of games asked for is (-?[\d.]+)$")]
fn page_size_asked(world: &mut Telling, page_size: f64) {
    world.page_size = page_size;
}

#[given(expr = "the games asked for are those changed since {string}")]
fn changed_since(world: &mut Telling, moment: String) {
    world.changed_since = Some(at(&moment));
}

#[given(regex = r#"^the (association croquet|golf croquet) player "([^"]*)" is kept$"#)]
fn player_kept(world: &mut Telling, sport: String, name: String) {
    let id = world.id_of(&name);
    world.kept.keep(sport_called(&sport), &id);
}

#[given(regex = r#"^the (association croquet|golf croquet) player "([^"]*)" is not kept$"#)]
fn player_not_kept(world: &mut Telling, _sport: String, name: String) {
    world.id_of(&name);
}

#[given(expr = "{string} has the game {string} changed at {string}")]
fn has_the_game(world: &mut Telling, name: String, game: String, moment: String) {
    let id = world.id_of(&name);
    world.kept.add(&id, game_called(&game, at(&moment)));
}

// Called "game 1" onwards, each changed a minute after the one before.
#[given(expr = "{string} has {int} games")]
fn has_games(world: &mut Telling, name: String, count: i64) {
    let id = world.id_of(&name);
    let first = at("2026-03-01T10:00:00.000Z").to_millis();
    for each in 1..=count {
        let changed_at =
            ReadOnlyDate::from_millis(first + each * 60_000).expect("A minute on is a moment.");
        world
            .kept
            .add(&id, game_called(&format!("game {each}"), changed_at));
    }
}

#[when(regex = r#"^the (association croquet|golf croquet) games of "([^"]*)" are asked for$"#)]
async fn asked_for(world: &mut Telling, sport: String, name: String) {
    let player_id = world.id_of(&name);
    let told = world
        .mediator
        .query(WorldRankingPlayerGamesForApps {
            sport: sport_called(&sport),
            player_id,
            changed_since: world.changed_since,
            page: world.page,
            page_size: world.page_size,
        })
        .await;
    world.told = Some(told);
}

#[then(expr = "game {int} of the page is {string}")]
fn game_of_page(world: &mut Telling, position: usize, game: String) {
    let games = &world.page_told().games;
    let ids: Vec<&str> = games.iter().map(|each| each.id.as_str()).collect();
    assert_eq!(
        position
            .checked_sub(1)
            .and_then(|index| ids.get(index))
            .copied(),
        Some(game.as_str()),
        "Told {ids:?}."
    );
}

#[then(expr = "the page holds {int} games")]
fn page_holds(world: &mut Telling, count: usize) {
    assert_eq!(world.page_told().games.len(), count);
}

#[then(expr = "there are {int} games in all")]
fn games_in_all(world: &mut Telling, count: usize) {
    assert_eq!(world.page_told().total, count);
}

#[then(expr = "the page told is {int}")]
fn page_told(world: &mut Telling, page: usize) {
    assert_eq!(world.page_told().page, page);
}

#[then(expr = "the page size told is {int}")]
fn page_size_told(world: &mut Telling, page_size: usize) {
    assert_eq!(world.page_told().page_size, page_size);
}

#[then(expr = "the next page is {int}")]
fn next_page(world: &mut Telling, page: usize) {
    assert_eq!(world.page_told().next, Some(page));
}

#[then("there is no next page")]
fn no_next_page(world: &mut Telling) {
    assert_eq!(world.page_told().next, None);
}

#[then(expr = "the games last changed at {string}")]
fn last_changed(world: &mut Telling, moment: String) {
    assert_eq!(world.page_told().changed_at, Some(at(&moment)));
}

#[then("the games are not said to have changed")]
fn not_changed(world: &mut Telling) {
    assert_eq!(world.page_told().changed_at, None);
}

#[then(expr = "it is refused with {string}")]
fn refused_with(world: &mut Telling, code: String) {
    let Some(Err(failure)) = &world.told else {
        panic!("Expected a refusal, and got {:?}.", world.told);
    };
    let refused = failure
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("Expected a refusal, and got {failure}."));
    assert_eq!(refused.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Telling::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/application/operations/world_rankings/world_ranking_player_games_for_apps.feature"
    )));
}
