//! The steps of a competition's players, byes and games, carried out against
//! `src/crates/domain/src/tournaments/competition.rs` and the files beside it in `competition/`.
//! Not a harness of cargo's: cucumber reads the features and calls these, and there are no tests
//! besides (`AI.md` section 1).
//!
//! This file holds the world, what the steps of more than one family share, and the steps about
//! the scenario as a whole. Each family of steps is a module under `support/`, as the competition
//! is told what it is, its players, byes, knockouts and games, the players made on their own, and
//! what it recorded.
#[path = "../../support/aggregate_features.rs"]
mod aggregate_features;
#[path = "support/byes.rs"]
mod byes;
#[path = "support/competition_types.rs"]
mod competition_types;
#[path = "support/games.rs"]
mod games;
#[path = "support/knockouts.rs"]
mod knockouts;
#[path = "support/players.rs"]
mod players;
#[path = "support/recorded.rs"]
mod recorded;
#[path = "support/standalone_players.rs"]
mod standalone_players;

use std::collections::HashMap;
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionError, CompetitionId, CompetitionPlayer, CompetitionPlayerId,
    CompetitionType, Game, GameId,
};
use croquetscores_domain::tournaments::orders::{Direction, ORDER_STEP};
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{World, given, then, when};

// The account and the moment a scenario is about when it does not say.
const DEFAULT_ACCOUNT: &str = "account/123e4567-e89b-42d3-a456-426614174000";
const DEFAULT_MOMENT: i64 = 1_790_416_800_000;

/// What a scenario's counts say, by the name the feature gives each of them.
///
/// # Panics
///
/// Where `name` is not the name of one of the counts.
fn count_named(name: &str) -> CarryForwardCount {
    match name {
        "match wins" => CarryForwardCount::MatchWins,
        "match losses" => CarryForwardCount::MatchLosses,
        "game wins" => CarryForwardCount::GameWins,
        "game losses" => CarryForwardCount::GameLosses,
        "hoops for" => CarryForwardCount::HoopsFor,
        "hoops against" => CarryForwardCount::HoopsAgainst,
        "net SF%" => CarryForwardCount::NetSf,
        other => panic!("no such count as {other}"),
    }
}

/// The counts a scenario gives: the one named, and no others.
///
/// # Panics
///
/// As `count_named` does: where `name` is not the name of one of the counts.
fn counts_of(name: &str, number: f64) -> CarryForwardCounts {
    let mut counts = CarryForwardCounts::default();
    let slot = match count_named(name) {
        CarryForwardCount::MatchWins => &mut counts.match_wins,
        CarryForwardCount::MatchLosses => &mut counts.match_losses,
        CarryForwardCount::GameWins => &mut counts.game_wins,
        CarryForwardCount::GameLosses => &mut counts.game_losses,
        CarryForwardCount::HoopsFor => &mut counts.hoops_for,
        CarryForwardCount::HoopsAgainst => &mut counts.hoops_against,
        CarryForwardCount::NetSf => &mut counts.net_sf,
    };
    *slot = Some(number);
    counts
}

// A `u8`, so that it is both an index and a losers knockout's place without a cast that could
// lose anything.
/// The place a word names, the first being 0.
///
/// # Panics
///
/// Where `word` is not one of the first five places.
fn place_named(word: &str) -> u8 {
    match word {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        "fourth" => 3,
        "fifth" => 4,
        other => panic!("no such place as {other}"),
    }
}

// The features' wording allows only "up" and "down", so anything but "up" is down.
/// The direction a word names.
fn direction_named(word: &str) -> Direction {
    if word == "up" {
        Direction::Up
    } else {
        Direction::Down
    }
}

/// The competition's player of a tournament player, if the competition has them.
fn player_of<'a>(
    competition: &'a Competition,
    tournament_player: &TournamentPlayerId,
) -> Option<&'a CompetitionPlayer> {
    competition
        .players()
        .into_iter()
        .find(|player| player.tournament_player() == tournament_player)
}

/// The competition's player of a tournament player called `name`, or a panic where it has none.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, or the competition
/// has no player of them.
fn player_named<'a>(
    competition: &'a Competition,
    world: &Competitions,
    name: &str,
) -> &'a CompetitionPlayer {
    let tournament_player = world.tournament_player_called(name);
    player_of(competition, &tournament_player)
        .unwrap_or_else(|| panic!("the competition has no player {name}"))
}

