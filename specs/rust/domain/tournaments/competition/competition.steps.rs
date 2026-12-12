// The steps of a competition's players, byes and games, carried out against
// rust/crates/domain/src/tournaments/competition.rs and the files beside it in competition/. Not a harness of
// cargo's: cucumber reads the features and calls these, and there are no tests besides (AI.md
// section 1).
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

// What a scenario's counts say, by the name the feature gives each of them.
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

// The counts a scenario gives: the one named, and no others.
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

// A knockout of `places` places, each of its rounds the best of the games given for it, and whether
// it takes its players as the losers of another knockout's rounds.
fn knockout(places: u64, bests: &[u64], losers: bool) -> CompetitionType {
    let rounds: Vec<f64> = bests.iter().map(|best| *best as f64).collect();
    CompetitionType::Knockout {
        draw: KnockoutDraw::new(places as f64, &rounds).expect("a knockout draw"),
        losers,
    }
}

// The rounds a knockout of `places` places has: each halves the places still to play for.
fn rounds_of(places: u64) -> usize {
    places.trailing_zeros() as usize
}

// The place a word names, the first being 0.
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

fn day(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_millis(written.parse().expect("a number of milliseconds")).expect("a moment")
}

// The competition's player of a tournament player, if the competition has them.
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

// The competition's player of a tournament player called `name`, or a panic where it has none.
fn player_named(competition: &Competition, world: &Competitions, name: &str) -> CompetitionPlayer {
    let tournament_player = world.tournament_player_called(name);
    player_of(competition, &tournament_player)
        .unwrap_or_else(|| panic!("the competition has no player {name}"))
}

// Whether a side of a knockout's match is the tournament player called `name`, or as the feature
// says it is: nobody, or not yet known.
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

#[derive(Debug, Default, World)]
struct Competitions {
    // The stream the competition has before the scenario's own request, and the competition last
    // rebuilt or asked, which the scenario looks at next, with what the last request was refused.
    id: Option<CompetitionId>,
    stream: Vec<Event>,
    competition: Option<Competition>,
    refusal: Option<String>,
    // What kind of competition it is, as the tournament tells it: a block unless the scenario says.
    told: Option<CompetitionType>,
    // Whether drawn games are allowed in the tournament the competition is in.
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
    // The games the scenario has added, by the two players' names, so that a later step can name
    // them the same way.
    games: HashMap<(String, String), GameId>,
    // The counts a carry forward the scenario is about to give are to have.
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

    fn at(&self) -> ReadOnlyDate {
        day(&self.moment.unwrap_or(DEFAULT_MOMENT).to_string())
    }

    fn told(&self) -> CompetitionType {
        self.told.clone().unwrap_or(CompetitionType::Block {
            best_of: 1,
            rounds: 1,
        })
    }

    // The tournament player a name is for: the one a scenario has given the name, or a new one. A
    // name that is an id is that id, as the feature gives it.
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

    // The order in the tournament of the tournament player called `name`.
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

    fn rebuilt(&mut self) -> Competition {
        let id = self.id();
        Competition::from_stream(id, &self.stream).expect("a stream a competition is made from")
    }

    // That `happening` happened to the competition after everything the stream holds already, so
    // that what it records is kept in the stream.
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

    fn competition(&self) -> &Competition {
        self.competition
            .as_ref()
            .expect("there is no competition: the scenario has not rebuilt or asked it")
    }

    // The player of a tournament player called `name` in the competition, or a player it does not
    // have, so that a request about them is refused as one the competition does not have.
    fn player_id_or_new(&mut self, name: &str) -> CompetitionPlayerId {
        if self.is_test() {
            return self.team_player_id(name);
        }
        let competition = self.rebuilt();
        let tournament_player = self.name_tournament_player(name);
        player_of(&competition, &tournament_player)
            .map_or_else(CompetitionPlayerId::mint, |player| player.id().clone())
    }

    // The team players a test's games are between, known by their ids in their teams, as the
    // TypeScript site writes them.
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

    // Changes the test the scenario says the competition is, which is one of a test.
    fn change_test(&mut self, change: impl FnOnce(&mut CompetitionType)) {
        let told = self
            .told
            .as_mut()
            .expect("the scenario says the competition is a test");
        assert!(told.is_test(), "the competition is not a test");
        change(told);
    }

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

