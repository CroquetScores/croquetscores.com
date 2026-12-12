//! The steps of a competition's players, byes and games, carried out against
//! `rust/crates/domain/src/tournaments/competition.rs` and the files beside it in `competition/`.
//! Not a harness of cargo's: cucumber reads the features and calls these, and there are no tests
//! besides (`AI.md` section 1).
#[path = "../../support/aggregate_features.rs"]
mod aggregate_features;
use std::collections::HashMap;
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{CompetitionGameAdded, CompetitionPlayerMoved, Event, Number};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForward, CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionError, CompetitionId, CompetitionPlayer, CompetitionPlayerId,
    CompetitionType, GameId, Side, TestPlayer, is_player,
};
use croquetscores_domain::tournaments::orders::{Direction, ORDER_STEP, order_after};
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::website::Website;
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
    };
    *slot = Some(number);
    counts
}

/// A knockout of `places` places, each of its rounds the best of the games given for it, and
/// whether it takes its players as the losers of another knockout's rounds.
///
/// # Panics
///
/// Where the draw is refused: where `places` is too few, does not halve down to one or does not
/// have as many rounds as `bests` gives, or a round is the best of an even number of games.
fn knockout(places: u64, bests: &[u64], losers: bool) -> CompetitionType {
    let rounds: Vec<f64> = bests.iter().map(|best| *best as f64).collect();
    CompetitionType::Knockout {
        draw: KnockoutDraw::new(places as f64, &rounds).expect("a knockout draw"),
        losers,
    }
}

/// The rounds a knockout of `places` places has: each halves the places still to play for.
fn rounds_of(places: u64) -> usize {
    places.trailing_zeros() as usize
}

/// The place a word names, the first being 0.
///
/// # Panics
///
/// Where `word` is not one of the first five places.
fn place_named(word: &str) -> usize {
    match word {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        "fourth" => 3,
        "fifth" => 4,
        other => panic!("no such place as {other}"),
    }
}

fn code_of(refusal: &CompetitionError) -> String {
    refusal.code().to_owned()
}

/// The moment `written` says, as a count of milliseconds since the start of 1970.
///
/// # Panics
///
/// Where `written` is not a whole number, or is more milliseconds from the start of 1970 than a
/// date can be.
fn day(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_millis(written.parse().expect("a number of milliseconds")).expect("a moment")
}

/// The competition's player of a tournament player, if the competition has them.
fn player_of(
    competition: &Competition,
    tournament_player: &TournamentPlayerId,
) -> Option<CompetitionPlayer> {
    competition
        .players()
        .into_iter()
        .find(|player| player.tournament_player() == tournament_player)
        .cloned()
}

/// The competition's player of a tournament player called `name`, or a panic where it has none.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, or the competition
/// has no player of them.
fn player_named(competition: &Competition, world: &Competitions, name: &str) -> CompetitionPlayer {
    let tournament_player = world.tournament_player_called(name);
    player_of(competition, &tournament_player)
        .unwrap_or_else(|| panic!("the competition has no player {name}"))
}

/// Whether a side of a knockout's match is the tournament player called `name`, or as the feature
/// says it is: nobody, or not yet known.
///
/// # Panics
///
/// Where the side is not as `what` says, or `what` names neither an id nor a tournament player the
/// scenario has named.
fn assert_side(world: &Competitions, side: &Side, what: &str) {
    let holds = match what {
        "nobody" => matches!(side, Side::Nobody),
        "not yet known" => matches!(side, Side::NotYetKnown),
        quoted => match side {
            Side::Player(player) => {
                player.tournament_player()
                    == &world.tournament_player_called(quoted.trim_matches('"'))
            }
            _ => false,
        },
    };
    assert!(holds, "the side is not {what}, it is {side:?}");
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
    refusal: Option<String>,
    /// What kind of competition it is, as the tournament tells it: a block unless the scenario
    /// says.
    told: Option<CompetitionType>,
    /// Whether drawn games are allowed in the tournament the competition is in.
    draws_allowed: bool,
    // Each tournament player the scenario names, by name, and the order each has in the tournament
    // if the scenario gives one. A name not given an order is ordered as the tournament added the
    // players, a step apart, in the order they are first named.
    tournament_players: HashMap<String, TournamentPlayerId>,
    // A test's teams and team players, by name, and the team players' ids in the test's games.
    teams: HashMap<String, TeamId>,
    team_players: HashMap<String, CompetitionPlayerId>,
    named_order: Vec<String>,
    tournament_orders: HashMap<String, i64>,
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
        day(&self.moment.unwrap_or(DEFAULT_MOMENT).to_string())
    }

    fn told(&self) -> CompetitionType {
        self.told.clone().unwrap_or(CompetitionType::Block {
            best_of: 1,
            rounds: 1,
        })
    }

    /// The tournament player a name is for: the one a scenario has given the name, or a new one. A
    /// name that is an id is that id, as the feature gives it.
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

    /// The order in the tournament of the tournament player called `name`.
    fn tournament_order_of(&mut self, name: &str) -> f64 {
        self.name_tournament_player(name);
        if let Some(order) = self.tournament_orders.get(name) {
            return *order as f64;
        }
        let position = self
            .named_order
            .iter()
            .position(|each| each == name)
            .unwrap_or(0);
        ((position as i64 + 1) * ORDER_STEP) as f64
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
            .map(|refusal| code_of(&refusal));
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

    /// The player of a tournament player called `name` in the competition, or a player it does not
    /// have, so that a request about them is refused as one the competition does not have.
    ///
    /// # Panics
    ///
    /// Where the competition is not a test and cannot be rebuilt, as `rebuilt` says.
    fn player_id_or_new(&mut self, name: &str) -> CompetitionPlayerId {
        if self.is_test() {
            return self.team_player_id(name);
        }
        let competition = self.rebuilt();
        let tournament_player = self.name_tournament_player(name);
        player_of(&competition, &tournament_player)
            .map_or_else(CompetitionPlayerId::mint, |player| player.id().clone())
    }

    /// The team players a test's games are between, known by their ids in their teams, as the
    /// TypeScript site writes them.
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

    /// The id in the competition of the player called `name`: in a test the team player's, and
    /// otherwise that of the competition's player of the tournament player.
    ///
    /// # Panics
    ///
    /// Where the competition is not a test and either cannot be rebuilt, as `rebuilt` says, or has
    /// no player of the tournament player called `name`.
    fn competition_player_id(&mut self, name: &str) -> CompetitionPlayerId {
        if self.is_test() {
            return self.team_player_id(name);
        }
        let competition = self.rebuilt();
        let tournament_player = self.name_tournament_player(name);
        player_of(&competition, &tournament_player)
            .unwrap_or_else(|| panic!("the competition has no player {name}"))
            .id()
            .clone()
    }

    /// The game the scenario added of `winner` beating `loser`.
    ///
    /// # Panics
    ///
    /// Where the scenario has added no game of `winner` beating `loser`.
    fn game_id(&mut self, winner: &str, loser: &str) -> GameId {
        self.games
            .get(&(winner.to_owned(), loser.to_owned()))
            .cloned()
            .unwrap_or_else(|| panic!("no game of {winner} beating {loser} has been added"))
    }
}

// The steps for the competition's features ----------------------------------------------------

/// Has the scenario's requests made by the account written `written`.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[given(expr = "the account {string}")]
fn the_account(world: &mut Competitions, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Competitions, count: i64) {
    world.moment = Some(count);
}

#[given("a competition with no players")]
fn a_competition_with_no_players(world: &mut Competitions) {
    world.stream.clear();
    world.players.clear();
}

#[given("the competition is a Swiss")]
fn the_competition_is_a_swiss(world: &mut Competitions) {
    world.told = Some(CompetitionType::Swiss);
}

