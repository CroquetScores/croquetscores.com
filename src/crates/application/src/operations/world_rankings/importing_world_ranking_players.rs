//! Reading the world rankings' lists and keeping the players on each, which the administrator's
//! page asks for (`import_world_ranking_players.feature`) and the refresh of one sport's names
//! does (`refresh_world_ranking_player_names.feature`). Written once, so that the two cannot come
//! to keep the players by different rules.

use std::collections::BTreeMap;
use std::sync::Arc;

use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::{Value, json};

use crate::mediator::failure::Failure;
use crate::ports::database::transactions::Transactions;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};
use crate::ports::logs::error_log::ErrorLog;
use crate::ports::world_rankings::world_ranking_lists::{
    ListRefused, ListedPlayer, Refusal, WorldRankingLists, WorldRankingSport,
};
use crate::ports::world_rankings::world_ranking_players::{RenamesFollowed, WorldRankingPlayers};

/// One thing the import says about how it is going, as it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportReport {
    /// A list is being read.
    Reading {
        /// Whose.
        sport: WorldRankingSport,
    },
    /// A list was read in full.
    Read {
        /// Whose.
        sport: WorldRankingSport,
        /// How many players were on it.
        players: usize,
    },
    /// A list was kept.
    Kept {
        /// Whose.
        sport: WorldRankingSport,
        /// How many players were on it.
        players: usize,
    },
    /// A list was not read, or was read and not kept.
    Refused {
        /// Whose.
        sport: WorldRankingSport,
        /// The code it was refused with.
        code: &'static str,
        /// Why, for whoever reads a log rather than for a reader of the site.
        message: String,
    },
    /// Nothing more is coming.
    Finished,
}

/// Told each thing the import says, as it says it, so that whoever asked can pass it on while the
/// rest is still being read.
pub type Report = Arc<dyn Fn(ImportReport) + Send + Sync>;

/// What reading the lists and keeping their players needs.
#[derive(Clone)]
pub struct ImportParts {
    /// Where the lists are read.
    pub lists: Arc<dyn WorldRankingLists>,
    /// Where the players are kept.
    pub players: Arc<dyn WorldRankingPlayers>,
    /// Where the transactions the players are kept in are begun.
    pub transactions: Arc<dyn Transactions>,
    /// Where the tournaments follow the players a list renames.
    pub renames: Arc<dyn RenamesFollowed>,
    /// Where an error is said.
    pub errors: Arc<dyn ErrorLog>,
    /// Where the administrator's email waits to be sent.
    pub queue: Arc<dyn EmailQueue>,
    /// Who is told of a list that gives one name to two players.
    pub administrator: String,
}

impl std::fmt::Debug for ImportParts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImportParts")
            .finish_non_exhaustive()
    }
}

/// What differs from one import to the next, and so is not part of what the import is made with.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// The host of the website asked on, which the email says the site by.
    pub website: &'a str,
    /// Whether the administrator is emailed of a list that is refused for its names. An
    /// administrator who imports is told every time, since they are the one importing; a refresh
    /// done for any reader is not, since it would tell them every hour for as long as the rankings
    /// stay wrong. Either way it is logged as an error.
    pub emails_administrator: bool,
}

/// Reads each of `sports`' lists in turn and keeps the players on it, telling `report` each thing
/// done as it is done, a list that was not read with its code and why, so that whoever is told can
/// say it as it happens.
///
/// Each list is read with nothing held, and only a list read in full is kept, in a transaction of
/// its own, so that one sport's list failing leaves its players as they were and the other's is
/// still kept. Run outside any transaction, since it opens its own.
///
/// # Errors
///
/// A failure that is not a list refused: the site failing, which stops the import where it is.
///
/// # Panics
///
/// Where `EmailQueue::queue`, `WorldRankingLists::association_croquet_players`,
/// `WorldRankingLists::golf_croquet_players`, `WorldRankingPlayers::keep_association_croquet`,
/// `WorldRankingPlayers::keep_golf_croquet` or `RenamesFollowed::follow` does, as each says an
/// implementation may.
pub async fn import_world_ranking_players(
    parts: &ImportParts,
    asked: Asked<'_>,
    report: &(dyn Fn(ImportReport) + Send + Sync),
    at: ReadOnlyDate,
    sports: &[WorldRankingSport],
) -> Result<(), Failure> {
    for &sport in sports {
        report(ImportReport::Reading { sport });
        let listed = match read(parts, sport).await {
            Ok(listed) => listed,
            // Only a list that was not read is said and passed over. Anything else is the site
            // failing, and stops the import where it is.
            Err(failure) => {
                refused_or_failed(parts, asked, sport, failure, report, at).await?;
                continue;
            }
        };
        let players = listed.len();
        report(ImportReport::Read { sport, players });
        // A list can be read in full and still be refused by what is kept, as when it gives a name
        // another player holds. Nothing of it is kept then, since the transaction is let go of, and
        // the other sport's is still read.
        let kept = parts
            .transactions
            .in_transaction(Box::pin(keep(parts, sport, &listed, at)))
            .await;
        if let Err(failure) = kept {
            refused_or_failed(parts, asked, sport, failure, report, at).await?;
            continue;
        }
        report(ImportReport::Kept { sport, players });
    }
    report(ImportReport::Finished);
    Ok(())
}