    fn game_id(&mut self, winner: &str, loser: &str) -> GameId {
        self.games
            .get(&(winner.to_owned(), loser.to_owned()))
            .cloned()
            .unwrap_or_else(|| panic!("no game of {winner} beating {loser} has been added"))
    }
}

// The steps for the competition's features ----------------------------------------------------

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

#[given(regex = r"^the competition is a knockout of (\d+) places, each round the best of (\d+)$")]
#[given(regex = r"^a knockout draw of (\d+) places, each round the best of (\d+)$")]
fn the_competition_is_a_knockout(world: &mut Competitions, places: u64, best: u64) {
    world.told = Some(knockout(places, &vec![best; rounds_of(places)], false));
}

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

#[given("a bye was entered in it")]
fn a_bye_was_entered_in_it(world: &mut Competitions) {
    let told = world.told();
    world.happened(|competition, by, at| competition.enter_bye(&told, by, at));
}

#[when("a bye is entered")]
fn a_bye_is_entered(world: &mut Competitions) {
    let told = world.told();
    world.ask(|competition, by, at| competition.enter_bye(&told, by, at));
}

#[given(regex = r"^a bye was entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_was_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.happened(|competition, by, at| {
        competition.enter_loser(&competition_player, None, place, &told, by, at)
    });
}

#[when(regex = r"^a bye is entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_is_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    let competition_player = CompetitionPlayerId::mint();
    world.ask(|competition, by, at| {
        competition.enter_loser(&competition_player, None, place, &told, by, at)
    });
}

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

#[when(regex = r"^the (first|second|third|fourth|fifth) place is cleared$")]
fn the_place_is_cleared(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = place_named(&place) as i64;
    world.ask(|competition, by, at| competition.clear_loser(place, &told, by, at));
}

#[given(regex = r"^the bye with the order (\d+) was removed from it$")]
fn the_bye_was_removed_from_it(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

#[when(regex = r"^the bye with the order (\d+) is removed$")]
fn the_bye_is_removed(world: &mut Competitions, order: i64) {
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_bye(order, &told, by, at));
}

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

#[when(regex = r"^the knockout is played out$")]
#[when(regex = r"^the competition's matches are worked out$")]
fn the_knockout_is_played_out(world: &mut Competitions) {
    world.competition = Some(world.rebuilt());
    world.refusal = None;
}

// A game already played in a knockout, as a scenario's history: it is recorded as it was, since the
// draw it was played in may not yet be filled as the knockout's rules would have it.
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

#[given(regex = r"^the competition is rebuilt from its stream$")]
#[when(regex = r"^the competition is rebuilt from its stream$")]
fn the_competition_is_rebuilt_from_its_stream(world: &mut Competitions) {
    world.competition = Some(world.rebuilt());
    world.refusal = None;
}

#[given(regex = r#"^the player "([^"]*)" withdrew from it$"#)]
#[given(regex = r#"^the drawn player "([^"]*)" has withdrawn$"#)]
fn the_player_withdrew_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

#[when(regex = r#"^the player "([^"]*)" (?:is withdrawn|withdraws)$"#)]
fn the_player_is_withdrawn(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

#[when(regex = r#"^the player "([^"]*)" is withdrawn by their id$"#)]
fn the_player_is_withdrawn_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

#[given(regex = r#"^the withdrawal of the player "([^"]*)" was reversed$"#)]
fn the_withdrawal_was_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed$"#)]
fn the_withdrawal_is_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed by their id$"#)]
fn the_withdrawal_is_reversed_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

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

#[given(regex = r#"^the players were spaced out$"#)]
fn the_players_were_spaced_out(world: &mut Competitions) {
    world.happened(|competition, by, at| competition.space_out(by, at));
}

#[given(regex = r#"^the player "([^"]*)" was removed from it$"#)]
fn the_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

#[when(regex = r#"^the player "([^"]*)" is removed$"#)]
fn the_player_is_removed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

#[when(regex = r#"^the player "([^"]*)" is removed by their id$"#)]
fn the_player_is_removed_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

#[given(regex = r#"^the archived tournament player "([^"]*)" was removed from it$"#)]
fn the_archived_tournament_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_archived_player(&id, &told, by, at));
}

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

