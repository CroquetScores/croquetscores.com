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
    // Whether a player tied to `tie`, with the world ranking name `known`, called `name`, found by
    // `id` and archived, or of what is, when `archived`, follows. One tied to the player renamed
    // does unless archived, since their tie finds them again once restored; one already known by
    // the new name has nothing to follow.
    //
    // One tied to nobody follows where the read models knew them by name as the player renamed,
    // archived or not: with no tie, one left with the old name would lose their world ranking
    // player for good. The tournament still has to know them by the old name, since the read
    // models may be a moment behind, and a manager may have changed it since they looked. A
    // player given no world ranking name is known in the rankings by their own name, as the read
    // models look for them, which a tie does not need.
    fn reaches(
        &self,
        renamed: &str,
        id: &str,
        tie: Option<&str>,
        known: Option<&str>,
        name: &str,
        archived: bool,
    ) -> bool {
        if let Some(tie) = tie {
            return tie == self.world_ranking_player_id && known != Some(renamed) && !archived;
        }
        let known = known.unwrap_or(name);
        known == self.was && known != renamed && self.known_by_name.iter().any(|said| said == id)
    }
}

impl Tournament {
    /// That the rankings renamed the world ranking player `rename` says: every player of the
    /// tournament, and of its teams, it reaches takes the new name as their world ranking name,
    /// and nothing else about them changes. It reaches a player tied to the world ranking player
    /// renamed, and one tied to nobody whom the rankings knew by name as them and who is still
    /// known by the old name, archived or not. A player already known by the new name, one
    /// anonymised, and a tied one archived, of an archived team or of an archived tournament is
    /// left as they are, and so is every player where the name is no world ranking name. What is
    /// recorded is caused by no account, since nobody asked for it.
    ///
    /// # Panics
    ///
    /// Never in practice: a player updated with nothing changed but a world ranking name that is
    /// one is a player.
    pub fn follow_world_ranking_rename(&mut self, rename: &RenameToFollow<'_>, at: ReadOnlyDate) {
        // A name the rankings give that is none the site would keep is followed by nobody, rather
        // than turning every player tied to them into one known by their own name.
        let Ok(Some(renamed)) = WorldRankingName::new(rename.name) else {
            return;
        };
        let renamed = renamed.to_string();
        let tournament_archived = self.archived();
        // An anonymised player keeps nothing of who they were to follow by.
        let players: Vec<TournamentPlayer> = self
            .players()
            .into_iter()
            .filter(|player| !player.anonymised())
            .filter(|player| {
                rename.reaches(
                    &renamed,
                    player.id().value(),
                    player.world_ranking_player_id(),
                    player
                        .world_ranking_name()
                        .map(ToString::to_string)
                        .as_deref(),
                    &player.name().to_string(),
                    tournament_archived || player.archived(),
                )
            })
            .map(|player| following(player, &renamed))
            .collect();
        let team_players: Vec<(TeamId, TeamPlayer)> = self
            .teams()
            .into_iter()
            .flat_map(|team| {
                team.players()
                    .into_iter()
                    .filter(|player| !player.anonymised())
                    .filter(|player| {
                        rename.reaches(
                            &renamed,
                            player.id().value(),
                            player.world_ranking_player_id(),
                            player
                                .world_ranking_name()
                                .map(ToString::to_string)
                                .as_deref(),
                            &player.name().to_string(),
                            tournament_archived || team.archived() || player.archived(),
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
        .following_the_rankings(&TournamentPlayerDetails {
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
        .following_the_rankings(&TeamPlayerDetails {
            name: &name,
            world_ranking_name: Some(renamed),
            world_ranking_player_id: player.world_ranking_player_id(),
        })
        .expect("a player with nothing changed but a world ranking name that is one is a player")
}
