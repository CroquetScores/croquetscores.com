//! The steps of removing a competition's player, over the world of the application's features about
//! accounts and tournaments: removings sent through the mediator the application's tournaments are
//! stood up in, of the player the scenario names, or of a bye by its place or its order, in the
//! competition it names, in the tournament it asks about; and whether the competition has any games
//! left, read back from where it is kept. The competition a request asks about is found as
//! correcting one finds it, in `support/competitions/updating_competitions.rs`; who the competition
//! has is read back as entering a player reads it, in `support/competitions/entering_players.rs`;
//! and the player named is found as every request about a competition's player finds them, in
//! `support/competitions/competition_requests.rs`. Included by the steps of removing a
//! competition's player.
use croquetscores_application::operations::competitions::remove_player::RemovePlayer;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
    /// Sends the mediator, as `account`, a removal of `player` from `competition` of the tournament
    /// asked about, the bye at `bye_order` where it is one, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the tournament or the competition asked about cannot be found, as
    /// `tournament_asked_about` and `competition_to_update` say, no part of the application has
    /// been stood up, or sending the removal through the mediator panics, as `Mediator::send` says.
    async fn remove_the_competition_player(
        &mut self,
        account: &str,
        competition: &str,
        player: &str,
        bye_order: Option<i64>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        let command = RemovePlayer::new(
            account,
            &tournament,
            &written,
            player,
            bye_order,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Removes the player `name` from `competition` as the account registered at `address`, and expects
/// it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the player cannot be
/// found in `competition`, as `competition_player_written` says, the tournament or the competition
/// asked about cannot be found, as `tournament_asked_about` and `competition_to_update` say, no
/// part of the application has been stood up, or sending the removal through the mediator panics,
/// as `Mediator::send` says; or where the removal was refused.
#[given(expr = "{string} has removed the player {string} from {string}")]
async fn has_removed(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .remove_the_competition_player(account.value(), &competition, &player, None)
        .await;
    assert!(
        world.failure.is_none(),
        "Removing the player was refused with {:?}.",
        world.failure
    );
}

// Removing ---------------------------------------------------------------------------------------

/// Removes the player `name` from `competition` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the player cannot be
/// found in `competition`, as `competition_player_written` says, or the tournament or the
/// competition asked about cannot be found, as `tournament_asked_about` and `competition_to_update`
/// say, no part of the application has been stood up, or sending the removal through the mediator
/// panics, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} removes the player {string} in {string}"
)]
async fn removes(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .remove_the_competition_player(account.value(), &competition, &player, None)
        .await;
}

/// Removes the player `name` from `competition` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the player cannot be found in `competition`, as
/// `competition_player_written` says, or the tournament or the competition asked about cannot be
/// found, as `tournament_asked_about` and `competition_to_update` say, no part of the application
/// has been stood up, or sending the removal through the mediator panics, as `Mediator::send` says.
#[when(expr = "the reader signed in to that account removes the player {string} in {string}")]
async fn that_account_removes(world: &mut Accounts, name: String, competition: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .remove_the_competition_player(&account, &competition, &player, None)
        .await;
}

// A player's id of the right kind, which the competition has never had.
/// Removes a player `competition` has never had, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// removal through the mediator panics, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} removes a player the competition {string} does not have"
)]
async fn removes_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = CompetitionPlayerId::mint().to_string();
    world
        .remove_the_competition_player(account.value(), &competition, &player, None)
        .await;
}

/// Removes the player written as `written` from `competition`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// removal through the mediator panics, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} removes the player written as {string} in {string}"
)]
async fn removes_one_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .remove_the_competition_player(account.value(), &competition, &written, None)
        .await;
}

// The bye at a place, named by its order there, as a page names the bye it shows at that place.
/// Removes the bye at `place` in `competition`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, `competition` cannot
/// be read back as `competition_as_kept` says, `place` is not a place a scenario says,
/// `competition` has no player at that place or the one there is not a bye, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// removal through the mediator panics, as `Mediator::send` says. Otherwise never in practice: only
/// where `Competition::all_players`, `CompetitionPlayer::is_bye` or `CompetitionPlayerId::bye`
/// does, and each says why it does not.
#[when(
    expr = "the reader signed in to the account for {string} removes the bye in the {word} place of {string}"
)]
async fn removes_the_bye_at(
    world: &mut Accounts,
    address: String,
    place: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    let holder = world
        .competition_as_kept(&competition)
        .await
        .all_players()
        .into_iter()
        .nth(round_index(&place))
        .unwrap_or_else(|| panic!("{competition} has no {place} player."));
    assert!(
        holder.is_bye(),
        "The {place} place of {competition} is not a bye's."
    );
    let bye = CompetitionPlayerId::bye().to_string();
    world
        .remove_the_competition_player(account.value(), &competition, &bye, Some(holder.order()))
        .await;
}

/// Removes the bye with the order `order` in `competition`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// removal through the mediator panics, as `Mediator::send` says. Otherwise never in practice: only
/// where `CompetitionPlayerId::bye` does, and it says why it does not.
#[when(
    expr = "the reader signed in to the account for {string} removes the bye with the order {int} in {string}"
)]
async fn removes_the_bye_with_order(
    world: &mut Accounts,
    address: String,
    order: i64,
    competition: String,
) {
    let account = world.account_id_for(&address);
    let bye = CompetitionPlayerId::bye().to_string();
    world
        .remove_the_competition_player(account.value(), &competition, &bye, Some(order))
        .await;
}

/// Removes a bye from `competition` without saying its order, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament or
/// the competition asked about cannot be found, as `tournament_asked_about` and
/// `competition_to_update` say, no part of the application has been stood up, or sending the
/// removal through the mediator panics, as `Mediator::send` says. Otherwise never in practice: only
/// where `CompetitionPlayerId::bye` does, and it says why it does not.
#[when(
    expr = "the reader signed in to the account for {string} removes a bye with no order in {string}"
)]
async fn removes_a_bye_with_no_order(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    let bye = CompetitionPlayerId::bye().to_string();
    world
        .remove_the_competition_player(account.value(), &competition, &bye, None)
        .await;
}

// What came of it --------------------------------------------------------------------------------

// Archived games among them, which a player removed takes with them.
/// Checks `competition` has no games, archived or not.
///
/// # Panics
///
/// Where `competition` cannot be read back, as `competition_as_kept` says, or it has games.
#[then(expr = "the competition {string} has no games")]
async fn has_no_games(world: &mut Accounts, competition: String) {
    assert!(
        world
            .competition_as_kept(&competition)
            .await
            .games()
            .is_empty(),
        "{competition} has games."
    );
}