#[when(regex = r#"^the player "([^"]*)" is given the carry forward$"#)]
fn the_player_is_given_the_carry_forward(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

#[when(regex = r#"^the player "([^"]*)" is given the carry forward by their id$"#)]
fn the_player_is_given_the_carry_forward_by_their_id(world: &mut Competitions, written: String) {
    let id = CompetitionPlayerId::from_str(&written).expect("a competition player id");
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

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

// A game against a bye, which is nobody the competition has as a player.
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

// A score as a game is given it, with the marks the website gives: a score marked with a "w" is
// the winner's mark.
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

#[given(regex = r"^the test's matches are each the best of (\d+)$")]
fn the_tests_matches_are_each_the_best_of(world: &mut Competitions, games: u64) {
    world.change_test(|test| {
        if let CompetitionType::Test { best_of, .. } = test {
            *best_of = games;
        }
    });
}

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

// The id a game added between two players is known by, which a later step names it by.
fn add_game_id(world: &mut Competitions, winner: &str, loser: &str) -> GameId {
    let id = GameId::mint();
    world
        .games
        .insert((winner.to_owned(), loser.to_owned()), id.clone());
    id
}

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

#[given(regex = r#"^a player in a competition with the order (\d+)$"#)]
fn a_player_in_a_competition_with_the_order(world: &mut Competitions, order: i64) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), order));
}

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

#[given(regex = r#"^a competition with a player in the order (\d+)$"#)]
fn a_competition_with_a_player_in_the_order(world: &mut Competitions, order: i64) {
    world.players = vec![standalone_player(TournamentPlayerId::mint(), order)];
}

#[given(regex = r#"^a player in the order (\d+)$"#)]
fn a_player_in_the_order(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order));
}

#[given(regex = r#"^a player in the order (\d+) who has withdrawn$"#)]
fn a_player_in_the_order_who_has_withdrawn(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order).withdraw());
}

// A player made on its own, of the tournament player `tournament_player`, at `order`.
fn standalone_player(tournament_player: TournamentPlayerId, order: i64) -> CompetitionPlayer {
    CompetitionPlayer::new(CompetitionPlayerId::mint(), tournament_player, order as f64)
        .expect("an order that is whole and from 1 up")
}

#[when("a player in a competition is made")]
fn a_player_in_a_competition_is_made(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
}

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

#[when("the player withdraws")]
fn the_standalone_player_withdraws(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player_before = Some(player.clone());
    world.player = Some(player.withdraw());
}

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

#[when("the player's withdrawal is reversed")]
fn the_standalone_players_withdrawal_is_reversed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player = Some(player.reverse_withdrawal());
}

#[when("the competition asks whether the player can be removed")]
fn the_competition_asks_whether_the_player_can_be_removed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

#[when("the competition asks whether the player can be removed as archived")]
fn the_competition_asks_whether_the_player_can_be_removed_as_archived(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable_as_archived(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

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

#[then(regex = r#"^it has recorded (\d+) events?$"#)]
fn it_has_recorded_events(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().recorded().len(), count);
}

#[then(regex = r#"^it is refused for breaking "([^"]*)"$"#)]
fn it_is_refused_for_breaking(world: &mut Competitions, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Competitions) {
    assert_eq!(world.refusal, None);
}

#[then("the first thing it recorded is a player being entered")]
fn the_first_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

#[then("the second thing it recorded is a player being entered")]
fn the_second_thing_is_a_player_being_entered(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerEntered(_))
    ));
}

#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_is_a_player_being_moved(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().get(1),
        Some(Event::CompetitionPlayerMoved(_))
    ));
}

#[then("the first thing it recorded is a player being removed")]
fn the_first_thing_is_a_player_being_removed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerRemoved(_))
    ));
}

#[then("the first thing it recorded is a player withdrawing")]
fn the_first_thing_is_a_player_withdrawing(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawn(_))
    ));
}