/// Makes the competition a knockout of `places` places, each round the best of `best`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few or does not halve down
/// to one, or `best` is even.
#[given(regex = r"^the competition is a knockout of (\d+) places, each round the best of (\d+)$")]
#[given(regex = r"^a knockout draw of (\d+) places, each round the best of (\d+)$")]
fn the_competition_is_a_knockout(world: &mut Competitions, places: u64, best: u64) {
    world.told = Some(knockout(places, &vec![best; rounds_of(places)], false));
}

/// Makes the competition a knockout of `places` places, its first round the best of `first` and its
/// second the best of `second`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few, does not halve down to
/// one or does not have two rounds, or `first` or `second` is even.
#[given(
    regex = r"^the competition is a knockout of (\d+) places, its first round the best of (\d+) and its second the best of (\d+)$"
)]
fn the_competition_is_a_knockout_with_two_rounds(
    world: &mut Competitions,
    places: u64,
    first: u64,
    second: u64,
) {
    world.told = Some(knockout(places, &[first, second], false));
}

/// Makes the competition a losers knockout of `places` places, each round the best of `best`.
///
/// # Panics
///
/// Where the draw is refused, as `knockout` says: where `places` is too few or does not halve down
/// to one, or `best` is even.
#[given(
    regex = r"^the competition is a losers knockout of (\d+) places, each round the best of (\d+)$"
)]
fn the_competition_is_a_losers_knockout(world: &mut Competitions, places: u64, best: u64) {
    world.told = Some(knockout(places, &vec![best; rounds_of(places)], true));
}

#[given(regex = r#"^the tournament player "([^"]*)" has the order (\d+)$"#)]
fn the_tournament_player_has_the_order(world: &mut Competitions, name: String, order: i64) {
    world.name_tournament_player(&name);
    world.tournament_orders.insert(name, order);
}

/// Enters the tournament player called `name` in the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to enter them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r#"^the tournament player "([^"]*)" was entered in it$"#)]
fn the_tournament_player_was_entered_in_it(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let order = world.tournament_order_of(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.happened(|competition, by, at| {
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Asks the competition to enter the tournament player called `name`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the tournament player "([^"]*)" is entered$"#)]
fn the_tournament_player_is_entered(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let order = world.tournament_order_of(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.ask(|competition, by, at| {
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Enters the tournament player called `name` after every player and bye the competition has, as
/// its history.
///
/// # Panics
///
/// Where the competition refuses to enter them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r#"^"([^"]*)" is drawn in the next place$"#)]
fn is_drawn_in_the_next_place(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.happened(|competition, by, at| {
        let order = competition.order_after_every_player() as f64;
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Enters a bye in the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to enter it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given("a bye was entered in it")]
fn a_bye_was_entered_in_it(world: &mut Competitions) {
    let told = world.told();
    world.happened(|competition, by, at| competition.enter_bye(&told, by, at));
}

/// Asks the competition to enter a bye.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when("a bye is entered")]
fn a_bye_is_entered(world: &mut Competitions) {
    let told = world.told();
    world.ask(|competition, by, at| competition.enter_bye(&told, by, at));
}

/// Enters a bye as the loser in the place named `place`, as the competition's history.
///
/// # Panics
///
/// Where the competition refuses to enter it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r"^a bye was entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_was_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.happened(|competition, by, at| {
        competition.enter_loser(&competition_player, None, place, &told, by, at)
    });
}

/// Asks the competition to enter a bye as the loser in the place named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r"^a bye is entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_is_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.ask(|competition, by, at| {
        competition.enter_loser(&competition_player, None, place, &told, by, at)
    });
}

/// Enters the tournament player called `name` as the loser in the place named `place`, as the
/// competition's history.
///
/// # Panics
///
/// Where the competition refuses to enter them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(
    regex = r#"^the loser "([^"]*)" was entered in the (first|second|third|fourth|fifth) place$"#
)]
fn the_loser_was_entered_in_the_place(world: &mut Competitions, name: String, place: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.happened(|competition, by, at| {
        competition.enter_loser(&competition_player, Some(&id), place, &told, by, at)
    });
}

/// Asks the competition to enter the tournament player called `name` as the loser in the place
/// named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(
    regex = r#"^the loser "([^"]*)" is entered in the (first|second|third|fourth|fifth) place$"#
)]
fn the_loser_is_entered_in_the_place(world: &mut Competitions, name: String, place: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.ask(|competition, by, at| {
        competition.enter_loser(&competition_player, Some(&id), place, &told, by, at)
    });
}

/// Asks the competition to clear the loser in the place named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r"^the (first|second|third|fourth|fifth) place is cleared$")]
fn the_place_is_cleared(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    world.ask(|competition, by, at| competition.clear_loser(place, &told, by, at));
}

