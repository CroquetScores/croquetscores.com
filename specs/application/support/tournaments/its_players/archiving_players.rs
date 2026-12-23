//! The steps of archiving a tournament's player, over the world of the application's features about
//! accounts and tournaments: archivings sent through the mediator the application's tournaments are
//! stood up in, of the player the scenario names in the tournament it looks at, and whether the
//! player is archived, read back from where it is kept. Whether the player is in a competition is
//! asked by the steps of entering players, which each feature here includes too. Included by the
//! steps of each feature that archives a tournament's player, or asks whether one is.
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayer;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the archiving of the tournament's player `name` as the account written as `account`,
    /// and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote the tournament's id nor looks at a tournament, the scenario
    /// wrote no player's id and the tournament looked at is kept and has no player called `name`,
    /// the application's tournaments are not stood up or cannot be read, or no part of the
    /// application has been stood up or the archiving panics in the mediator, as `Mediator::send`
    /// says. Where `player_asked_about` does, as it says.
    async fn archive_the_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let player = self.player_asked_about(Some(name)).await;
        // Counted so that what archiving leaves recorded of a competition can be told from what
        // was there.
        if let Some(competition) = self.tournaments.competition_looking.clone() {
            self.tournaments.competition_events_before = self
                .tournaments_keeping()
                .stream_events(competition.value())
                .await
                .len();
        }
        let command = ArchivePlayer::new(account, &tournament, &player, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// Whether the tournament's player `name` is archived, as the tournament looked at is kept.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no player called
    /// `name`, or the application's tournaments are not stood up or cannot be read.
    async fn player_is_archived(&self, name: &str) -> bool {
        let id = self.tournament_player_called(name).await;
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| *player.id() == id)
            .map(TournamentPlayer::archived)
            .expect("a player")
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Archives the tournament's player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the archiving could
/// not be sent, as `Accounts::archive_the_player` says, or it was refused.
#[given(expr = "{string} has archived the player {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_player(account.value(), &name).await;
    assert_eq!(world.failure, None, "Archiving the player was refused.");
}

/// Archives the tournament's player `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the archiving
/// could not be sent, as `Accounts::archive_the_player` says.
#[when(expr = "the reader signed in to the account for {string} archives the player {string}")]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_player(account.value(), &name).await;
}

/// Archives the tournament's player `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the archiving could not be sent, as
/// `Accounts::archive_the_player` says.
#[when(expr = "the reader signed in to that account archives the player {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_player(&account, &name).await;
}

/// Checks the tournament's player `name` is archived.
///
/// # Panics
///
/// Where they are not archived, the scenario looks at no tournament, nothing is kept of it, it has
/// no player called `name`, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's player {string} is archived")]
async fn is_archived(world: &mut Accounts, name: String) {
    assert!(
        world.player_is_archived(&name).await,
        "{name} is not archived."
    );
}

/// Checks the tournament's player `name` is not archived.
///
/// # Panics
///
/// Where they are archived, the scenario looks at no tournament, nothing is kept of it, it has no
/// player called `name`, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's player {string} is not archived")]
async fn is_not_archived(world: &mut Accounts, name: String) {
    assert!(
        !world.player_is_archived(&name).await,
        "{name} is archived."
    );
}
