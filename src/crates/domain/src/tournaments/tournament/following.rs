//! A tournament's players following the rankings when they rename the world ranking player a
//! player is tied to, or whom the rankings knew them by name as (`follow_world_ranking_rename.feature`).

use super::Tournament;
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::team::TeamId;
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails};
use crate::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerDetails};
use crate::tournaments::value_objects::world_ranking_name::WorldRankingName;

/// A rename the rankings made of a world ranking player, as a tournament follows it.
#[derive(Debug, Clone, Copy)]
pub struct RenameToFollow<'a> {
    /// The site's id for the world ranking player renamed.
    pub world_ranking_player_id: &'a str,
    /// What the rankings called them before.
    pub was: &'a str,
    /// What the rankings call them now.
    pub name: &'a str,
    /// The ids of the players, of the tournament or of its teams, whom the read models knew by
    /// name as the world ranking player renamed, tied or not.
    pub known_by_name: &'a [String],
}

impl RenameToFollow<'_> {
    // Whether a player tied to `tie`, known in the rankings as `known` and found by `id`, follows:
    // one tied to the player renamed does, and so does one tied to nobody whom the read models
    // knew by name as them, while the tournament still knows them by the old name. The read
    // models may be a moment behind, and a manager may have changed the name since they looked.
    fn reaches(&self, id: &str, tie: Option<&str>, known: &str) -> bool {
        match tie {
            Some(tie) => tie == self.world_ranking_player_id,
            None => known == self.was && self.known_by_name.iter().any(|said| said == id),
        }
    }
}

impl Tournament {
    /// That the rankings renamed the world ranking player `rename` says: every player of the
    /// tournament, and of its teams, it reaches takes the new name as their world ranking name,
    /// and nothing else about them changes. It reaches a player tied to the world ranking player
    /// renamed, and one tied to nobody whom the rankings knew by name as them and who is still
    /// known by the old name. A player already known by the new name, one archived, one
    /// anonymised, one of an archived team and every one of an archived tournament is left as
    /// they are, and so is every player where the name is no world ranking name. What is
    /// recorded is caused by no account, since nobody asked for it.
    ///
    /// # Panics
    ///
    /// Never in practice: a player updated with nothing changed but a world ranking name that is
    /// one is a player.
    pub fn follow_world_ranking_rename(&mut self, rename: &RenameToFollow<'_>, at: ReadOnlyDate) {
        // Archived, the tournament can only be restored, and nothing else of it changes.
        if self.archived() {
            return;
        }
        // A name the rankings give that is none the site would keep is followed by nobody, rather
        // than turning every player tied to them into one known by their own name.
        let Ok(Some(renamed)) = WorldRankingName::new(rename.name) else {
            return;
        };
        let renamed = renamed.to_string();
        // A player given no world ranking name is known in the rankings by their own name, as the
        // read models look for them.
        let follows = |id: &str, tie: Option<&str>, known: String| {
            known != renamed && rename.reaches(id, tie, &known)
        };
        let players: Vec<TournamentPlayer> = self
            .players()
            .into_iter()
            .filter(|player| !player.archived() && !player.anonymised())
            .filter(|player| {
                follows(
                    player.id().value(),
                    player.world_ranking_player_id(),
                    player
                        .world_ranking_name()
                        .map_or_else(|| player.name().to_string(), ToString::to_string),
                )
            })
            .map(|player| following(player, &renamed))
            .collect();
        let team_players: Vec<(TeamId, TeamPlayer)> = self
            .teams()
            .into_iter()
            .filter(|team| !team.archived())
            .flat_map(|team| {
                team.players()
                    .into_iter()
                    .filter(|player| !player.archived() && !player.anonymised())
                    .filter(|player| {
                        follows(
                            player.id().value(),
                            player.world_ranking_player_id(),
                            player
                                .world_ranking_name()
                                .map_or_else(|| player.name().to_string(), ToString::to_string),
                        )
                    })
                    .map(|player| (team.id().clone(), team_player_following(player, &renamed)))
                    .collect::<Vec<_>>()
            })
            .collect();
        for player in players {
            self.record(Self::player_updated(&player, None, at));
        }
        for (team, player) in team_players {
            self.record(Self::team_player_updated(&team, &player, None, at));
        }
    }
}

// `player` known in the rankings by `renamed`, and otherwise as they are.
fn following(player: &TournamentPlayer, renamed: &str) -> TournamentPlayer {
    let name = player.name().to_string();
    let flag = player.flag().map(ToString::to_string);
    player
        .update(&TournamentPlayerDetails {
            name: &name,
            representing: player.representing(),
            handicap: player.handicap(),
            flag: flag.as_deref(),
            world_ranking_name: Some(renamed),
            world_ranking_player_id: player.world_ranking_player_id(),
        })
        .expect("a player with nothing changed but a world ranking name that is one is a player")
}

// `player` known in the rankings by `renamed`, and otherwise as they are.
fn team_player_following(player: &TeamPlayer, renamed: &str) -> TeamPlayer {
    let name = player.name().to_string();
    player
        .update(&TeamPlayerDetails {
            name: &name,
            world_ranking_name: Some(renamed),
            world_ranking_player_id: player.world_ranking_player_id(),
        })
        .expect("a player with nothing changed but a world ranking name that is one is a player")
}