/// Removes the bye with the order `order` from the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to remove it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r"^the bye with the order (\d+) was removed from it$")]
fn the_bye_was_removed_from_it(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

/// Asks the competition to remove the bye with the order `order`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r"^the bye with the order (\d+) is removed$")]
fn the_bye_is_removed(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

/// Asks the competition to move the bye with the order `order` up or down.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r"^the bye with the order (\d+) is moved (up|down)$")]
fn the_bye_is_moved(world: &mut Competitions, order: i64, direction: String) {
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    let told = world.told();
    world.ask(|competition, by, at| competition.move_bye(order, direction, &told, by, at));
}

/// Rebuilds the competition, as its games have played it out, for the scenario to look at.
///
/// # Panics
///
/// Where the competition cannot be rebuilt from its stream, as `Competitions::rebuilt` says.
#[when(regex = r"^the knockout is played out$")]
#[when(regex = r"^the competition's matches are worked out$")]
fn the_knockout_is_played_out(world: &mut Competitions) {
    world.competition = Some(world.rebuilt());
    world.refusal = None;
}

/// A game already played in a knockout, as a scenario's history: it is recorded as it was, since
/// the draw it was played in may not yet be filled as the knockout's rules would have it.
///
/// # Panics
///
/// Where the competition is not a test and either cannot be rebuilt, as `Competitions::rebuilt`
/// says, or has no player of the tournament player called `winner` or `loser`; or where the
/// scenario's moment cannot be a date, as `Competitions::at` says.
#[given(regex = r#"^"([^"]*)" beat "([^"]*)" in the knockout$"#)]
fn beat_in_the_knockout(world: &mut Competitions, winner: String, loser: String) {
    let game = add_game_id(world, &winner, &loser);
    let winner_id = world.competition_player_id(&winner);
    let loser_id = world.competition_player_id(&loser);
    let by = world.by();
    let at = world.at();
    world
        .stream
        .push(Event::CompetitionGameAdded(CompetitionGameAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            game_id: game.to_string(),
            winner_id: winner_id.to_string(),
            winner_score: "1".to_owned(),
            loser_id: loser_id.to_string(),
            loser_score: "0".to_owned(),
            winner_marked: false,
        }));
}

/// Rebuilds the competition from its stream, for the scenario to look at.
///
/// # Panics
///
/// Where the competition cannot be rebuilt from its stream, as `Competitions::rebuilt` says.
#[given(regex = r"^the competition is rebuilt from its stream$")]
#[when(regex = r"^the competition is rebuilt from its stream$")]
fn the_competition_is_rebuilt_from_its_stream(world: &mut Competitions) {
    world.competition = Some(world.rebuilt());
    world.refusal = None;
}

/// Withdraws the player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to withdraw them or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the player "([^"]*)" withdrew from it$"#)]
#[given(regex = r#"^the drawn player "([^"]*)" has withdrawn$"#)]
fn the_player_withdrew_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Asks the competition to withdraw the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" (?:is withdrawn|withdraws)$"#)]
fn the_player_is_withdrawn(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Asks the competition to withdraw the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is withdrawn by their id$"#)]
fn the_player_is_withdrawn_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Reverses the withdrawal of the player called `name`, as the competition's history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to reverse their withdrawal or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r#"^the withdrawal of the player "([^"]*)" was reversed$"#)]
fn the_withdrawal_was_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed$"#)]
fn the_withdrawal_is_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed by their id$"#)]
fn the_withdrawal_is_reversed_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Records the player called `name` as moved to the order `order`, as the competition's history,
/// whether or not the competition would move them there.
///
/// # Panics
///
/// Where the competition is not a test and either cannot be rebuilt, as `Competitions::rebuilt`
/// says, or has no player of the tournament player called `name`; or where the scenario's moment
/// cannot be a date, as `Competitions::at` says.
#[given(regex = r#"^the player "([^"]*)" was moved to the order (\d+)$"#)]
fn the_player_was_moved_to_the_order(world: &mut Competitions, name: String, order: i64) {
    let id = world.competition_player_id(&name);
    world
        .stream
        .push(Event::CompetitionPlayerMoved(CompetitionPlayerMoved {
            created_by: world.by().to_string(),
            occurred_at: world.at().to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
}

/// Asks the competition to move the player called `name` up or down.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is moved (up|down)$"#)]
fn the_player_is_moved(world: &mut Competitions, name: String, direction: String) {
    let id = world.competition_player_id(&name);
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    let told = world.told();
    world.ask(|competition, by, at| competition.move_player(&id, direction, &told, by, at));
}

/// Asks the competition to move the player whose id is written `written` up or down.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is moved (up|down) by their id$"#)]
fn the_player_is_moved_by_their_id(world: &mut Competitions, written: String, direction: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let direction = if direction == "up" {
        Direction::Up
    } else {
        Direction::Down
    };
    let told = world.told();
    world.ask(|competition, by, at| competition.move_player(&id, direction, &told, by, at));
}

/// Spaces out the competition's players, as its history.
///
/// # Panics
///
/// Where the competition refuses to space them out or cannot be rebuilt, as
/// `Competitions::happened` says.
#[given(regex = r#"^the players were spaced out$"#)]
fn the_players_were_spaced_out(world: &mut Competitions) {
    world.happened(|competition, by, at| competition.space_out(by, at));
}

/// Removes the player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to remove them or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the player "([^"]*)" was removed from it$"#)]
fn the_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Asks the competition to remove the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is removed$"#)]
fn the_player_is_removed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Asks the competition to remove the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is removed by their id$"#)]
fn the_player_is_removed_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Removes the archived tournament player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to remove them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[given(regex = r#"^the archived tournament player "([^"]*)" was removed from it$"#)]
fn the_archived_tournament_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_archived_player(&id, &told, by, at));
}

/// Asks the competition to remove the archived tournament player called `name`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the archived tournament player "([^"]*)" is removed$"#)]
fn the_archived_tournament_player_is_removed(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_archived_player(&id, &told, by, at));
}

#[given(
    regex = r#"^the carry forward is to have (match wins|match losses|game wins|game losses|hoops for|hoops against) of (-?\d+(?:\.\d+)?)$"#
)]
fn the_carry_forward_is_to_have(world: &mut Competitions, name: String, number: f64) {
    world.counts = counts_of(&name, number);
}

#[given("the carry forward is to have no counts")]
fn the_carry_forward_is_to_have_no_counts(world: &mut Competitions) {
    world.counts = CarryForwardCounts::default();
}

/// Gives the player called `name` a carry forward of `number` in the count named `count`, as the
/// competition's history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to give it to them or cannot be rebuilt, as `Competitions::happened` says.
#[given(
    regex = r#"^the player "([^"]*)" was given a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against) of (-?\d+(?:\.\d+)?)$"#
)]
fn the_player_was_given_a_carry_forward(
    world: &mut Competitions,
    name: String,
    count: String,
    number: f64,
) {
    let id = world.competition_player_id(&name);
    let counts = counts_of(&count, number);
    let told = world.told();
    world.happened(|competition, by, at| {
        competition.change_carry_forward(&id, counts, &told, by, at)
    });
}

/// Asks the competition to give the player called `name` the carry forward the scenario gave.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is given the carry forward$"#)]
fn the_player_is_given_the_carry_forward(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

/// Asks the competition to give the player whose id is written `written` the carry forward the
/// scenario gave.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the player "([^"]*)" is given the carry forward by their id$"#)]
fn the_player_is_given_the_carry_forward_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

/// Adds the game of `winner` beating `loser` `won` to `lost` to the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `winner`
/// or `loser`, or `won` or `lost` does not begin with a digit; or where the competition refuses the
/// game or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was added to it$"#)]
fn the_game_was_added_to_it(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game = add_game_id(world, &winner, &loser);
    let winner_id = world.competition_player_id(&winner);
    let loser_id = world.competition_player_id(&loser);
    let told = world.told();
    let draws_allowed = world.draws_allowed;
    world.happened(|competition, by, at| {
        competition.add_game(
            &game,
            &winner_id,
            &loser_id,
            &(score_of(&won), score_of(&lost)),
            &told,
            draws_allowed,
            by,
            at,
        )
    });
}

/// Asks the competition to add the game of `winner` beating `loser` `won` to `lost`.
///
/// # Panics
///
/// Where `won` or `lost` does not begin with a digit, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is added$"#)]
fn the_game_is_added(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game = add_game_id(world, &winner, &loser);
    let winner_id = world.player_id_or_new(&winner);
    let loser_id = world.player_id_or_new(&loser);
    let told = world.told();
    let draws_allowed = world.draws_allowed;
    world.ask(|competition, by, at| {
        competition.add_game(
            &game,
            &winner_id,
            &loser_id,
            &(score_of(&won), score_of(&lost)),
            &told,
            draws_allowed,
            by,
            at,
        )
    });
}

/// A game against a bye, which is nobody the competition has as a player.
///
/// # Panics
///
/// Where `won` or `lost` does not begin with a digit, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating a bye (\S+) to (\S+) is added$"#)]
fn the_game_is_added_beating_a_bye(
    world: &mut Competitions,
    winner: String,
    won: String,
    lost: String,
) {
    let game = add_game_id(world, &winner, "a bye");
    let winner_id = world.player_id_or_new(&winner);
    let told = world.told();
    let draws_allowed = world.draws_allowed;
    world.ask(|competition, by, at| {
        competition.add_game(
            &game,
            &winner_id,
            &CompetitionPlayerId::bye(),
            &(score_of(&won), score_of(&lost)),
            &told,
            draws_allowed,
            by,
            at,
        )
    });
}

/// A score as a game is given it, with the marks the website gives: a score marked with a "w" is
/// the winner's mark.
///
/// # Panics
///
/// Where `typed` does not begin with a digit.
fn score_of(typed: &str) -> Score {
    Score::read(
        typed,
        Website::from_str("croquetscores.com").expect("a website"),
    )
    .expect("a score")
}

#[given(
    regex = r"^the competition is a block, each match the best of (\d+), played in (\d+) rounds$"
)]
fn the_competition_is_a_block_in_rounds(world: &mut Competitions, best_of: u64, rounds: u64) {
    world.told = Some(CompetitionType::Block { best_of, rounds });
}

#[given(regex = r"^the competition is a block, each match the best of (\d+)$")]
fn the_competition_is_a_block(world: &mut Competitions, best_of: u64) {
    world.told = Some(CompetitionType::Block { best_of, rounds: 1 });
}

#[given("drawn games are allowed")]
fn drawn_games_are_allowed(world: &mut Competitions) {
    world.draws_allowed = true;
}

