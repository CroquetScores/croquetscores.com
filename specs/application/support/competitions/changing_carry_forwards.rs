//! The steps of changing what a competition's player carries forward, over the world of the
//! application's features about accounts and tournaments: the counts the scenario gives, one at a
//! time; changings sent through the mediator the application's tournaments are stood up in, of the
//! player the scenario names, in the competition it names, in the tournament it asks about; and
//! what the player carries forward, read back from where the competition is kept. The player named,
//! and whether the competition recorded anything more, are found as every request about a
//! competition's player finds them, in `support/competitions/competition_requests.rs`, and the
//! competition a request asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`. Included by the steps of changing a carry
//! forward.
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForward;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::validation::Field;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::about;

/// The count a scenario names, in the words a manager reads beside it.
///
/// # Panics
///
/// Where `words` are not a count a carry forward has.
pub(crate) fn count_called(words: &str) -> CarryForwardCount {
    match words {
        "match wins" => CarryForwardCount::MatchWins,
        "match losses" => CarryForwardCount::MatchLosses,
        "game wins" => CarryForwardCount::GameWins,
        "game losses" => CarryForwardCount::GameLosses,
        "hoops for" => CarryForwardCount::HoopsFor,
        "hoops against" => CarryForwardCount::HoopsAgainst,
        "net SF%" => CarryForwardCount::NetSf,
        _ => panic!("{words} is not a count a carry forward has."),
    }
}

fn set(counts: &mut CarryForwardCounts, count: CarryForwardCount, value: f64) {
    let slot = match count {
        CarryForwardCount::MatchWins => &mut counts.match_wins,
        CarryForwardCount::MatchLosses => &mut counts.match_losses,
        CarryForwardCount::GameWins => &mut counts.game_wins,
        CarryForwardCount::GameLosses => &mut counts.game_losses,
        CarryForwardCount::HoopsFor => &mut counts.hoops_for,
        CarryForwardCount::HoopsAgainst => &mut counts.hoops_against,
        CarryForwardCount::NetSf => &mut counts.net_sf,
    };
    *slot = Some(value);
}

impl Accounts {
    // Sent with the counts the scenario gave, which are then forgotten, so that the next changing
    // says its own.
    /// Changes, as `account`, what `player` carries forward in the competition `competition`.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, the application's
    /// tournaments are not stood up or cannot be read, the
    /// tournament has no competition called `competition`, or sending the changing panics, as
    /// `Mediator::send` says.
    async fn change_the_carry_forward(&mut self, account: &str, competition: &str, player: &str) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let counts = std::mem::take(&mut self.tournaments.carry_forward_said);
        let command = ChangeCarryForward::new(
            account,
            &tournament,
            &written,
            player,
            counts,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// What the player `name` carries forward in `count` in the competition `competition`.
    ///
    /// # Panics
    ///
    /// As `Accounts::competitor_as_kept` does: where the tournament has no player called `name` or
    /// no competition called `competition`, `name` is not in it, or the tournament cannot be read.
    async fn carried_forward(
        &self,
        competition: &str,
        name: &str,
        count: CarryForwardCount,
    ) -> Option<i64> {
        self.competitor_as_kept(competition, name)
            .await
            .carry_forward()
            .of(count)
    }
}

// What is to be carried forward --------------------------------------------------------------------

/// Says the next changing gives `count` of `value`.
///
/// # Panics
///
/// Where `count` is not a count a carry forward has.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the carry forward is to have (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?[0-9]+(?:\.[0-9]+)?)$"
)]
fn is_to_have(world: &mut Accounts, count: String, value: f64) {
    set(
        &mut world.tournaments.carry_forward_said,
        count_called(&count),
        value,
    );
}

// Not refused: a scenario that says it was done is not about whether it could be.
/// Changes, as the account at `address`, what `name` carries forward in `count` alone.
///
/// # Panics
///
/// Where the changing is refused, `address` is not an email address or no account was registered at
/// it, or changing it panics, as `Accounts::change_the_carry_forward` says; or where the tournament
/// is kept and has no player called `name`, no competition called `competition`, or `name` is not
/// in it.
#[given(
    regex = r#"^"([^"]*)" has given the player "([^"]*)" in "([^"]*)" a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against) of ([0-9]+)$"#
)]
async fn has_given(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
    count: String,
    value: f64,
) {
    // Given alone, and the counts the scenario has said so far kept for the changing it says.
    let mut counts = CarryForwardCounts::default();
    set(&mut counts, count_called(&count), value);
    let said = std::mem::replace(&mut world.tournaments.carry_forward_said, counts);
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .change_the_carry_forward(account.value(), &competition, &player)
        .await;
    assert!(
        world.failure.is_none(),
        "Changing the carry forward was refused with {:?}.",
        world.failure
    );
    world.tournaments.carry_forward_said = said;
}

