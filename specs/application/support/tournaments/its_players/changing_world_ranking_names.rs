//! The steps of changing a tournament player's world ranking name, over the world of the
//! application's features about accounts and tournaments: changings sent through the mediator the
//! application's tournaments are stood up in, of the player the scenario last added unless it said
//! otherwise, in the tournament it looks at. What came of them is read by adding a player's steps,
//! in `support/tournaments/its_players/adding_players.rs`, which read the player added back.
//! Included by the steps of changing a player's world ranking name, and of changing a team
//! player's, which say what the name is to be with them.
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::ChangePlayerWorldRankingName;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Changes, as `account`, the world ranking name of the player the scenario last added, unless
    /// it wrote another, to the one it said, or "Samuel Someone" where it said none.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, or neither wrote a player
    /// nor added one; where the tournament it looks at cannot be read; or where sending the
    /// changing panics, as `Mediator::send` says.
    async fn change_the_world_ranking_name(&mut self, account: &str) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        let player = self
            .tournaments
            .player_written_as
            .clone()
            .unwrap_or_else(|| {
                self.tournaments
                    .player_added
                    .as_ref()
                    .expect("No player has been added.")
                    .value()
                    .to_owned()
            });
        let name = self
            .tournaments
            .world_ranking_name_said
            .clone()
            .unwrap_or_else(|| "Samuel Someone".to_owned());
        // Counted where there is a tournament to count, so that what the request leaves recorded
        // can be told from what was there before.
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let command =
            ChangePlayerWorldRankingName::new(account, &tournament, &player, &name, self.moment())
                .tied_to(self.tournaments.world_ranking_player_said.clone());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// What is asked -----------------------------------------------------------------------------------

// Said here, where both a tournament's players' and a team's players' changes are described, so
// that it is one step whichever is changed.
#[given(expr = "the change ties the player to the world ranking player whose id is {string}")]
fn the_change_ties_the_player_to(world: &mut Accounts, id: String) {
    world.tournaments.world_ranking_player_said = Some(id);
}

#[given(expr = "the world ranking name is to be {string}")]
fn is_to_be(world: &mut Accounts, name: String) {
    world.tournaments.world_ranking_name_said = Some(name);
}

/// A player's id of the right kind, which the tournament has never had.
#[given(expr = "the player asked about is one there is not")]
fn player_there_is_not(world: &mut Accounts) {
    world.tournaments.player_written_as = Some(TournamentPlayerId::mint().value().to_owned());
}

#[given(expr = "the player asked about is written as {string}")]
fn player_written_as(world: &mut Accounts, written: String) {
    world.tournaments.player_written_as = Some(written);
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Changes, as the account at `address`, the player's world ranking name.
///
/// # Panics
///
/// Where the changing is refused, `address` is not an email address or no account was registered at
/// it, or changing panics, as `Accounts::change_the_world_ranking_name` says.
#[given(
    expr = "the reader signed in to the account for {string} has changed the player's world ranking name"
)]
async fn has_changed(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.change_the_world_ranking_name(account.value()).await;
    assert_eq!(world.failure, None, "Changing it was refused.");
}

// Changing ---------------------------------------------------------------------------------------

/// Changes, as the account at `address`, the player's world ranking name.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or changing panics,
/// as `Accounts::change_the_world_ranking_name` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the player's world ranking name"
)]
async fn changes(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.change_the_world_ranking_name(account.value()).await;
}

/// Changes, as the account taken hold of, the player's world ranking name.
///
/// # Panics
///
/// Where no account has been taken hold of, or changing panics, as
/// `Accounts::change_the_world_ranking_name` says.
#[when(expr = "the reader signed in to that account changes the player's world ranking name")]
async fn that_account_changes(world: &mut Accounts) {
    let account = world.account_held();
    world.change_the_world_ranking_name(&account).await;
}

/// Changes, as the account written as `written`, the player's world ranking name.
///
/// # Panics
///
/// Where changing panics, as `Accounts::change_the_world_ranking_name` says.
#[when(
    expr = "the reader signed in to the account written as {string} changes the player's world ranking name"
)]
async fn the_account_written_as_changes(world: &mut Accounts, written: String) {
    world.change_the_world_ranking_name(&written).await;
}
