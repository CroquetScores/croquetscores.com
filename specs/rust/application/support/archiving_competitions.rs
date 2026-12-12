//! The steps of archiving a tournament's competition, over the world of the application's features
//! about accounts and tournaments: archivings sent through the mediator the application's
//! tournaments are stood up in, of the competition the scenario names, in the tournament it asks
//! about, and whether the competition is archived, read back from where the tournament is kept. The
//! competition a request asks about is found as correcting one finds it, in
//! `support/updating_competitions.rs`. Included by the steps of each feature that archives a
//! competition, or asks whether one is, as restoring one does.
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetition;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the archiving of the competition `name` as the account written as `account`, and keeps
    /// what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote the tournament's id nor looks at a tournament, the scenario
    /// wrote no competition's id and the tournament looked at has no competition called `name`, the
    /// application's tournaments are not stood up, reading the tournament's events fails or cannot
    /// be read, or no part of the application has been stood up or the archiving panics in the
    /// mediator, as `Mediator::send` says.
    async fn archive_the_competition(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(name).await;
        let command = ArchiveCompetition::new(account, &tournament, &competition, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Archives the competition `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the archiving could
/// not be sent, as `Accounts::archive_the_competition` says, or it was refused.
#[given(expr = "{string} has archived the competition {string}")]
async fn has_archived(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_competition(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Archiving the competition was refused."
    );
}

/// Archives the competition `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the archiving
/// could not be sent, as `Accounts::archive_the_competition` says.
#[when(expr = "the reader signed in to the account for {string} archives the competition {string}")]
async fn archives(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.archive_the_competition(account.value(), &name).await;
}

/// Archives the competition `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the archiving could not be sent, as
/// `Accounts::archive_the_competition` says.
#[when(expr = "the reader signed in to that account archives the competition {string}")]
async fn that_account_archives(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.archive_the_competition(&account, &name).await;
}

/// Archives the competition `name` as the account written as `written`.
///
/// # Panics
///
/// Where the archiving could not be sent, as `Accounts::archive_the_competition` says.
#[when(
    expr = "the reader signed in to the account written as {string} archives the competition {string}"
)]
async fn the_account_written_as_archives(world: &mut Accounts, written: String, name: String) {
    world.archive_the_competition(&written, &name).await;
}

/// Checks the competition `name` is archived.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not archived, or the
/// application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's competition {string} is archived")]
async fn is_archived(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.reference.archived());
}
