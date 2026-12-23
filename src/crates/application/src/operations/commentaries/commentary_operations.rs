//! What every operation on a commentary's comments shares: who asks, the tournament asked first,
//! since a commentary does not know whether its tournament is archived, and the commentary found.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId, CommentaryState};
use croquetscores_domain::tournaments::tournament::TournamentState;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// The commentary `commentary` names on the tournament `tournament` names, and who asks, as their
/// ids are written: refused, in this order, as `Account.Forgotten`, as `no_such_commentary`, the
/// operation's own code, where there is no such tournament or the tournament has no such
/// commentary, and as `Tournament.Archived` for a tournament that can only be restored. Whether
/// whoever asks may write in the commentary is the commentary's to say.
///
/// # Errors
///
/// As above, and the id's own code where one is written as no id of its kind.
///
/// # Panics
///
/// Never in practice: only where `Commentary::tournament` does, and it says why it does not.
pub async fn commentary_asked_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    commentaries: &AggregateRepository<CommentaryState, E>,
    account: &str,
    tournament: &str,
    commentary: &str,
    no_such_commentary: &'static str,
) -> Result<(Asker, Commentary), Failure> {
    let by = asked_by(accounts, account).await?;
    let no_such = || -> Failure {
        Box::new(Refused::new(
            no_such_commentary,
            "There is no such commentary.",
        ))
    };
    let tournament = tournament_for(tournaments, tournament, no_such_commentary).await?;
    let id = CommentaryId::from_str(commentary).map_err(as_refusal)?;
    // Found under the tournament it is on, so that a commentary of another tournament is not one
    // this tournament has.
    let commentary = commentaries
        .load(&id)
        .await?
        .filter(|found| found.tournament() == tournament.id())
        .ok_or_else(no_such)?;
    tournament.allow_writing_commentary().map_err(as_refusal)?;
    Ok((by, commentary))
}