// Changing it ----------------------------------------------------------------------------------------

/// Changes, as the account at `address`, what `name` carries forward in `competition`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or changing it
/// panics, as `Accounts::change_the_carry_forward` says; or where the tournament is kept and has no
/// player called `name`, no competition called `competition`, or `name` is not in it.
#[when(
    expr = "the reader signed in to the account for {string} changes the carry forward of the player {string} in {string}"
)]
async fn changes(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .change_the_carry_forward(account.value(), &competition, &player)
        .await;
}

/// Changes, as the account taken hold of, what `name` carries forward in `competition`.
///
/// # Panics
///
/// Where no account has been taken hold of, or changing it panics, as
/// `Accounts::change_the_carry_forward` says; or where the tournament is kept and has no player
/// called `name`, no competition called `competition`, or `name` is not in it.
#[when(
    expr = "the reader signed in to that account changes the carry forward of the player {string} in {string}"
)]
async fn that_account_changes(world: &mut Accounts, name: String, competition: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .change_the_carry_forward(&account, &competition, &player)
        .await;
}

/// A player's id of the right kind, which the competition has never had.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or changing it
/// panics, as `Accounts::change_the_carry_forward` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the carry forward of a player the competition {string} does not have"
)]
async fn changes_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = CompetitionPlayerId::mint().to_string();
    world
        .change_the_carry_forward(account.value(), &competition, &player)
        .await;
}

/// Changes, as the account at `address`, what the player written as `written` carries forward.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or changing it
/// panics, as `Accounts::change_the_carry_forward` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the carry forward of the player written as {string} in {string}"
)]
async fn changes_one_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .change_the_carry_forward(account.value(), &competition, &written)
        .await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks the player `name` carries forward `count` of `value` in `competition`.
///
/// # Panics
///
/// Where they carry forward another value or nothing, `count` is not a count a carry forward
/// has, or the player cannot be found, as `Accounts::competitor_as_kept` says.
#[then(
    regex = r#"^the player "([^"]*)" in "([^"]*)" carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?[0-9]+)$"#
)]
async fn carries_forward(
    world: &mut Accounts,
    name: String,
    competition: String,
    count: String,
    value: i64,
) {
    assert_eq!(
        world
            .carried_forward(&competition, &name, count_called(&count))
            .await,
        Some(value)
    );
}

/// Checks the player `name` carries forward nothing in `count` in `competition`.
///
/// # Panics
///
/// Where they carry forward something in it, `count` is not a count a carry forward has, or the
/// player cannot be found, as `Accounts::competitor_as_kept` says.
#[then(
    regex = r#"^the player "([^"]*)" in "([^"]*)" carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
async fn carries_nothing_in(
    world: &mut Accounts,
    name: String,
    competition: String,
    count: String,
) {
    assert_eq!(
        world
            .carried_forward(&competition, &name, count_called(&count))
            .await,
        None
    );
}

/// Checks the player `name` carries nothing forward in `competition`.
///
/// # Panics
///
/// Where they carry something forward, or the player cannot be found, as
/// `Accounts::competitor_as_kept` says.
#[then(expr = "the player {string} in {string} carries nothing forward")]
async fn carries_nothing(world: &mut Accounts, name: String, competition: String) {
    assert!(
        !world
            .competitor_as_kept(&competition, &name)
            .await
            .carry_forward()
            .carries_anything(),
        "{name} carries something forward in {competition}."
    );
}

/// Checks the rule last named is about the carry forward's `count`.
///
/// # Panics
///
/// Where no rule has been named yet, the rule last named is about something else, or `count` is
/// not a count a carry forward has.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^that rule is about the carry forward's (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"
)]
fn about_the_count(world: &mut Accounts, count: String) {
    about(world, count_called(&count).name());
}