#[then("the first thing it recorded is a player's withdrawal being reversed")]
fn the_first_thing_is_a_players_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerWithdrawalReversed(_))
    ));
}

#[then("the first thing it recorded is a game's withdrawal being reversed")]
fn the_first_thing_is_a_games_withdrawal_being_reversed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionGameWithdrawalReversed(_))
    ));
}

#[then("the first thing it recorded is a player's carry forward being changed")]
fn the_first_thing_is_a_players_carry_forward_being_changed(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayerCarryForwardChanged(_))
    ));
}

#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_is_the_players_being_spaced_out(world: &mut Competitions) {
    assert!(matches!(
        world.competition().recorded().first(),
        Some(Event::CompetitionPlayersSpacedOut(_))
    ));
}

#[then(regex = r#"^the competition has the tournament player "([^"]*)"$"#)]
fn the_competition_has_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_some(),
        "no player {name}"
    );
}

#[then(regex = r#"^the competition does not have the tournament player "([^"]*)"$"#)]
fn the_competition_does_not_have_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_none(),
        "a player {name}"
    );
}

#[then(regex = r#"^the competition's player "([^"]*)" has the order (\d+)$"#)]
fn the_competitions_player_has_the_order(world: &mut Competitions, name: String, order: i64) {
    assert_eq!(
        player_named(world.competition(), world, &name).order(),
        order
    );
}

// The players and byes in the order they are in, a bye being the player who is nobody.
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

#[then(regex = r#"^the competition has (\d+) players?$"#)]
fn the_competition_has_players(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().players().len(), count);
}

#[then(regex = r#"^the competition has (\d+) games?$"#)]
fn the_competition_has_games(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().games().len(), count);
}

#[then(regex = r"^the competition has (\d+) byes?$")]
fn the_competition_has_byes(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().bye_orders().len(), count);
}

#[then(regex = r"^the competition's bye has the order (\d+)$")]
fn the_competitions_bye_has_the_order(world: &mut Competitions, order: i64) {
    assert_eq!(
        world.competition().bye_orders().first().copied(),
        Some(order)
    );
}

fn the_bye(world: &Competitions) -> CompetitionPlayer {
    world
        .competition()
        .all_players()
        .into_iter()
        .find(CompetitionPlayer::is_bye)
        .expect("the competition has a bye")
}

#[then(regex = r#"^the competition's bye has the id "([^"]*)"$"#)]
fn the_competitions_bye_has_the_id(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).id().to_string(), written);
}

#[then(regex = r#"^the competition's bye is the tournament player "([^"]*)"$"#)]
fn the_competitions_bye_is_the_tournament_player(world: &mut Competitions, written: String) {
    assert_eq!(the_bye(world).tournament_player().to_string(), written);
}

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

#[then(regex = r#"^the competition's player "([^"]*)" (has withdrawn|has not withdrawn)$"#)]
fn the_competitions_player_withdrawn(world: &mut Competitions, name: String, state: String) {
    let withdrawn = player_named(world.competition(), world, &name).withdrawn();
    assert_eq!(withdrawn, state == "has withdrawn");
}

#[then(regex = r#"^the competition's player "([^"]*)" carries nothing forward$"#)]
fn the_competitions_player_carries_nothing_forward(world: &mut Competitions, name: String) {
    let player = player_named(world.competition(), world, &name);
    assert!(!player.carry_forward().carries_anything());
}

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

#[then(regex = r#"^the order found is (\d+)$"#)]
fn the_order_found_is(world: &mut Competitions, order: i64) {
    assert_eq!(world.order_found, Some(order));
}

#[then(regex = r#"^the player in the competition is the tournament player "([^"]*)"$"#)]
fn the_player_in_the_competition_is_the_tournament_player(world: &mut Competitions, name: String) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(
        player.tournament_player(),
        &world.tournament_player_called(&name)
    );
}

#[then(regex = r#"^the player's order in the competition is (\d+)$"#)]
fn the_players_order_in_the_competition_is(world: &mut Competitions, order: i64) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(player.order(), order);
}

// The knockout's matches as the games have played them out --------------------------------------

