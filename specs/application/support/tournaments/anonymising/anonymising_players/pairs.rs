//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`: a
//! side of a pair chosen, and the pair afterwards.

use crate::accounts::Accounts;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use cucumber::{given, then};

use super::chosen::team_player_chosen;

/// Chooses the `side` side of the player chosen last, which the step before chose.
fn side_chosen_last(world: &mut Accounts, side: &str) {
    let (_, chosen) = world
        .tournaments
        .players_chosen
        .last_mut()
        .expect("a player was chosen");
    chosen.side = Some(side.to_owned());
}

#[given(
    regex = r#"^the (first|second) side of "([^"]*)" of "([^"]*)" is chosen to be anonymised$"#
)]
async fn side_chosen(world: &mut Accounts, side: String, name: String, tournament: String) {
    world.choose(&name, &tournament).await;
    side_chosen_last(world, &side);
}

#[given(
    regex = r#"^the (first|second) side of the team's player "([^"]*)" of "([^"]*)" in "([^"]*)" is chosen to be anonymised$"#
)]
async fn side_of_team_player_chosen(
    world: &mut Accounts,
    side: String,
    name: String,
    team: String,
    tournament: String,
) {
    team_player_chosen(world, name, team, tournament).await;
    side_chosen_last(world, &side);
}

/// Checks the player found as `name` was found by the side the step says, or by neither.
///
/// # Panics
///
/// Where they were found by another, or no player called `name` was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" found to anonymise is said to be found by (its first|its second|neither) side$"#
)]
fn found_by_side(world: &mut Accounts, name: String, side: String) {
    let expected = match side.as_str() {
        "its first" => Some(PairSide::First),
        "its second" => Some(PairSide::Second),
        _ => None,
    };
    let found = world.found_called(&name);
    assert_eq!(found.side, expected, "{found:?}");
}

// The pair chosen as `name` in `tournament`, as the tournament has it now.
async fn pair_now(world: &Accounts, name: &str, tournament: &str) -> (String, String) {
    let read = world.tournament_called(tournament).await;
    let id = world.chosen_in(name, &read).player;
    let pair = read
        .players()
        .into_iter()
        .find(|player| player.id().value() == id)
        .unwrap_or_else(|| panic!("{tournament} no longer has {name}."));
    assert!(pair.anonymised(), "{pair:?}");
    (pair.name().as_str().to_owned(), id)
}

/// Checks the pair chosen as `name` is called by the anonymous name in place of one side and
/// `partner` in the other's, in whichever order the pair was.
///
/// # Panics
///
/// Where it is called anything else, or as `pair_now` says.
#[then(expr = "the pair that was {string} in {string} keeps the partner {string}")]
async fn pair_keeps_the_partner(
    world: &mut Accounts,
    name: String,
    tournament: String,
    partner: String,
) {
    let (called, id) = pair_now(world, &name, &tournament).await;
    let anonymous = anonymised_name_of(uuid_of(&id));
    assert!(
        called == format!("{anonymous} & {partner}")
            || called == format!("{partner} & {anonymous}"),
        "{called}"
    );
}

/// Checks the pair chosen as `name` is called by the anonymous name alone.
///
/// # Panics
///
/// Where it is called anything else, or as `pair_now` says.
#[then(expr = "the pair that was {string} in {string} is called by its id alone")]
async fn pair_called_by_id(world: &mut Accounts, name: String, tournament: String) {
    let (called, id) = pair_now(world, &name, &tournament).await;
    assert_eq!(called, anonymised_name_of(uuid_of(&id)));
}
