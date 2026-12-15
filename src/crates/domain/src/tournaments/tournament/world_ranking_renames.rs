//! The world ranking names the site changed in a tournament, to follow the rankings' renames
//! (`world_ranking_renames.feature`).

use std::cmp::Reverse;

use super::Tournament;
use crate::read_only_date::ReadOnlyDate;

/// A change of a player's world ranking name that no account caused, as the tournament applied it.
///
/// Kept by the ids the event wrote, rather than by the player and the team as they were, so that
/// each is told as it is called when it is asked.
#[derive(Debug, Clone)]
pub(super) struct Renamed {
    /// The team the player plays in, as its id is written, for a player in a team.
    pub(super) team: Option<String>,
    /// The player, as their id is written.
    pub(super) player: String,
    pub(super) from: String,
    pub(super) to: String,
    pub(super) at: ReadOnlyDate,
}

/// A change of a player's world ranking name that the site made to follow the rankings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRankingRename {
    /// What the player is called now.
    pub player: String,
    /// What the team they play in is called now, for a player in a team.
    pub team: Option<String>,
    /// Their world ranking name before.
    pub from: String,
    /// Their world ranking name after.
    pub to: String,
    /// When it was made.
    pub at: ReadOnlyDate,
}

impl Tournament {
    /// Every change of a player's world ranking name that the site made to follow the rankings,
    /// the newest first, and those made at one moment in the order they were made. A player since
    /// anonymised has theirs left out, since the names in their events were rewritten to the
    /// anonymous one.
    #[must_use]
    pub fn world_ranking_renames(&self) -> Vec<WorldRankingRename> {
        let mut told: Vec<WorldRankingRename> = self
            .state()
            .renames
            .iter()
            .filter_map(|renamed| self.told(renamed))
            .collect();
        // A stable sort, so that one rename followed into several players keeps their order.
        told.sort_by_key(|renamed| Reverse(renamed.at));
        told
    }

    // `renamed` as it is told, with the player and their team as they are called now, and nothing
    // for a player anonymised since. A rename is kept only of a player the tournament had, and a
    // tournament keeps every player and team it has had, so neither goes missing; were one ever
    // to, its rename would be left out rather than told of somebody unknown.
    fn told(&self, renamed: &Renamed) -> Option<WorldRankingRename> {
        let state = self.state();
        let (player, team) = match &renamed.team {
            None => {
                let player = state.player_written(&renamed.player)?;
                (!player.anonymised()).then(|| (player.name().to_string(), None))?
            }
            Some(team) => {
                let team = state.team_written(team)?;
                let player = team.player_written(&renamed.player)?;
                (!player.anonymised())
                    .then(|| (player.name().to_string(), Some(team.name().to_string())))?
            }
        };
        Some(WorldRankingRename {
            player,
            team,
            from: renamed.from.clone(),
            to: renamed.to.clone(),
            at: renamed.at,
        })
    }
}
