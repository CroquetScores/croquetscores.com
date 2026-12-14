//! The steps of pruning the server's log, over the world of the application's features about
//! accounts: prunings sent through the mediator the server log is stood up in, as an administrator
//! sends them from the logs page. What is left in the log is looked at through the steps of
//! `support/kept_log.rs`. Included by the steps of pruning the log.
use croquetscores_application::operations::logs::prune_log::PruneLog;
use cucumber::{then, when};

use crate::accounts::Accounts;

/// Prunes the log as the account at `reader`, at the scenario's moment, keeping what it answered.
///
/// # Panics
///
/// Where `reader` is not an email address or no account was registered at it, no part of the
/// application has been stood up, or the pruning panics on its way through the mediator, as
/// `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} prunes the log")]
async fn prunes_the_log(world: &mut Accounts, reader: String) {
    let command = PruneLog::new(
        world.the_account_at(&reader).await.id().value(),
        world.moment(),
    );
    let outcome = world.mediator().send(command).await;
    world.log_removed = world.answered_or_refused(outcome);
}

/// Checks how many entries the last pruning answered as removed.
///
/// # Panics
///
/// Where the pruning was refused, or another number was answered.
#[then(regex = r"^(\d+) entr(?:y|ies) (?:is|are) answered as removed$")]
fn so_many_removed(world: &mut Accounts, count: u64) {
    assert_eq!(world.failure, None, "Pruning was refused.");
    assert_eq!(world.log_removed, Some(count));
}
