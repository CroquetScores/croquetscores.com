//! Reading one sport's list of the players the world rankings know and keeping them, for the list
//! of that sport's players to do when it is asked for from the start
//! (`refresh_world_ranking_player_names.feature`).
//!
//! Nobody signs in to ask for it, which is why it is not the import the administrator asks for:
//! that one needs an administrator and reads both lists. It runs its own transactions for the same
//! reason that one does.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::failure::Failure;
use crate::operations::world_rankings::importing_world_ranking_players::{
    Asked, ImportParts, import_world_ranking_players,
};
use crate::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// An hour, in milliseconds.
const AN_HOUR: i64 = 60 * 60 * 1000;

// Whether a request is within the hour of the last, or takes the hour.
enum Hour {
    // Within it: the list is not read again.
    Held,
    // Taken, with the moment it was before, if it was ever taken.
    Taken { before: Option<i64> },
}

/// Refreshing the names of `sport`'s players.
#[derive(Debug)]
pub struct RefreshWorldRankingPlayerNames {
    stamp: Stamp,
    /// The host of the website it was asked on.
    pub website: String,
    /// The sport whose list is read, and no other.
    pub sport: WorldRankingSport,
}

impl RefreshWorldRankingPlayerNames {
    /// Refreshing, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        requested_at: ReadOnlyDate,
        website: impl Into<String>,
        sport: WorldRankingSport,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            website: website.into(),
            sport,
        }
    }
}

impl Command for RefreshWorldRankingPlayerNames {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    fn runs_its_own_transactions(&self) -> bool {
        true
    }
}

/// What refreshing is done by: at most once an hour for each sport, since a sport's list is read
/// only when that sport's players are asked for, and the other's hour is no reason to hold it back.
///
/// A request made while a refresh is under way is within its hour and is answered with the list as
/// it stood, rather than made to wait for it.
///
/// The hour is kept in memory rather than stored. A site that is started again reads the rankings'
/// site once more than it had to, which costs one read, where storing it would cost a table and a
/// migration for a limit that only protects the rankings' site. The moment is taken before the list
/// is read, and kept whether or not the list could be read, so that a rankings' site that is down
/// is not asked again by every request while it is. A failure of the site's own is the exception:
/// it is let go, since nothing was kept.
#[derive(Debug)]
pub struct RefreshWorldRankingPlayerNamesHandler {
    parts: ImportParts,
    // The moment each sport's list was last asked for, in milliseconds. Never held across an await.
    last_asked_at: Mutex<HashMap<WorldRankingSport, i64>>,
}

impl RefreshWorldRankingPlayerNamesHandler {
    /// Refreshing, done with `parts`.
    #[must_use]
    pub fn new(parts: ImportParts) -> Self {
        Self {
            parts,
            last_asked_at: Mutex::new(HashMap::new()),
        }
    }

    // Takes the hour for `sport`, or says nothing is to be done where the last request is still
    // within its hour.
    fn take_the_hour(&self, sport: WorldRankingSport, now: i64) -> Hour {
        let mut asked = self.last_asked_at.lock().expect("when it was last asked");
        let last = asked.get(&sport).copied();
        // A request made before the last one is not within its hour: a clock that has been put
        // back would otherwise hold the refresh off until it caught up.
        if last.is_some_and(|last| now >= last && now - last < AN_HOUR) {
            return Hour::Held;
        }
        asked.insert(sport, now);
        Hour::Taken { before: last }
    }

    // Puts the hour of `sport` back as it was before the request made at `taken` took it. Only
    // while it is still that request's: a later request that took it since has read the list, and
    // its hour is not undone by this one's failure.
    fn give_back_the_hour(&self, sport: WorldRankingSport, taken: i64, before: Option<i64>) {
        let mut asked = self.last_asked_at.lock().expect("when it was last asked");
        if asked.get(&sport) != Some(&taken) {
            return;
        }
        match before {
            Some(before) => asked.insert(sport, before),
            None => asked.remove(&sport),
        };
    }
}

#[async_trait]
impl CommandHandler for RefreshWorldRankingPlayerNamesHandler {
    type Command = RefreshWorldRankingPlayerNames;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EmailQueue::queue`, `WorldRankingLists::association_croquet_players`,
    /// `WorldRankingLists::golf_croquet_players`, `WorldRankingPlayers::keep_association_croquet`,
    /// `WorldRankingPlayers::keep_golf_croquet` or `RenamesFollowed::follow` does, as each says an
    /// implementation may. Where
    /// an earlier refresh panicked while it held the time a refresh was last asked for, since the
    /// lock it left poisoned is not taken again.
    async fn handle(&self, command: &RefreshWorldRankingPlayerNames) -> Result<(), Failure> {
        let at = command.stamp().requested_at();
        let now = at.to_millis();
        let Hour::Taken { before } = self.take_the_hour(command.sport, now) else {
            return Ok(());
        };
        // The administrator is not emailed of a list refused for its names: this is done for any
        // reader and as often as once an hour, and an administrator told every hour for as long as
        // the rankings stay wrong would soon stop reading it. It is logged as an error all the
        // same.
        let asked = Asked {
            website: &command.website,
            emails_administrator: false,
        };
        let done = import_world_ranking_players(
            &self.parts,
            asked,
            // Nobody is waiting to be told how it went.
            &|_| {},
            at,
            &[command.sport],
        )
        .await;
        if done.is_err() {
            // The site's own failure kept nothing, so it costs no hour.
            self.give_back_the_hour(command.sport, now, before);
        }
        done
    }
}
