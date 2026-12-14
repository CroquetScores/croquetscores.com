//! The steps of `competition.steps.rs` about a competition's games: adding, archiving,
//! withdrawing, restoring, moving and correcting them, and what the competition holds of them
//! after.
//!
//! A game is known by its two players, as the scenario added it. The scores a step writes after
//! them are for whoever reads the feature, so a step that does not add, correct or check them
//! matches them without capturing them.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionPlayerId, GameId};
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use super::{Competitions, direction_named};

/// The game's id written `written`, as a step that names a game by its id gives it.
///
/// # Panics
///
/// Where `written` is not a game's id.
fn written_game_id(written: &str) -> GameId {
    GameId::from_str(written).expect("a game id")
}

/// Adds the game of `winner` beating `loser` `won` to `lost` to the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `winner`
/// or `loser`, or `won` or `lost` does not begin with a digit; or where the competition refuses the
/// game or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) was added to it$"#)]
fn the_game_was_added_to_it(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game = world.new_game_id(&winner, &loser);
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is added$"#)]
fn the_game_is_added(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game = world.new_game_id(&winner, &loser);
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game of "([^"]*)" beating a bye (\S+) to (\S+) is added$"#)]
fn the_game_is_added_beating_a_bye(
    world: &mut Competitions,
    winner: String,
    won: String,
    lost: String,
) {
    let game = world.new_game_id(&winner, "a bye");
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

/// Archives the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to archive it or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was archived$"#)]
fn the_game_was_archived(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is archived$"#)]
fn the_game_is_archived(world: &mut Competitions, winner: String, loser: String) {
    let game = world.game_id(&winner, &loser);
    let told = world.told();
    world.ask(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

/// Asks the competition to archive the game whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a game's id, or the competition cannot be rebuilt, as `Competitions::ask`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game "([^"]*)" is archived by its id$"#)]
fn the_game_is_archived_by_its_id(world: &mut Competitions, written: String) {
    let game = written_game_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.archive_game(&game, &told, by, at));
}

/// Withdraws the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to withdraw it or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was withdrawn$"#)]
fn the_game_was_withdrawn(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is withdrawn$"#)]
fn the_game_is_withdrawn(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the withdrawal of the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was reversed$"#
)]
fn the_games_withdrawal_was_reversed(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the withdrawal of the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is reversed$"#
)]
fn the_games_withdrawal_is_reversed(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the withdrawal of the game "([^"]*)" is reversed by its id$"#)]
fn the_games_withdrawal_is_reversed_by_its_id(world: &mut Competitions, written: String) {
    let game = written_game_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_game_withdrawal(&game, &told, by, at));
}

/// Restores the game of `winner` beating `loser`, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to restore it or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was restored$"#)]
fn the_game_was_restored(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is restored$"#)]
fn the_game_is_restored(world: &mut Competitions, winner: String, loser: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game "([^"]*)" is restored by its id$"#)]
fn the_game_is_restored_by_its_id(world: &mut Competitions, written: String) {
    let game = written_game_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.restore_game(&game, &told, by, at));
}

/// Moves the game of `winner` beating `loser` up or down, as the competition's history.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, or where the competition refuses
/// to move it or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was moved (up|down)$"#
)]
fn the_game_was_moved(world: &mut Competitions, winner: String, loser: String, direction: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is moved (up|down)$"#
)]
fn the_game_is_moved(world: &mut Competitions, winner: String, loser: String, direction: String) {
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game "([^"]*)" is moved (up|down) by its id$"#)]
fn the_game_is_moved_by_its_id(world: &mut Competitions, written: String, direction: String) {
    let game = written_game_id(&written);
    let told = world.told();
    let direction = direction_named(&direction);
    world.ask(|competition, by, at| competition.move_game(&game, direction, &told, by, at));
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
    let players = correction.names.as_ref().map(|(winner, loser)| {
        (
            world.player_id_or_new(winner),
            world.player_id_or_new(loser),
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) was corrected to (.+)$"#
)]
fn the_game_was_corrected_to(
    world: &mut Competitions,
    winner: String,
    loser: String,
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is corrected to (.+)$"#
)]
fn the_game_is_corrected_to(
    world: &mut Competitions,
    winner: String,
    loser: String,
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the game "([^"]*)" is corrected to (\S+) to (\S+) by its id$"#)]
fn the_game_is_corrected_by_its_id(
    world: &mut Competitions,
    written: String,
    won: String,
    lost: String,
) {
    let game = written_game_id(&written);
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

/// Checks that the competition has `count` games.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of games.
#[then(regex = r"^the competition has (\d+) games?$")]
fn the_competition_has_games(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().games().len(), count);
}

/// Checks whether the competition's game of `winner` beating `loser` is withdrawn, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it is
/// withdrawn is not as `state` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is (withdrawn|not withdrawn)$"#
)]
fn the_competitions_game_is_withdrawn(
    world: &mut Competitions,
    winner: String,
    loser: String,
    state: String,
) {
    let withdrawn = world
        .game_of(&winner, &loser)
        .expect("the competition has the game")
        .withdrawn();
    assert_eq!(withdrawn, state == "withdrawn");
}

/// Checks whether the competition's game of `winner` beating `loser` counts, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it counts is
/// not as `state` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) (counts|counts for nothing)$"#
)]
fn the_competitions_game_counts(
    world: &mut Competitions,
    winner: String,
    loser: String,
    state: String,
) {
    let game = world
        .game_of(&winner, &loser)
        .expect("the game is the competition's");
    let told = world.told();
    let competition = world.competition();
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the game of "([^"]*)" beating "([^"]*)" counts$"#)]
fn the_game_counts(world: &mut Competitions, winner: String, loser: String) {
    let game = world
        .game_of(&winner, &loser)
        .expect("the game is the competition's");
    let told = world.told();
    let competition = world.competition();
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition has the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#)]
fn the_competition_has_the_game(
    world: &mut Competitions,
    winner: String,
    loser: String,
    won: String,
    lost: String,
) {
    let game = world
        .game_of(&winner, &loser)
        .expect("the competition has the game");
    assert_eq!(
        (
            game.winner_score().to_string(),
            game.loser_score().to_string()
        ),
        (won, lost)
    );
}

/// Checks whether the competition's game of `winner` beating `loser` is archived, as `state` says.
///
/// # Panics
///
/// Where the scenario added no game of `winner` beating `loser`, the scenario has not rebuilt or
/// asked the competition, or the competition does not have the game; or where whether it is
/// archived is not as `state` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's game of "([^"]*)" beating "([^"]*)" (?:\S+) to (?:\S+) is (archived|not archived)$"#
)]
fn the_competitions_game_is_archived(
    world: &mut Competitions,
    winner: String,
    loser: String,
    state: String,
) {
    let archived = world
        .game_of(&winner, &loser)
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's first game is of "([^"]*)" beating "([^"]*)"$"#)]
fn the_competitions_first_game_is_of(world: &mut Competitions, winner: String, loser: String) {
    let winner_id = world.competition_player_id(&winner);
    let loser_id = world.competition_player_id(&loser);
    let first = world
        .competition()
        .games()
        .first()
        .expect("the competition has a game");
    assert_eq!(first.winner(), &winner_id);
    assert_eq!(first.loser(), &loser_id);
}
