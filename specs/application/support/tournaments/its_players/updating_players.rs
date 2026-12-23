//! The steps of correcting a tournament's player, over the world of the application's features
//! about accounts and tournaments: updates sent through the mediator the application's tournaments
//! are stood up in, of the player the scenario names in the tournament it looks at, saying the
//! player again as they are but for what the scenario says the update changes, and the player
//! updated, read back from where the tournament is kept. Correcting a team's player says what its
//! update changes in the same words, in `support/tournaments/its_teams/updating_team_players.rs`;
//! no feature includes both. Included by the steps of correcting a tournament's player.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::its_players::add_player::PlayerRequest;
use croquetscores_application::operations::tournaments::its_players::update_player::UpdatePlayer;
use croquetscores_domain::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerId};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, PlayerSaid, Said};

impl Accounts {
    /// The player called `name` as they are, with what the scenario says the update changes. Where
    /// the player asked about is written as the scenario says, or the tournament is one there is
    /// not, there is nobody to read, so the player is said as the update says, and by the name the
    /// scenario gave otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the application's tournaments are not stood up or
    /// cannot be read, or no player is named and the update does not say what it calls the player.
    async fn player_update_of(&self, name: Option<&str>) -> PlayerRequest {
        let looked_at = self.tournament_looked_at();
        let found = match (&self.tournaments.player_written_as, name) {
            (None, Some(name)) => self
                .tournaments_keeping()
                .tournament(&looked_at)
                .await
                .and_then(|tournament| {
                    tournament
                        .players()
                        .into_iter()
                        .find(|player| player.name().as_str() == name)
                        .cloned()
                }),
            _ => None,
        };
        let said = &self.tournaments.player_update;
        let kept = |read: fn(&TournamentPlayer) -> Option<String>| found.as_ref().and_then(read);
        PlayerRequest {
            name: said.name.clone().unwrap_or_else(|| {
                found.as_ref().map_or_else(
                    // A player asked about that is not read must be named by the update, or it
                    // would be refused for the name rather than for what the scenario means.
                    || {
                        name.expect("The update names nobody: say what it calls the player.")
                            .to_owned()
                    },
                    |player| player.name().to_string(),
                )
            }),
            representing: said
                .representing
                .clone()
                .or_else(|| kept(|player| player.representing().map(ToOwned::to_owned))),
            handicap: said
                .handicap
                .clone()
                .or_else(|| kept(|player| player.handicap().map(ToOwned::to_owned))),
            flag: said
                .flag
                .clone()
                .or_else(|| kept(|player| player.flag().map(ToString::to_string))),
            world_ranking_name: said.world_ranking_name.clone().or_if_unsaid(|| {
                kept(|player| player.world_ranking_name().map(ToString::to_string))
            }),
            // Said only where the scenario says it, as a dialog sends it only where it was
            // chosen.
            world_ranking_player_id: said.world_ranking_player_id.clone(),
        }
    }

    /// Sends an update of the player `name`, or of the one the scenario said is asked about, from
    /// the account written as `account`, noting the player updated where it was not refused.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament, the tournament has no player called `name`, nothing
    /// says what the player is called, as `player_update_of` says, or the mediator panics on the
    /// update. Where `player_asked_about` does, as it says.
    async fn update_the_player(&mut self, account: &str, name: Option<&str>) {
        let tournament = self.tournament_asked_about().await;
        let details = self.player_update_of(name).await;
        let player = self.player_asked_about(name).await;
        let command = UpdatePlayer::new(account, &tournament, &player, details, self.moment());
        let outcome = self.mediator().send(command).await;
        // Only an update that was not refused has a player updated to read back.
        self.tournaments.player_updated = self
            .answered_or_refused(outcome)
            .and_then(|()| TournamentPlayerId::from_str(&player).ok());
    }

    /// The player the last update updated, read back from where the tournament is kept.
    ///
    /// # Panics
    ///
    /// Where no update was sent or the last was refused, the scenario looks at no tournament or
    /// nothing is kept of it, or the tournament does not have the player updated.
    async fn the_player_updated(&self) -> TournamentPlayer {
        let id = self
            .tournaments
            .player_updated
            .clone()
            .unwrap_or_else(|| panic!("No player was updated: {:?}", self.failure));
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| *player.id() == id)
            .cloned()
            .expect("The tournament does not have the player updated.")
    }
}

