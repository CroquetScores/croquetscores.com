//! A tournament's players following the rankings when they rename the world ranking player a
//! player is tied to (`follow_world_ranking_rename.feature`).

use super::Tournament;
use crate::events::{Event, TeamPlayerUpdatedV2, TournamentPlayerUpdatedV2};
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::team::TeamId;
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails};
use crate::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerDetails};
use crate::tournaments::value_objects::world_ranking_name::WorldRankingName;

impl Tournament {
    /// That the rankings now call the world ranking player whose id is `world_ranking_player_id`
    /// `world_ranking_name`: every player of the tournament, and of its teams, tied to them takes
    /// it as their world ranking name, and nothing else about them changes. A player already
    /// known by it, one archived, one anonymised, one of an archived team and every one of an
    /// archived tournament is left as they are, and so is every player where the name is no world ranking name. What
    /// is recorded is caused by no account, since nobody asked for it.
    ///
    /// # Panics
    ///
    /// Never in practice: a player updated with nothing changed but a world ranking name that is
    /// one is a player.
    pub fn follow_world_ranking_rename(
        &mut self,
        world_ranking_player_id: &str,
        world_ranking_name: &str,
        at: ReadOnlyDate,
    ) {
        // Archived, the tournament can only be restored, and nothing else of it changes.
        if self.archived() {
            return;
        }
        // A name the rankings give that is none the site would keep is followed by nobody, rather
        // than turning every player tied to them into one known by their own name.
        let Ok(Some(renamed)) = WorldRankingName::new(world_ranking_name) else {
            return;
        };
        let renamed = renamed.to_string();
        let tied = |tie: Option<&str>, known: Option<String>| {
            tie == Some(world_ranking_player_id) && known.as_deref() != Some(renamed.as_str())
        };
        let players: Vec<TournamentPlayer> = self
            .players()
            .into_iter()
            .filter(|player| !player.archived() && !player.anonymised())
            .filter(|player| {
                tied(
                    player.world_ranking_player_id(),
                    player.world_ranking_name().map(ToString::to_string),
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
                        tied(
                            player.world_ranking_player_id(),
                            player.world_ranking_name().map(ToString::to_string),
                        )
                    })
                    .map(|player| (team.id().clone(), team_player_following(player, &renamed)))
                    .collect::<Vec<_>>()
            })
            .collect();
        for player in players {
            self.record(Event::TournamentPlayerUpdatedV2(
                TournamentPlayerUpdatedV2 {
                    created_by: None,
                    occurred_at: at.to_iso_string(),
                    player_id: player.id().to_string(),
                    name: player.name().to_string(),
                    representing: player.representing().map(str::to_owned),
                    handicap: player.handicap().map(str::to_owned),
                    flag: player.flag().map(ToString::to_string),
                    world_ranking_name: player.world_ranking_name().map(ToString::to_string),
                    world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
                },
            ));
        }
        for (team, player) in team_players {
            self.record(Event::TeamPlayerUpdatedV2(TeamPlayerUpdatedV2 {
                created_by: None,
                occurred_at: at.to_iso_string(),
                team_id: team.to_string(),
                player_id: player.id().to_string(),
                name: player.name().to_string(),
                world_ranking_name: player.world_ranking_name().map(ToString::to_string),
                world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
            }));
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