#[given(regex = r#"^a test between the teams "([^"]*)" and "([^"]*)"$"#)]
fn a_test_between_the_teams(world: &mut Competitions, first: String, second: String) {
    let first_team = world.team_named(&first);
    let second_team = world.team_named(&second);
    world.told = Some(CompetitionType::Test {
        first_team,
        second_team,
        best_of: 1,
        expected_matches: 21,
        players: Vec::new(),
    });
}

/// Makes the test one between the teams called `first` and `second`.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r#"^the test is now between the teams "([^"]*)" and "([^"]*)"$"#)]
fn the_test_is_now_between_the_teams(world: &mut Competitions, first: String, second: String) {
    let first_team = world.team_named(&first);
    let second_team = world.team_named(&second);
    world.change_test(|test| {
        if let CompetitionType::Test {
            first_team: first,
            second_team: second,
            ..
        } = test
        {
            *first = first_team;
            *second = second_team;
        }
    });
}

/// Has the test expect `count` matches.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r"^the test is expected to have (\d+) match(?:es)?$")]
fn the_test_is_expected_to_have(world: &mut Competitions, count: u64) {
    world.change_test(|test| {
        if let CompetitionType::Test {
            expected_matches, ..
        } = test
        {
            *expected_matches = count;
        }
    });
}

/// Makes each of the test's matches the best of `games` games.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r"^the test's matches are each the best of (\d+)$")]
fn the_tests_matches_are_each_the_best_of(world: &mut Competitions, games: u64) {
    world.change_test(|test| {
        if let CompetitionType::Test { best_of, .. } = test {
            *best_of = games;
        }
    });
}

/// Has the team player called `name` archived from their team in the test.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r#"^"([^"]*)" is archived from "([^"]*)"$"#)]
fn is_archived_from(world: &mut Competitions, name: String, _team: String) {
    let id = world.team_player_id(&name);
    world.change_test(|test| {
        if let CompetitionType::Test { players, .. } = test {
            for player in players.iter_mut().filter(|player| player.id == id) {
                player.archived = true;
            }
        }
    });
}

// A test's players are its teams' players, which are not held here; one who plays for a team is
// entered in the competition so that a game can be between them.
/// Has the team player called `name` play for the team called `team` in the test.
///
/// # Panics
///
/// Where the scenario has not said the competition is a test.
#[given(regex = r#"^"([^"]*)" plays for "([^"]*)"$"#)]
fn plays_for(world: &mut Competitions, name: String, team: String) {
    let id = world.team_player_id(&name);
    let team = world.team_named(&team);
    world.change_test(|test| {
        if let CompetitionType::Test { players, .. } = test {
            players.retain(|player| player.id != id);
            players.push(TestPlayer {
                id: id.clone(),
                team: team.clone(),
                archived: false,
            });
        }
    });
}

/// Checks whether the competition's game of `winner` beating `loser` is withdrawn, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it is
/// withdrawn is not as `state` says.
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is (withdrawn|not withdrawn)$"#
)]
fn the_competitions_game_is_withdrawn(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    state: String,
) {
    let game_id = world.game_id(&winner, &loser);
    let withdrawn = world
        .competition()
        .games()
        .iter()
        .find(|game| game.id() == &game_id)
        .expect("the competition has the game")
        .withdrawn();
    assert_eq!(withdrawn, state == "withdrawn");
}

/// The id a game added between two players is known by, which a later step names it by.
fn add_game_id(world: &mut Competitions, winner: &str, loser: &str) -> GameId {
    let id = GameId::mint();
    world
        .games
        .insert((winner.to_owned(), loser.to_owned()), id.clone());
    id
}

/// Archives the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to archive it or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was archived$"#)]
fn the_game_was_archived(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.happened(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

/// Asks the competition to archive the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or the competition cannot be
/// rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is archived$"#)]
fn the_game_is_archived(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.ask(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

/// Withdraws the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to withdraw it or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was withdrawn$"#)]
fn the_game_was_withdrawn(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.happened(|competition, by, at| competition.withdraw_game(&game, &told, by, at));
}

/// Asks the competition to withdraw the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or the competition cannot be
/// rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is withdrawn$"#)]
fn the_game_is_withdrawn(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_game(&game, &told, by, at));
}

/// Reverses the withdrawal of the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to reverse its withdrawal or cannot be rebuilt, as `Competitions::happened` says.
#[given(
    regex = r#"^the withdrawal of the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was reversed$"#
)]
fn the_games_withdrawal_was_reversed(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.happened(|competition, by, at| competition.reverse_game_withdrawal(&game, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or the competition cannot be
/// rebuilt, as `Competitions::ask` says.
#[when(
    regex = r#"^the withdrawal of the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is reversed$"#
)]
fn the_games_withdrawal_is_reversed(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_game_withdrawal(&game, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the game whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a game's id, or the competition cannot be rebuilt, as `Competitions::ask`
/// says.
#[when(regex = r#"^the withdrawal of the game "([^"]*)" is reversed by its id$"#)]
fn the_games_withdrawal_is_reversed_by_its_id(world: &mut Competitions, written: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_game_withdrawal(&game, &told, by, at));
}

// The standalone players ----------------------------------------------------------------------

#[given(regex = r#"^the tournament player "([^"]*)"$"#)]
fn the_standalone_tournament_player(world: &mut Competitions, written: String) {
    world.tournament_player_now = Some(world.name_tournament_player(&written));
}

#[given("a player in a competition")]
fn a_player_in_a_competition(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
}

#[given("a player in a competition who has withdrawn")]
fn a_player_in_a_competition_who_has_withdrawn(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000).withdraw());
}

/// Makes a player in a competition on their own, carrying forward `number` in the count named
/// `count`.
///
/// # Panics
///
/// Where `number` is not a whole number from 0 up, which a carry forward refuses.
#[given(
    regex = r#"^a player in a competition who carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of (-?\d+(?:\.\d+)?)$"#
)]
fn a_player_in_a_competition_who_carries_forward(
    world: &mut Competitions,
    count: String,
    number: f64,
) {
    let carry_forward = CarryForward::new(counts_of(&count, number)).expect("a carry forward");
    world.player = Some(
        standalone_player(TournamentPlayerId::mint(), 10_000)
            .with_carry_forward(carry_forward)
            .expect("a player not withdrawn"),
    );
}

#[given("a player in a competition who has games")]
fn a_player_in_a_competition_who_has_games(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
    world.player_has_games = true;
}

#[given("a player in a competition who has no games")]
fn a_player_in_a_competition_who_has_no_games(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
    world.player_has_games = false;
}

#[given("the player has no games")]
fn the_player_has_no_games(world: &mut Competitions) {
    world.player_has_games = false;
}

/// Makes a player in a competition on their own, at the order `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r#"^a player in a competition with the order (\d+)$"#)]
fn a_player_in_a_competition_with_the_order(world: &mut Competitions, order: i64) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), order));
}

/// Makes another player in the competition, with the first player's id, at the order `order`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or where `order` is less than 1, or more
/// than a player's order can hold exactly.
#[given(regex = r#"^another player in the competition with the same id and the order (\d+)$"#)]
fn another_player_with_the_same_id(world: &mut Competitions, order: i64) {
    let id = world
        .player
        .as_ref()
        .expect("a player in the competition")
        .id()
        .clone();
    world.other_player = Some(
        CompetitionPlayer::new(id, TournamentPlayerId::mint(), order as f64).expect("an order"),
    );
}

#[given(regex = r#"^a player in a competition for the tournament player "([^"]*)"$"#)]
fn a_player_in_a_competition_for_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.name_tournament_player(&name);
    world.player = Some(standalone_player(tournament_player, 10_000));
}