/// The competition a scenario builds and asks, with the players, teams and games it names, and the
/// players it makes on their own.
#[derive(Debug, Default, World)]
struct Competitions {
    // The stream the competition has before the scenario's own request, and the competition last
    // rebuilt or asked, which the scenario looks at next, with what the last request was refused.
    id: Option<CompetitionId>,
    stream: Vec<Event>,
    competition: Option<Competition>,
    /// What refused the last step that could be refused, where it was refused. A step that cannot
    /// be refused, such as a player withdrawing, leaves it as it was, since no scenario asks
    /// whether one was.
    refusal: Option<String>,
    /// What kind of competition it is, as the tournament tells it: a block unless the scenario
    /// says.
    told: Option<CompetitionType>,
    /// Whether drawn games are allowed in the tournament the competition is in.
    draws_allowed: bool,
    // Each tournament player the scenario names, by name, the names in the order they were first
    // named, and the order each has in the tournament if the scenario gives one. A name not given
    // an order is ordered as the tournament added the players, a step apart, in the order they are
    // first named.
    tournament_players: HashMap<String, TournamentPlayerId>,
    named_order: Vec<String>,
    tournament_orders: HashMap<String, i64>,
    // A test's teams and team players, by name, and the team players' ids in the test's games.
    teams: HashMap<String, TeamId>,
    team_players: HashMap<String, CompetitionPlayerId>,
    /// The games the scenario has added, by the two players' names, so that a later step can name
    /// them the same way.
    games: HashMap<(String, String), GameId>,
    /// The counts a carry forward the scenario is about to give are to have.
    counts: CarryForwardCounts,
    // A player in a competition that is made on its own, as the player's feature has them, and
    // the player's before a change to them, and a second player for comparing with.
    player: Option<CompetitionPlayer>,
    player_before: Option<CompetitionPlayer>,
    other_player: Option<CompetitionPlayer>,
    players: Vec<CompetitionPlayer>,
    player_has_games: bool,
    tournament_player_now: Option<TournamentPlayerId>,
    order_found: Option<i64>,
    same_player: Option<bool>,
    account: Option<AccountId>,
    moment: Option<i64>,
}

impl Competitions {
    fn id(&mut self) -> CompetitionId {
        self.id.get_or_insert_with(CompetitionId::mint).clone()
    }

    fn by(&self) -> AccountId {
        self.account
            .clone()
            .unwrap_or_else(|| AccountId::from_str(DEFAULT_ACCOUNT).expect("a default account"))
    }

    /// The moment the scenario's requests are made at: the one it gave, or the default.
    ///
    /// # Panics
    ///
    /// Where the scenario gave a moment more than 8,640,000,000,000,000 milliseconds from the start
    /// of 1970, which a date cannot hold.
    fn at(&self) -> ReadOnlyDate {
        ReadOnlyDate::from_millis(self.moment.unwrap_or(DEFAULT_MOMENT)).expect("a moment")
    }

    fn told(&self) -> CompetitionType {
        self.told.clone().unwrap_or(CompetitionType::Block {
            best_of: 1,
            rounds: 1,
        })
    }