async fn read(parts: &ImportParts, sport: WorldRankingSport) -> Result<Vec<ListedPlayer>, Failure> {
    match sport {
        WorldRankingSport::AssociationCroquet => parts.lists.association_croquet_players().await,
        WorldRankingSport::GolfCroquet => parts.lists.golf_croquet_players().await,
    }
}

// Each sport's by number, at `at`.
async fn keep(
    parts: &ImportParts,
    sport: WorldRankingSport,
    listed: &[ListedPlayer],
    at: ReadOnlyDate,
) -> Result<(), Failure> {
    let renamed = match sport {
        WorldRankingSport::AssociationCroquet => {
            parts.players.keep_association_croquet(listed, at).await?
        }
        WorldRankingSport::GolfCroquet => parts.players.keep_golf_croquet(listed, at).await?,
    };
    // In the list's own transaction, so that a list let go of renames nobody in the tournaments
    // either (`import_world_ranking_players.feature`).
    parts.renames.follow(&renamed, at).await
}

async fn refused_or_failed(
    parts: &ImportParts,
    asked: Asked<'_>,
    sport: WorldRankingSport,
    failure: Failure,
    report: &(dyn Fn(ImportReport) + Send + Sync),
    at: ReadOnlyDate,
) -> Result<(), Failure> {
    match failure.downcast::<ListRefused>() {
        Ok(refused) => {
            refused_list(parts, asked, sport, &refused, report, at).await;
            Ok(())
        }
        Err(other) => Err(other),
    }
}

// A list refused is said as it happens. One that gives a name to two players, or a name the site
// keeps for another, is also logged as an error and told to the administrator of the site, who is
// the one who can have it corrected at the rankings: every time an import finds it, since nothing
// else would say it is still wrong.
async fn refused_list(
    parts: &ImportParts,
    asked: Asked<'_>,
    sport: WorldRankingSport,
    refused: &ListRefused,
    report: &(dyn Fn(ImportReport) + Send + Sync),
    at: ReadOnlyDate,
) {
    report(ImportReport::Refused {
        sport,
        code: refused.code(),
        message: refused.message().to_owned(),
    });
    let (kind, details, fill): (&str, Value, String) = match refused.refusal() {
        Refusal::DuplicateNames(duplicates) => (
            "Email.WorldRankingDuplicateNames",
            json!({ "duplicates": duplicates.iter().map(|duplicate| json!({
                "name": duplicate.name,
                "worldRankingIds": duplicate.world_ranking_ids,
            })).collect::<Vec<_>>() }),
            duplicates
                .iter()
                .map(|duplicate| {
                    let numbers: Vec<String> = duplicate
                        .world_ranking_ids
                        .iter()
                        .map(ToString::to_string)
                        .collect();
                    format!("{} ({})", duplicate.name, numbers.join(", "))
                })
                .collect::<Vec<_>>()
                .join("; "),
        ),
        Refusal::NamesTaken(names) => (
            "Email.WorldRankingNameTaken",
            json!({ "names": names }),
            names.join("; "),
        ),
        Refusal::Plainly => return,
    };
    parts.errors.error(refused.message(), &details);
    if !asked.emails_administrator {
        return;
    }
    // Said and passed over where the administrator cannot be told: the refusal is already reported
    // and logged, and the other sport's list is still to be kept, which an email that would not
    // queue is no reason to stop.
    let email = EmailToQueue {
        kind: kind.to_owned(),
        to: parts.administrator.clone(),
        account: None,
        reply_to: None,
        language: "en".to_owned(),
        website: asked.website.to_owned(),
        fill: BTreeMap::from([("names".to_owned(), fill)]),
        link_works_until: None,
        queued_at: at,
    };
    let queue = Arc::clone(&parts.queue);
    let queued = parts
        .transactions
        .in_transaction(Box::pin(async move { queue.queue(email).await }))
        .await;
    if let Err(cause) = queued {
        parts.errors.error(
            "The administrator could not be told of a refused list.",
            &json!({ "cause": cause.to_string() }),
        );
    }
}