#[given(regex = r#"^another player in the competition for the tournament player "([^"]*)"$"#)]
fn another_player_in_the_competition_for_the_tournament_player(
    world: &mut Competitions,
    name: String,
) {
    let tournament_player = world.name_tournament_player(&name);
    world.other_player = Some(standalone_player(tournament_player, 10_000));
}

/// Has the players of a competition be a single player at the order `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r#"^a competition with a player in the order (\d+)$"#)]
fn a_competition_with_a_player_in_the_order(world: &mut Competitions, order: i64) {
    world.players = vec![standalone_player(TournamentPlayerId::mint(), order)];
}

/// Adds a player at the order `order` to the players of a competition.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r#"^a player in the order (\d+)$"#)]
fn a_player_in_the_order(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order));
}

/// Adds a player who has withdrawn, at the order `order`, to the players of a competition.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r#"^a player in the order (\d+) who has withdrawn$"#)]
fn a_player_in_the_order_who_has_withdrawn(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order).withdraw());
}

/// A player made on its own, of the tournament player `tournament_player`, at `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly.
fn standalone_player(tournament_player: TournamentPlayerId, order: i64) -> CompetitionPlayer {
    CompetitionPlayer::new(CompetitionPlayerId::mint(), tournament_player, order as f64)
        .expect("an order that is whole and from 1 up")
}

#[when("a player in a competition is made")]
fn a_player_in_a_competition_is_made(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
}

/// Makes a player in a competition on their own, for the tournament player the scenario named.
///
/// # Panics
///
/// Where the scenario has named no tournament player on their own.
#[when("a player in a competition is made for them")]
fn a_player_in_a_competition_is_made_for_them(world: &mut Competitions) {
    let tournament_player = world
        .tournament_player_now
        .clone()
        .expect("no tournament player is named");
    world.player = Some(standalone_player(tournament_player, 10_000));
}

#[when(regex = r#"^a player in a competition with the order (-?\d+(?:\.\d+)?) is made$"#)]
fn a_player_in_a_competition_with_the_order_is_made(world: &mut Competitions, order: f64) {
    match CompetitionPlayer::new(
        CompetitionPlayerId::mint(),
        TournamentPlayerId::mint(),
        order,
    ) {
        Ok(player) => world.player = Some(player),
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

#[when("the order after every player is found")]
fn the_order_after_every_player_is_found(world: &mut Competitions) {
    world.order_found = Some(order_after(
        world.players.iter().map(CompetitionPlayer::order),
    ));
}

/// Withdraws the player made on their own, keeping them as they were before.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the player withdraws")]
fn the_standalone_player_withdraws(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player_before = Some(player.clone());
    world.player = Some(player.withdraw());
}

/// Gives the player made on their own the carry forward the scenario gave, keeping them as they
/// were before and what it was refused.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the carry forward it gave has a count
/// that is not a whole number from 0 up, which a carry forward refuses.
#[when("the player is given the carry forward")]
fn the_standalone_player_is_given_the_carry_forward(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player_before = Some(player.clone());
    let carry_forward = CarryForward::new(world.counts).expect("a carry forward");
    match player.with_carry_forward(carry_forward) {
        Ok(changed) => world.player = Some(changed),
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

/// Reverses the withdrawal of the player made on their own.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the player's withdrawal is reversed")]
fn the_standalone_players_withdrawal_is_reversed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player = Some(player.reverse_withdrawal());
}

/// Asks whether the player made on their own can be removed, keeping what it was refused.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the competition asks whether the player can be removed")]
fn the_competition_asks_whether_the_player_can_be_removed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

/// Asks whether the player made on their own can be removed as archived, keeping what it was
/// refused.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the competition asks whether the player can be removed as archived")]
fn the_competition_asks_whether_the_player_can_be_removed_as_archived(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable_as_archived(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

/// Compares the player made on their own with the other player made, by their ids.
///
/// # Panics
///
/// Where the scenario has not made both players.
#[when("the players in the competition are compared")]
fn the_players_in_the_competition_are_compared(world: &mut Competitions) {
    let player = world.player.as_ref().expect("a player in a competition");
    let other = world
        .other_player
        .as_ref()
        .expect("another player in the competition");
    world.same_player = Some(player.id() == other.id());
}

// Then ----------------------------------------------------------------------------------------

/// Checks that the competition recorded `count` events.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it recorded another number of
/// events.
#[then(regex = r#"^it has recorded (\d+) events?$"#)]
fn it_has_recorded_events(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().recorded().len(), count);
}

/// Checks that the last request was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where the last request was not refused, or was refused for breaking another rule.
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

/// Checks that the first thing the competition recorded is a player being entered.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being entered")]
fn the_first_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

/// Checks that the second thing the competition recorded is a player being entered.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the second thing it recorded is
/// something else or nothing.
#[then("the second thing it recorded is a player being entered")]
fn the_second_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

/// Checks that the first thing the competition recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

/// Checks that the second thing the competition recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the second thing it recorded is
/// something else or nothing.
#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

/// Checks that the first thing the competition recorded is a player being removed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player being removed")]
fn the_first_thing_is_a_player_being_removed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerRemoved(_))
    ));
}

/// Checks that the first thing the competition recorded is a player withdrawing.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player withdrawing")]
fn the_first_thing_is_a_player_withdrawing(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawn(_))
    ));
}

/// Checks that the first thing the competition recorded is a player's withdrawal being reversed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player's withdrawal being reversed")]
fn the_first_thing_is_a_players_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawalReversed(_))
    ));
}

/// Checks that the first thing the competition recorded is a game's withdrawal being reversed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a game's withdrawal being reversed")]
fn the_first_thing_is_a_games_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionGameWithdrawalReversed(_))
    ));
}

/// Checks that the first thing the competition recorded is a player's carry forward being changed.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is a player's carry forward being changed")]
fn the_first_thing_is_a_players_carry_forward_being_changed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerCarryForwardChanged(_))
    ));
}

/// Checks that the first thing the competition recorded is the players being spaced out.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_is_the_players_being_spaced_out(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayersSpacedOut(_))
    ));
}

/// Checks that the competition has a player of the tournament player called `name`.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, the scenario has
/// not rebuilt or asked the competition, or the competition has no player of them.
#[then(regex = r#"^the competition has the tournament player "([^"]*)"$"#)]
fn the_competition_has_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_some(),
        "no player {name}"
    );
}

/// Checks that the competition has no player of the tournament player called `name`.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, the scenario has
/// not rebuilt or asked the competition, or the competition has a player of them.
#[then(regex = r#"^the competition does not have the tournament player "([^"]*)"$"#)]
fn the_competition_does_not_have_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_none(),
        "a player {name}"
    );
}

/// Checks that the competition's player called `name` has the order `order`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player has another order.
#[then(regex = r#"^the competition's player "([^"]*)" has the order (\d+)$"#)]
fn the_competitions_player_has_the_order(world: &mut Competitions, name: String, order: i64) {
    assert_eq!(
        player_named(world.competition(), world, &name).order(),
        order
    );
}

/// The players and byes in the order they are in, a bye being the player who is nobody.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no player or bye in the
/// place named `place`; or where the one there is not as `what` says, or `what` names neither an id
/// nor a tournament player the scenario has named; or where the domain panics on listing the
/// players and byes, which `Competition::all_players` says never happens in practice.
#[then(
    regex = r#"^the competition's (first|second|third|fourth|fifth) player is (a bye|"[^"]*")$"#
)]
fn the_competitions_player_in_place_is(world: &mut Competitions, place: String, what: String) {
    let all = world.competition().all_players();
    let player = all
        .get(place_named(&place))
        .unwrap_or_else(|| panic!("the competition has no {place} player"));
    if what == "a bye" {
        assert!(player.is_bye(), "the {place} player is not a bye");
    } else {
        assert_eq!(
            player.tournament_player(),
            &world.tournament_player_called(what.trim_matches('"'))
        );
    }
}