    /// The tournament player a name is for: the one a scenario has given the name. A name that is an
    /// id is that id, as the feature gives it.
    ///
    /// # Panics
    ///
    /// Where `name` is not an id, and the scenario has named no tournament player `name`.
    fn tournament_player_called(&self, name: &str) -> TournamentPlayerId {
        if let Ok(id) = TournamentPlayerId::from_str(name) {
            return id;
        }
        self.tournament_players
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("no tournament player called {name} is named"))
    }

    fn name_tournament_player(&mut self, name: &str) -> TournamentPlayerId {
        if let Ok(id) = TournamentPlayerId::from_str(name) {
            return id;
        }
        if !self.named_order.iter().any(|each| each == name) {
            self.named_order.push(name.to_owned());
        }
        self.tournament_players
            .entry(name.to_owned())
            .or_insert_with(TournamentPlayerId::mint)
            .clone()
    }

    // The domain is handed an order as the request carries it, a float. The orders a scenario gives
    // or counts are far below 2^53, so the float holds each exactly.
    /// The order in the tournament of the tournament player called `name`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "an order a scenario gives or counts is far below 2^53, which a float holds exactly"
    )]
    fn tournament_order_of(&mut self, name: &str) -> f64 {
        self.name_tournament_player(name);
        if let Some(order) = self.tournament_orders.get(name) {
            return *order as f64;
        }
        let place = (1..)
            .zip(&self.named_order)
            .find_map(|(place, each)| (each == name).then_some(place))
            .unwrap_or(1);
        (place * ORDER_STEP) as f64
    }

    /// The competition the stream holds, rebuilt afresh.
    ///
    /// # Panics
    ///
    /// Where the stream holds something a competition cannot be made from, or the domain panics on
    /// rebuilding it, which `Competition::from_stream` says never happens in practice.
    fn rebuilt(&mut self) -> Competition {
        let id = self.id();
        Competition::from_stream(id, &self.stream).expect("a stream a competition is made from")
    }

    /// That `happening` happened to the competition after everything the stream holds already, so
    /// that what it records is kept in the stream.
    ///
    /// # Panics
    ///
    /// Where the competition cannot be rebuilt, as `rebuilt` says, or the scenario's moment cannot
    /// be a date, as `at` says; or where the competition refuses `happening`, or the domain panics
    /// on it, which each of the competition's requests says never happens in practice.
    fn happened(
        &mut self,
        happening: impl FnOnce(
            &mut Competition,
            &AccountId,
            ReadOnlyDate,
        ) -> Result<(), CompetitionError>,
    ) {
        let mut competition = self.rebuilt();
        let (by, at) = (self.by(), self.at());
        happening(&mut competition, &by, at).expect("something that can happen");
        self.stream.extend(competition.hand_over());
    }

    // Asking the competition something may be refused, which the scenario says whether it expects,
    // so a refusal is kept rather than raised.
    /// Asks the competition what `asking` asks, keeping what it was refused, and keeps the
    /// competition for the scenario to look at.
    ///
    /// # Panics
    ///
    /// Where the competition cannot be rebuilt, as `rebuilt` says, or the scenario's moment cannot
    /// be a date, as `at` says; or where the domain panics on what is asked, which each of the
    /// competition's requests says never happens in practice.
    fn ask(
        &mut self,
        asking: impl FnOnce(&mut Competition, &AccountId, ReadOnlyDate) -> Result<(), CompetitionError>,
    ) {
        let mut competition = self.rebuilt();
        let (by, at) = (self.by(), self.at());
        self.refusal = asking(&mut competition, &by, at)
            .err()
            .map(|refusal| refusal.code().to_owned());
        self.competition = Some(competition);
    }

    /// The competition the scenario last rebuilt or asked.
    ///
    /// # Panics
    ///
    /// Where the scenario has not yet rebuilt the competition or asked it anything.
    fn competition(&self) -> &Competition {
        self.competition
            .as_ref()
            .expect("there is no competition: the scenario has not rebuilt or asked it")
    }

    /// The id in the competition of the player called `name`, where it has one: in a test the team
    /// player's, and otherwise that of the competition's player of the tournament player.
    ///
    /// # Panics
    ///
    /// Where the competition is not a test and cannot be rebuilt, as `rebuilt` says.
    fn player_id_found(&mut self, name: &str) -> Option<CompetitionPlayerId> {
        if self.is_test() {
            return Some(self.team_player_id(name));
        }
        let competition = self.rebuilt();
        let tournament_player = self.name_tournament_player(name);
        player_of(&competition, &tournament_player).map(|player| player.id().clone())
    }

    // A request about a player the competition does not have is to be refused as such, so the
    // player is given an id the competition has never seen rather than the step panicking.
    /// The id of the player called `name` in the competition, or one of a player it does not have.
    ///
    /// # Panics
    ///
    /// Where the competition is not a test and cannot be rebuilt, as `rebuilt` says.
    fn player_id_or_new(&mut self, name: &str) -> CompetitionPlayerId {
        self.player_id_found(name)
            .unwrap_or_else(CompetitionPlayerId::mint)
    }

    /// The id in the competition of the player called `name`: in a test the team player's, and
    /// otherwise that of the competition's player of the tournament player.
    ///
    /// # Panics
    ///
    /// Where the competition is not a test and either cannot be rebuilt, as `rebuilt` says, or has
    /// no player of the tournament player called `name`.
    fn competition_player_id(&mut self, name: &str) -> CompetitionPlayerId {
        self.player_id_found(name)
            .unwrap_or_else(|| panic!("the competition has no player {name}"))
    }

    /// The team players a test's games are between, known by their ids in their teams, as the
    /// events keep them.
    fn team_player_id(&mut self, name: &str) -> CompetitionPlayerId {
        self.team_players
            .entry(name.to_owned())
            .or_insert_with(|| CompetitionPlayerId::from(&TeamPlayerId::mint()))
            .clone()
    }

    fn team_named(&mut self, name: &str) -> TeamId {
        self.teams
            .entry(name.to_owned())
            .or_insert_with(TeamId::mint)
            .clone()
    }

    fn is_test(&self) -> bool {
        self.told.as_ref().is_some_and(CompetitionType::is_test)
    }

    /// Changes the test the scenario says the competition is, which is one of a test.
    ///
    /// # Panics
    ///
    /// Where the scenario has not said the competition is a test.
    fn change_test(&mut self, change: impl FnOnce(&mut CompetitionType)) {
        let told = self
            .told
            .as_mut()
            .expect("the scenario says the competition is a test");
        assert!(told.is_test(), "the competition is not a test");
        change(told);
    }

    /// The id a game about to be added between two players is known by, which a later step names
    /// it by.
    fn new_game_id(&mut self, winner: &str, loser: &str) -> GameId {
        let id = GameId::mint();
        self.games
            .insert((winner.to_owned(), loser.to_owned()), id.clone());
        id
    }

    /// The game the scenario added of `winner` beating `loser`.
    ///
    /// # Panics
    ///
    /// Where the scenario has added no game of `winner` beating `loser`.
    fn game_id(&self, winner: &str, loser: &str) -> GameId {
        self.games
            .get(&(winner.to_owned(), loser.to_owned()))
            .cloned()
            .unwrap_or_else(|| panic!("no game of {winner} beating {loser} has been added"))
    }

    /// The competition's game of `winner` beating `loser`, if the competition has it. Each step
    /// that looks for it says in its own words what it expected when it does not.
    ///
    /// # Panics
    ///
    /// Where the scenario has added no game of `winner` beating `loser`, or has not rebuilt or asked
    /// the competition.
    fn game_of(&self, winner: &str, loser: &str) -> Option<&Game> {
        let id = self.game_id(winner, loser);
        self.competition()
            .games()
            .iter()
            .find(|game| game.id() == &id)
    }
}