#[then(regex = r#"^the (first|second) side of the first match is (nobody|not yet known|"[^"]*")$"#)]
fn the_side_of_the_first_match_is(world: &mut Competitions, which: String, what: String) {
    let matches = world.competition().knockout_matches(&world.told());
    let first = matches.first().expect("a match in the first round");
    assert_side(world, &first.sides[place_named(&which)], &what);
}

#[then(
    regex = r#"^the loser of the (first|second) match of the first round is (nobody|not yet known|"[^"]*")$"#
)]
fn the_loser_of_the_first_round_is(world: &mut Competitions, which: String, what: String) {
    let losers = world.competition().losers_of_round(0, &world.told());
    assert_side(world, &losers[place_named(&which)], &what);
}

#[then(regex = r#"^the knockout is won by "([^"]*)"$"#)]
fn the_knockout_is_won_by(world: &mut Competitions, name: String) {
    let matches = world.competition().knockout_matches(&world.told());
    let last = matches.last().expect("a match");
    assert_side(world, &last.winner, &format!("\"{name}\""));
}

#[then("nobody wins the knockout")]
fn nobody_wins_the_knockout(world: &mut Competitions) {
    let matches = world.competition().knockout_matches(&world.told());
    assert_side(world, &matches.last().expect("a match").winner, "nobody");
}

#[then("the knockout's winner is not yet known")]
fn the_knockouts_winner_is_not_yet_known(world: &mut Competitions) {
    let matches = world.competition().knockout_matches(&world.told());
    assert_side(
        world,
        &matches.last().expect("a match").winner,
        "not yet known",
    );
}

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

#[then(regex = r#"^"([^"]*)" is drawn against nobody$"#)]
fn is_drawn_against_nobody(world: &mut Competitions, name: String) {
    let id = player_named(world.competition(), world, &name).id().clone();
    assert_eq!(world.competition().drawn_against(&id, &world.told()), None);
}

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

#[then("the player has withdrawn")]
fn the_player_has_withdrawn(world: &mut Competitions) {
    assert!(world.player.as_ref().expect("a player").withdrawn());
}

#[then("the player has not withdrawn")]
fn the_player_has_not_withdrawn(world: &mut Competitions) {
    assert!(!world.player.as_ref().expect("a player").withdrawn());
}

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

#[then(
    regex = r#"^the player carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of (\d+)$"#
)]
fn the_player_carries_forward(world: &mut Competitions, count: String, number: u64) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), Some(number));
}

#[then(
    regex = r#"^the player carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
)]
fn the_player_carries_nothing_in(world: &mut Competitions, count: String) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), None);
}

#[then("the player is the same player in the competition they were")]
fn the_player_is_the_same_player_as_before(world: &mut Competitions) {
    let before = world.player_before.as_ref().expect("the player before");
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.id(), before.id());
    assert_eq!(player.tournament_player(), before.tournament_player());
    assert_eq!(player.order(), before.order());
}

#[then("they are the same player in the competition")]
fn they_are_the_same_player(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(true));
}

#[then("they are different players in the competition")]
fn they_are_different_players(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(false));
}

#[then("the player has no games")]
fn the_player_has_no_games_then(world: &mut Competitions) {
    assert!(!world.player_has_games);
}

// Restoring, moving and correcting games -------------------------------------------------------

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

#[when(regex = r#"^the game "([^"]*)" is restored by its id$"#)]
fn the_game_is_restored_by_its_id(world: &mut Competitions, written: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    world.ask(|competition, by, at| competition.restore_game(&game, &told, by, at));
}

#[when(regex = r#"^the game "([^"]*)" is archived by its id$"#)]
fn the_game_is_archived_by_its_id(world: &mut Competitions, written: String) {
    let game = GameId::from_str(&written).expect("a game id");
    let told = world.told();
    world.ask(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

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

// What a correction is to: the scores it gives, and the two players it gives where it names them.
struct Correction {
    names: Option<(String, String)>,
    won: String,
    lost: String,
}

// A correction's target as the feature writes it: "26 to 10", or "\"X\" beating \"Y\" 26 to 10".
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

// Corrects the game between two players to what `target` says. Where it names the players, the game
// is also known by them from then on, as the scenario names it so.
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