/// Checks that the competition has `count` players.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of
/// players.
#[then(regex = r#"^the competition has (\d+) players?$"#)]
fn the_competition_has_players(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().players().len(), count);
}

/// Checks that the competition has `count` games.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of games.
#[then(regex = r#"^the competition has (\d+) games?$"#)]
fn the_competition_has_games(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().games().len(), count);
}

/// Checks that the competition has `count` byes.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of byes.
#[then(regex = r"^the competition has (\d+) byes?$")]
fn the_competition_has_byes(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().bye_orders().len(), count);
}

/// Checks that the competition's first bye has the order `order`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no bye, or its first bye
/// has another order.
#[then(regex = r"^the competition's bye has the order (\d+)$")]
fn the_competitions_bye_has_the_order(world: &mut Competitions, order: i64) {
    assert_eq!(
        world.competition().bye_orders().first().copied(),
        Some(order)
    );
}

/// The competition's first bye, among its players.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no bye; or where the
/// domain panics on listing the players and byes, which `Competition::all_players` says never
/// happens in practice.
fn the_bye(world: &Competitions) -> CompetitionPlayer {
    world
        .competition()
        .all_players()
        .into_iter()
        .find(CompetitionPlayer::is_bye)
        .expect("the competition has a bye")
}

/// Checks that the competition's bye has the id written `written`.
///
/// # Panics
///
/// Where the competition has no bye, as `the_bye` says, or its bye has another id.
#[then(regex = r#"^the competition's bye has the id "([^"]*)"$"#)]
fn the_competitions_bye_has_the_id(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).id().to_string(), written);
}

/// Checks that the competition's bye is of the tournament player written `written`.
///
/// # Panics
///
/// Where the competition has no bye, as `the_bye` says, or its bye is of another tournament player.
#[then(regex = r#"^the competition's bye is the tournament player "([^"]*)"$"#)]
fn the_competitions_bye_is_the_tournament_player(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).tournament_player().to_string(), written);
}

/// Checks whether the competition's game of `winner` beating `loser` counts, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it counts is
/// not as `state` says.
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) (counts|counts for nothing)$"#
)]
fn the_competitions_game_counts(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    state: String,
) {
    let game_id = world.game_id(&winner, &loser);
    let told = world.told();
    let competition = world.competition();
    let game = competition
        .games()
        .iter()
        .find(|game| game.id() == &game_id)
        .expect("the game is the competition's");
    let counts_for_nothing = competition.counts_for_nothing(game, &told);
    assert_eq!(counts_for_nothing, state == "counts for nothing");
}

/// Checks that the game of `winner` beating `loser` counts.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where the game counts for
/// nothing.
#[then(regex = r#"^the game of "([^"]*)" beating "([^"]*)" counts$"#)]
fn the_game_counts(world: &mut Competitions, winner: String, loser: String) {
    let game_id = world.game_id(&winner, &loser);
    let told = world.told();
    let competition = world.competition();
    let game = competition
        .games()
        .iter()
        .find(|game| game.id() == &game_id)
        .expect("the game is the competition's");
    assert!(
        !competition.counts_for_nothing(game, &told),
        "the game of {winner} beating {loser} counts for nothing"
    );
}

/// Checks that the competition has the game of `winner` beating `loser`, scored `won` to `lost`.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where the game's scores are
/// written otherwise.
#[then(regex = r#"^the competition has the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#)]
fn the_competition_has_the_game(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game_id = world.game_id(&winner, &loser);
    let game = world
        .competition()
        .games()
        .iter()
        .find(|game| game.id() == &game_id)
        .expect("the competition has the game");
    assert_eq!(
        (
            game.winner_score().to_string(),
            game.loser_score().to_string()
        ),
        (won, lost)
    );
}

/// Checks whether the competition's player called `name` has withdrawn, as `state` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where whether they have withdrawn is not as `state`
/// says.
#[then(regex = r#"^the competition's player "([^"]*)" (has withdrawn|has not withdrawn)$"#)]
fn the_competitions_player_withdrawn(world: &mut Competitions, name: String, state: String) {
    let withdrawn = player_named(world.competition(), world, &name).withdrawn();
    assert_eq!(withdrawn, state == "has withdrawn");
}

/// Checks that the competition's player called `name` carries nothing forward.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries something forward.
#[then(regex = r#"^the competition's player "([^"]*)" carries nothing forward$"#)]
fn the_competitions_player_carries_nothing_forward(world: &mut Competitions, name: String) {
    let player = player_named(world.competition(), world, &name);
    assert!(!player.carry_forward().carries_anything());
}

/// Checks that the competition's player called `name` carries forward nothing in the count named
/// `count`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries something forward in that
/// count.
#[then(
    regex = r#"^the competition's player "([^"]*)" carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
)]
fn the_competitions_player_carries_nothing_in(
    world: &mut Competitions,
    name: String,
    count: String,
) {
    let player = player_named(world.competition(), world, &name);
    assert_eq!(player.carry_forward().of(count_named(&count)), None);
}

/// Checks that the competition's player called `name` carries forward `number` in the count named
/// `count`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries forward another number in
/// that count, or nothing.
#[then(
    regex = r#"^the competition's player "([^"]*)" carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of (\d+)$"#
)]
fn the_competitions_player_carries_forward(
    world: &mut Competitions,
    name: String,
    count: String,
    number: u64,
) {
    let player = player_named(world.competition(), world, &name);
    assert_eq!(player.carry_forward().of(count_named(&count)), Some(number));
}

/// Checks that the order found is `order`.
///
/// # Panics
///
/// Where no order was found, or another one was.
#[then(regex = r#"^the order found is (\d+)$"#)]
fn the_order_found_is(world: &mut Competitions, order: i64) {
    assert_eq!(world.order_found, Some(order));
}

/// Checks that the player made on their own is of the tournament player called `name`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or `name` is neither an id nor a
/// tournament player the scenario has named, or the player is of another tournament player.
#[then(regex = r#"^the player in the competition is the tournament player "([^"]*)"$"#)]
fn the_player_in_the_competition_is_the_tournament_player(world: &mut Competitions, name: String) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(
        player.tournament_player(),
        &world.tournament_player_called(&name)
    );
}

/// Checks that the player made on their own has the order `order`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has another order.
#[then(regex = r#"^the player's order in the competition is (\d+)$"#)]
fn the_players_order_in_the_competition_is(world: &mut Competitions, order: i64) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(player.order(), order);
}

// The knockout's matches as the games have played them out --------------------------------------

/// Checks that the side named `which` of the knockout's first match is as `what` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where the side is not as `what` says, as `assert_side` says, or the domain panics working out
/// the matches, which `Competition::knockout_matches` says never happens in practice.
#[then(regex = r#"^the (first|second) side of the first match is (nobody|not yet known|"[^"]*")$"#)]
fn the_side_of_the_first_match_is(world: &mut Competitions, which: String, what: String) {
    let matches = world.competition().knockout_matches(&world.told());
    let first = matches.first().expect("a match in the first round");
    assert_side(world, &first.sides[place_named(&which)], &what);
}

/// Checks that the loser of the match named `which` of the knockout's first round is as `what`
/// says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout's first round has
/// no match named `which`; or where its loser is not as `what` says, as `assert_side` says, or the
/// domain panics working out the losers, which `Competition::losers_of_round` says never happens in
/// practice.
#[then(
    regex = r#"^the loser of the (first|second) match of the first round is (nobody|not yet known|"[^"]*")$"#
)]
fn the_loser_of_the_first_round_is(world: &mut Competitions, which: String, what: String) {
    let losers = world.competition().losers_of_round(0, &world.told());
    assert_side(world, &losers[place_named(&which)], &what);
}

