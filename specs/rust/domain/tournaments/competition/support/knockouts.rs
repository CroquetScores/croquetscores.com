//! The steps of `competition.steps.rs` about a knockout: drawing players into its places, the
//! losers a losers knockout takes from another's rounds, the games already played in it, and its
//! matches as those games have played them out.

use croquetscores_domain::events::{CompetitionGameAdded, Event};
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, Side, is_player};
use cucumber::{given, then, when};

use super::{Competitions, place_named, player_named};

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

/// Enters the tournament player called `name` after every player and bye the competition has, as
/// its history.
///
/// # Panics
///
/// Where the competition refuses to enter them or cannot be rebuilt, as `Competitions::happened`
/// says. Otherwise never in practice: only where `Competition::order_after_every_player` does, and
/// it says why it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^"([^"]*)" is drawn in the next place$"#)]
fn is_drawn_in_the_next_place(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.happened(|competition, by, at| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "the order after a scenario's few players is far below 2^53, which a float holds exactly"
        )]
        let order = competition.order_after_every_player() as f64;
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Enters a bye as the loser in the place named `place`, as the competition's history.
///
/// # Panics
///
/// Where the competition refuses to enter it or cannot be rebuilt, as `Competitions::happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^a bye was entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_was_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = i64::from(place_named(&place));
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^a bye is entered as the loser in the (first|second|third|fourth|fifth) place$")]
fn a_bye_is_entered_as_the_loser(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = i64::from(place_named(&place));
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the loser "([^"]*)" was entered in the (first|second|third|fourth|fifth) place$"#
)]
fn the_loser_was_entered_in_the_place(world: &mut Competitions, name: String, place: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    let place = i64::from(place_named(&place));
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the loser "([^"]*)" is entered in the (first|second|third|fourth|fifth) place$"#
)]
fn the_loser_is_entered_in_the_place(world: &mut Competitions, name: String, place: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    let place = i64::from(place_named(&place));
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^the (first|second|third|fourth|fifth) place is cleared$")]
fn the_place_is_cleared(world: &mut Competitions, place: String) {
    let told = world.told();
    let place = i64::from(place_named(&place));
    world.ask(|competition, by, at| competition.clear_loser(place, &told, by, at));
}

/// A game already played in a knockout, as a scenario's history: it is recorded as it was, since
/// the draw it was played in may not yet be filled as the knockout's rules would have it.
///
/// # Panics
///
/// Where the competition is not a test and either cannot be rebuilt, as `Competitions::rebuilt`
/// says, or has no player of the tournament player called `winner` or `loser`; or where the
/// scenario's moment cannot be a date, as `Competitions::at` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^"([^"]*)" beat "([^"]*)" in the knockout$"#)]
fn beat_in_the_knockout(world: &mut Competitions, winner: String, loser: String) {
    let game = world.new_game_id(&winner, &loser);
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

/// Checks that the side named `which` of the knockout's first match is as `what` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where the side is not as `what` says, as `assert_side` says, or the domain panics working out
/// the matches, which `Competition::knockout_matches` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) side of the first match is (nobody|not yet known|"[^"]*")$"#)]
fn the_side_of_the_first_match_is(world: &mut Competitions, which: String, what: String) {
    let matches = world.competition().knockout_matches(&world.told());
    let first = matches.first().expect("a match in the first round");
    assert_side(world, &first.sides[usize::from(place_named(&which))], &what);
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the loser of the (first|second) match of the first round is (nobody|not yet known|"[^"]*")$"#
)]
fn the_loser_of_the_first_round_is(world: &mut Competitions, which: String, what: String) {
    let losers = world.competition().losers_of_round(0, &world.told());
    assert_side(world, &losers[usize::from(place_named(&which))], &what);
}

/// Checks that the knockout is won by the tournament player called `name`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the knockout has no match; or
/// where its last match is not won by `name`, as `assert_side` says, or the domain panics working
/// out the matches, which `Competition::knockout_matches` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^"([^"]*)" is drawn against "([^"]*)"$"#)]
fn is_drawn_against(world: &mut Competitions, name: String, other: String) {
    let id = player_named(world.competition(), world, &name).id();
    let other_id = player_named(world.competition(), world, &other).id();
    assert_eq!(
        world
            .competition()
            .drawn_against(id, &world.told())
            .as_ref(),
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^"([^"]*)" is drawn against nobody$"#)]
fn is_drawn_against_nobody(world: &mut Competitions, name: String) {
    let id = player_named(world.competition(), world, &name).id();
    assert_eq!(world.competition().drawn_against(id, &world.told()), None);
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^"([^"]*)" goes through their match with "([^"]*)"$"#)]
fn goes_through_their_match_with(world: &mut Competitions, name: String, other: String) {
    let id = player_named(world.competition(), world, &name).id();
    let other_id = player_named(world.competition(), world, &other).id();
    let matches = world.competition().knockout_matches(&world.told());
    let found = matches
        .iter()
        .find(|found| {
            found.sides.iter().any(|side| is_player(side, id))
                && found.sides.iter().any(|side| is_player(side, other_id))
        })
        .expect("they are drawn to meet in the knockout");
    assert!(
        is_player(&found.winner, id),
        "{name} does not go through their match with {other}"
    );
}