// The steps about the scenario as a whole ------------------------------------------------------

/// Has the scenario's requests made by the account written `written`.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Competitions, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

// Any whole number is taken here, and one a date cannot hold fails the first request made at it,
// as `Competitions::at` says, rather than this step.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Competitions, count: i64) {
    world.moment = Some(count);
}

#[given("a competition with no players")]
fn a_competition_with_no_players(world: &mut Competitions) {
    world.stream.clear();
    world.players.clear();
}

/// Rebuilds the competition from its stream, for the scenario to look at: as its games have played
/// a knockout out, and as they have worked out its matches.
///
/// # Panics
///
/// Where the competition cannot be rebuilt from its stream, as `Competitions::rebuilt` says.
#[given(regex = r"^the competition is rebuilt from its stream$")]
#[when(regex = r"^the competition is rebuilt from its stream$")]
#[when(regex = r"^the knockout is played out$")]
#[when(regex = r"^the competition's matches are worked out$")]
fn the_competition_is_rebuilt_from_its_stream(world: &mut Competitions) {
    world.competition = Some(world.rebuilt());
    world.refusal = None;
}

/// Checks that the last request was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where the last request was not refused, or was refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^it is refused for breaking "([^"]*)"$"#)]
fn it_is_refused_for_breaking(world: &mut Competitions, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

/// Checks that the last request was not refused.
///
/// # Panics
///
/// Where it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Competitions) {
    assert_eq!(world.refusal, None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The features run are the
    // aggregate's, as `aggregate_features` chooses them.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/tournaments/competition"
    );
    futures::executor::block_on(
        Competitions::cucumber()
            .fail_on_skipped()
            .filter_run_and_exit(features, |feature, _, _| {
                feature
                    .path
                    .as_deref()
                    .is_some_and(|path| aggregate_features::is_the_aggregates(path, file!()))
            }),
    );
}