/// Checks that the knockout is won by the tournament player called `name`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where its last match is not won by `name`, as `assert_side` says, or the domain panics working
/// out the matches, which `Competition::knockout_matches` says never happens in practice.
#[then(regex = r#"^the knockout is won by "([^"]*)"$"#)]
fn the_knockout_is_won_by(world: &mut Competitions, name: String) {
    let matches = world.competition().knockout_matches(&world.told());
    let last = matches.last().expect("a match");
    assert_side(world, &last.winner, &format!("\"{name}\""));
}

/// Checks that nobody wins the knockout.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where somebody wins its last match or its winner is not yet known, or the domain panics working
/// out the matches, which `Competition::knockout_matches` says never happens in practice.
#[then("nobody wins the knockout")]
fn nobody_wins_the_knockout(world: &mut Competitions) {
    let matches = world.competition().knockout_matches(&world.told());
    assert_side(world, &matches.last().expect("a match").winner, "nobody");
}

/// Checks that the knockout's winner is not yet known.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where the winner of its last match is known, or the domain panics working out the matches, which
/// `Competition::knockout_matches` says never happens in practice.
#[then("the knockout's winner is not yet known")]
fn the_knockouts_winner_is_not_yet_known(world: &mut Competitions) {
    let matches = world.competition().knockout_matches(&world.told());
    assert_side(
        world,
        &matches.last().expect("a match").winner,
        "not yet known",
    );
}

/// Checks that the competition's player called `name` is drawn against the one called `other`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name` or `other`, as `player_named` says; or where `name` is drawn against somebody else
/// or nobody, or the domain panics working out the draw, which `Competition::drawn_against` says
/// never happens in practice.
#[then(regex = r#"^"([^"]*)" is drawn against "([^"]*)"$"#)]
fn is_drawn_against(world: &mut Competitions, name: String, other: String) {
    let id = player_named(world.competition(), world, &name).id().clone();
    let other_id = player_named(world.competition(), world, &other)
        .id()
        .clone();
    assert_eq!(
        world.competition().drawn_against(&id, &world.told()),
        Some(other_id)
    );
}

/// Checks that the competition's player called `name` is drawn against nobody.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where `name` is drawn against somebody, or the domain
/// panics working out the draw, which `Competition::drawn_against` says never happens in practice.
#[then(regex = r#"^"([^"]*)" is drawn against nobody$"#)]
fn is_drawn_against_nobody(world: &mut Competitions, name: String) {
    let id = player_named(world.competition(), world, &name).id().clone();
    assert_eq!(world.competition().drawn_against(&id, &world.told()), None);
}

/// Checks that the competition's player called `name` goes through their knockout match with the
/// one called `other`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name` or `other`, as `player_named` says; or where the two are not drawn to meet in the
/// knockout, or `name` does not go through, or the domain panics working out the matches, which
/// `Competition::knockout_matches` says never happens in practice.
#[then(regex = r#"^"([^"]*)" goes through their match with "([^"]*)"$"#)]
fn goes_through_their_match_with(world: &mut Competitions, name: String, other: String) {
    let id = player_named(world.competition(), world, &name).id().clone();
    let other_id = player_named(world.competition(), world, &other)
        .id()
        .clone();
    let matches = world.competition().knockout_matches(&world.told());
    let found = matches
        .iter()
        .find(|found| {
            found.sides.iter().any(|side| is_player(side, &id))
                && found.sides.iter().any(|side| is_player(side, &other_id))
        })
        .expect("they are drawn to meet in the knockout");
    assert!(
        is_player(&found.winner, &id),
        "{name} does not go through their match with {other}"
    );
}

/// Checks that the player made on their own has withdrawn.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has not withdrawn.
#[then("the player has withdrawn")]
fn the_player_has_withdrawn(world: &mut Competitions) {
    assert!(world.player.as_ref().expect("a player").withdrawn());
}

/// Checks that the player made on their own has not withdrawn.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has withdrawn.
#[then("the player has not withdrawn")]
fn the_player_has_not_withdrawn(world: &mut Competitions) {
    assert!(!world.player.as_ref().expect("a player").withdrawn());
}

/// Checks that the player made on their own carries nothing forward.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries something forward.
#[then("the player carries nothing forward")]
fn the_player_carries_nothing_forward(world: &mut Competitions) {
    assert!(
        !world
            .player
            .as_ref()
            .expect("a player")
            .carry_forward()
            .carries_anything()
    );
}

/// Checks that the player made on their own carries forward `number` in the count named `count`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries forward another
/// number in that count, or nothing.
#[then(
    regex = r#"^the player carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of (\d+)$"#
)]
fn the_player_carries_forward(world: &mut Competitions, count: String, number: u64) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), Some(number));
}

/// Checks that the player made on their own carries forward nothing in the count named `count`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries something forward
/// in that count.
#[then(
    regex = r#"^the player carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
)]
fn the_player_carries_nothing_in(world: &mut Competitions, count: String) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), None);
}

/// Checks that the player made on their own has the id, tournament player and order they had before
/// they were changed.
///
/// # Panics
///
/// Where the scenario has made no player in a competition or changed none, or the player's id,
/// tournament player or order has changed.
#[then("the player is the same player in the competition they were")]
fn the_player_is_the_same_player_as_before(world: &mut Competitions) {
    let before = world.player_before.as_ref().expect("the player before");
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.id(), before.id());
    assert_eq!(player.tournament_player(), before.tournament_player());
    assert_eq!(player.order(), before.order());
}

/// Checks that the players compared are the same player.
///
/// # Panics
///
/// Where the players were not compared, or are different players.
#[then("they are the same player in the competition")]
fn they_are_the_same_player(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(true));
}

/// Checks that the players compared are different players.
///
/// # Panics
///
/// Where the players were not compared, or are the same player.
#[then("they are different players in the competition")]
fn they_are_different_players(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(false));
}

/// Checks that the player made on their own has no games.
///
/// # Panics
///
/// Where the scenario said the player has games.
#[then("the player has no games")]
fn the_player_has_no_games_then(world: &mut Competitions) {
    assert!(!world.player_has_games);
}

// Restoring, moving and correcting games -------------------------------------------------------

/// Restores the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to restore it or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was restored$"#)]
fn the_game_was_restored(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.happened(|competition, by, at| competition.restore_game(&game, &told, by, at));
}

/// Asks the competition to restore the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or the competition cannot be
/// rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is restored$"#)]
fn the_game_is_restored(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.ask(|competition, by, at| competition.restore_game(&game, &told, by, at));
}

/// Asks the competition to restore the game whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a game's id, or the competition cannot be rebuilt, as `Competitions::ask`
/// says.
#[when(regex = r#"^the game "([^"]*)" is restored by its id$"#)]
fn the_game_is_restored_by_its_id(world: &mut Competitions, written: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    world.ask(|competition, by, at| competition.restore_game(&game, &told, by, at));
}