// What the next update is to change --------------------------------------------------------------

#[given(expr = "the update calls the player {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.player_update.name = Some(name);
}

#[given(expr = "the update has the player represent {string}")]
fn update_has_represent(world: &mut Accounts, representing: String) {
    world.tournaments.player_update.representing = Some(representing);
}

#[given(expr = "the update gives the player the handicap {string}")]
fn update_gives_handicap(world: &mut Accounts, handicap: String) {
    world.tournaments.player_update.handicap = Some(handicap);
}

#[given(expr = "the update has the player fly the flag {string}")]
fn update_has_fly(world: &mut Accounts, flag: String) {
    world.tournaments.player_update.flag = Some(flag);
}

#[given(expr = "the update gives the player the world ranking name {string}")]
fn update_gives_world_ranking_name(world: &mut Accounts, name: String) {
    world.tournaments.player_update.world_ranking_name = Said::Value(name);
}

#[given(expr = "the update gives the player no world ranking name")]
fn update_gives_no_world_ranking_name(world: &mut Accounts) {
    world.tournaments.player_update.world_ranking_name = Said::Nothing;
}

// Updating ---------------------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. What it changed is then the player as they are, so the next update says only what
// the scenario goes on to say.
/// Updates the player `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_player` says.
#[given(expr = "{string} has updated the player {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_player(account.value(), Some(&name)).await;
    assert_eq!(world.failure, None, "Updating the player was refused.");
    world.tournaments.player_update = PlayerSaid::default();
}

/// Updates the player `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_player` says.
#[when(expr = "the reader signed in to the account for {string} updates the player {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_player(account.value(), Some(&name)).await;
}

/// The player the scenario said is asked about, written as it said.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_player` says, which here is also where the update does not say what it
/// calls the player.
#[when(expr = "the reader signed in to the account for {string} updates the player asked about")]
async fn updates_the_one_asked_about(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.update_the_player(account.value(), None).await;
}

/// Updates the player `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as `update_the_player`
/// says.
#[when(expr = "the reader signed in to that account updates the player {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_player(&account, Some(&name)).await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks what the player updated is called.
///
/// # Panics
///
/// Where they are called something else, or no player was updated, as `the_player_updated` says.
#[then(expr = "the player updated is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_updated().await.name().as_str(), name);
}

/// Checks whom the player updated represents.
///
/// # Panics
///
/// Where they represent anyone else or nobody, or no player was updated, as `the_player_updated`
/// says.
#[then(expr = "the player updated represents {string}")]
async fn represents(world: &mut Accounts, representing: String) {
    assert_eq!(
        world.the_player_updated().await.representing(),
        Some(representing.as_str())
    );
}

/// Checks the handicap of the player updated.
///
/// # Panics
///
/// Where they have another handicap or none, or no player was updated, as `the_player_updated`
/// says.
#[then(expr = "the player updated has the handicap {string}")]
async fn has_the_handicap(world: &mut Accounts, handicap: String) {
    assert_eq!(
        world.the_player_updated().await.handicap(),
        Some(handicap.as_str())
    );
}

/// Checks the flag the player updated flies.
///
/// # Panics
///
/// Where they fly another flag or none, or no player was updated, as `the_player_updated` says.
#[then(expr = "the player updated flies the flag {string}")]
async fn flies_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(
        world
            .the_player_updated()
            .await
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the world ranking name of the player updated.
///
/// # Panics
///
/// Where they have another world ranking name or none, or no player was updated, as
/// `the_player_updated` says.
#[then(expr = "the player updated has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_player_updated()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

/// Checks the player updated is tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where they are tied to another world ranking player or to nobody, or as `the_player_updated` says.
#[then(expr = "the player updated is tied to the world ranking player whose id is {string}")]
async fn is_tied_to(world: &mut Accounts, id: String) {
    assert_eq!(
        world.the_player_updated().await.world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks the slug of the player updated.
///
/// # Panics
///
/// Where they have another slug, or no player was updated, as `the_player_updated` says.
#[then(expr = "the player updated has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_player_updated().await.slug().to_string(), slug);
}

/// Where a page shows the rule last named: beside the player's fields, which an update, as an
/// adding, calls the player.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about fields other than the
/// player's.
#[then(expr = "that rule is about the player's fields")]
fn about_the_player(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["player"]);
}