/// Asks the competition to archive the game whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a game's id, or the competition cannot be rebuilt, as `Competitions::ask`
/// says.
#[when(regex = r#"^the game "([^"]*)" is archived by its id$"#)]
fn the_game_is_archived_by_its_id(world: &mut Competitions, written: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    world.ask(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

/// Moves the game of `winner` beating `loser` up or down, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to move it or cannot be rebuilt, as `Competitions::happened` says.
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was moved (up|down)$"#)]
fn the_game_was_moved(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    direction: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    let direction = direction_named(&direction);
    world.happened(|competition, by, at| competition.move_game(&game, direction, &told, by, at));
}

/// Asks the competition to move the game of `winner` beating `loser` up or down.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or the competition cannot be
/// rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is moved (up|down)$"#)]
fn the_game_is_moved(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    direction: String,
) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    let direction = direction_named(&direction);
    world.ask(|competition, by, at| competition.move_game(&game, direction, &told, by, at));
}

/// Asks the competition to move the game whose id is written `written` up or down.
///
/// # Panics
///
/// Where `written` is not a game's id, or the competition cannot be rebuilt, as `Competitions::ask`
/// says.
#[when(regex = r#"^the game "([^"]*)" is moved (up|down) by its id$"#)]
fn the_game_is_moved_by_its_id(world: &mut Competitions, written: String, direction: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    let direction = direction_named(&direction);
    world.ask(|competition, by, at| competition.move_game(&game, direction, &told, by, at));
}

fn direction_named(word: &str) -> Direction {
    if word == "up" {
        Direction::Up
    } else {
        Direction::Down
    }
}

/// What a correction is to: the scores it gives, and the two players it gives where it names them.
struct Correction {
    names: Option<(String, String)>,
    won: String,
    lost: String,
}

/// A correction's target as the feature writes it: "26 to 10", or "\"X\" beating \"Y\" 26 to 10".
///
/// # Panics
///
/// Where `target` is written neither as two scores with "to" between them, nor as two quoted names
/// with "beating" between them before the scores.
fn parse_correction(target: &str) -> Correction {
    if let Some(rest) = target.strip_prefix('"') {
        let (winner, rest) = rest.split_once('"').expect("a winner's name");
        let rest = rest.strip_prefix(" beating \"").expect("beating");
        let (loser, rest) = rest.split_once('"').expect("a loser's name");
        let (won, lost) = rest.trim().split_once(" to ").expect("scores");
        Correction {
            names: Some((winner.to_owned(), loser.to_owned())),
            won: won.to_owned(),
            lost: lost.to_owned(),
        }
    } else {
        let (won, lost) = target.split_once(" to ").expect("scores");
        Correction {
            names: None,
            won: won.to_owned(),
            lost: lost.to_owned(),
        }
    }
}

/// Corrects the game between two players to what `target` says. Where it names the players, the
/// game is also known by them from then on, as the scenario names it so.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, `target` cannot be read, as
/// `parse_correction` says, or a score it gives does not begin with a digit; or where the
/// competition cannot be rebuilt, as `Competitions::ask` says, or, where `given`, refuses the
/// correction or cannot be rebuilt, as `Competitions::happened` says.
fn correct_the_game(
    world: &mut Competitions,
    winner: &str,
    loser: &str,
    target: &str,
    given: bool,
) {
    let game = world.game_id(winner, loser);
    let correction = parse_correction(target);
    let scores = (score_of(&correction.won), score_of(&correction.lost));
    let told = world.told();
    let draws_allowed = world.draws_allowed;
    let players = correction.names.clone().map(|(winner, loser)| {
        (
            world.player_id_or_new(&winner),
            world.player_id_or_new(&loser),
        )
    });
    let game_asked = game.clone();
    let asked = move |competition: &mut Competition, by: &AccountId, at: ReadOnlyDate| {
        let pair = players.as_ref().map(|(winner, loser)| (winner, loser));
        competition.correct_game(&game_asked, &scores, pair, &told, draws_allowed, by, at)
    };
    if given {
        world.happened(asked);
    } else {
        world.ask(asked);
    }
    if let Some(names) = correction.names.filter(|_| world.refusal.is_none()) {
        world.games.insert(names, game);
    }
}

/// Corrects the game of `winner` beating `loser` to what `target` says, as the competition's
/// history.
///
/// # Panics
///
/// As `correct_the_game` does: where the scenario added no such game or `target` cannot be read, or
/// where the competition refuses the correction or cannot be rebuilt.
#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was corrected to (.+)$"#
)]
fn the_game_was_corrected_to(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    target: String,
) {
    correct_the_game(world, &winner, &loser, &target, true);
}

/// Asks the competition to correct the game of `winner` beating `loser` to what `target` says.
///
/// # Panics
///
/// As `correct_the_game` does: where the scenario added no such game or `target` cannot be read, or
/// where the competition cannot be rebuilt.
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is corrected to (.+)$"#)]
fn the_game_is_corrected_to(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    target: String,
) {
    correct_the_game(world, &winner, &loser, &target, false);
}

/// Asks the competition to correct the game whose id is written `written` to `won` to `lost`.
///
/// # Panics
///
/// Where `written` is not a game's id, `won` or `lost` does not begin with a digit, or the
/// competition cannot be rebuilt, as `Competitions::ask` says.
#[when(regex = r#"^the game "([^"]*)" is corrected to (\S+) to (\S+) by its id$"#)]
fn the_game_is_corrected_by_its_id(
    world: &mut Competitions,
    written: String,
    won: String,
    lost: String,
) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    let draws_allowed = world.draws_allowed;
    world.ask(|competition, by, at| {
        competition.correct_game(
            &game,
            &(score_of(&won), score_of(&lost)),
            None,
            &told,
            draws_allowed,
            by,
            at,
        )
    });
}

/// Checks whether the competition's game of `winner` beating `loser` is archived, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it is
/// archived is not as `state` says.
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is (archived|not archived)$"#
)]
fn the_competitions_game_is_archived(
    world: &mut Competitions,
    winner: String,
    loser: String,
    _won: String,
    _lost: String,
    state: String,
) {
    let game_id = world.game_id(&winner, &loser);
    let archived = world
        .competition()
        .games()
        .iter()
        .find(|game| game.id() == &game_id)
        .expect("the competition has the game")
        .archived();
    assert_eq!(archived, state == "archived");
}

/// Checks that the competition's first game is of `winner` beating `loser`.
///
/// # Panics
///
/// Where the competition is not a test and either cannot be rebuilt, as `Competitions::rebuilt`
/// says, or has no player of the tournament player called `winner` or `loser`; where the scenario
/// has not rebuilt or asked the competition, or it has no game; or where its first game is between
/// other players.
#[then(regex = r#"^the competition's first game is of "([^"]*)" beating "([^"]*)"$"#)]
fn the_competitions_first_game_is_of(world: &mut Competitions, winner: String, loser: String) {
    let winner_id = world.competition_player_id(&winner);
    let loser_id = world.competition_player_id(&loser);
    let first = world
        .competition()
        .games()
        .first()
        .expect("the competition has a game")
        .clone();
    assert_eq!(first.winner(), &winner_id);
    assert_eq!(first.loser(), &loser_id);
}

/// Checks that the first thing the competition recorded is a game being added, archived, restored,
/// moved or corrected, as `what` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the first thing it recorded is
/// something else or nothing.
#[then(
    regex = r#"^the first thing it recorded is a game being (added|archived|restored|moved|corrected)$"#
)]
fn the_first_thing_is_a_game_being(world: &mut Competitions, what: String) {
    let first = world.competition().recorded().first();
    let matched = match what.as_str() {
        "added" => matches!(first, Some(Event::CompetitionGameAdded(_))),
        "archived" => matches!(first, Some(Event::CompetitionGameArchived(_))),
        "restored" => matches!(first, Some(Event::CompetitionGameRestored(_))),
        "moved" => matches!(first, Some(Event::CompetitionGameMoved(_))),
        _ => matches!(first, Some(Event::CompetitionGameCorrected(_))),
    };
    assert!(
        matched,
        "the first thing recorded is not a game being {what}"
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The features run are the
    // aggregate's, as `aggregate_features` chooses them.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/competition"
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
