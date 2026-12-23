//! What a tournament is, as `tournament/state.rs` applies what has happened to it: the events of its teams
//! and their players.

use std::str::FromStr;

use super::super::error::TournamentError;
use super::super::world_ranking_renames::Renamed;
use crate::events::{Event, TeamPlayerUpdatedV2};
use crate::text::Slug;
use crate::tournaments::orders::ORDER_STEP;
use crate::tournaments::team::{Team, TeamDetails, TeamId};
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};

use super::competitions::written_number;
use super::names::known_by;
use super::{TournamentState, moment, unreadable};

impl TournamentState {
    pub(super) fn apply_to_its_teams(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TeamAdded(added) => {
                let id = TeamId::from_str(&added.team_id)
                    .map_err(|why| unreadable("the team", why.code()))?;
                let slug = Slug::from_str(&added.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let team = Team::new(
                    id,
                    &TeamDetails {
                        name: &added.name,
                        short_name: &added.short_name,
                        flag: added.flag.as_deref(),
                    },
                    slug,
                    written_number(&added.order),
                )
                .map_err(|why| unreadable("the team", why.code()))?;
                moment(&added.occurred_at)?;
                // Adding under an id the tournament has replaces that team where it stands.
                match self.teams.iter_mut().find(|had| had.id() == team.id()) {
                    Some(had) => *had = team,
                    None => self.teams.push(team),
                }
            }
            Event::TeamUpdated(updated) => {
                moment(&updated.occurred_at)?;
                if let Some(had) = self.team_written(&updated.team_id) {
                    let team = had
                        .update(&TeamDetails {
                            name: &updated.name,
                            short_name: &updated.short_name,
                            flag: updated.flag.as_deref(),
                        })
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
                self.rename_tests_of(&updated.team_id)?;
            }
            Event::TeamArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(had) = self.team_written(&archived.team_id) {
                    // Whether the team played in a test was asked when it was recorded, and a team
                    // that did was never archived.
                    let team = had
                        .archive(false)
                        .and_then(|team| team.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
            }
            Event::TeamRestored(restored) => {
                moment(&restored.occurred_at)?;
                if let Some(had) = self.team_written(&restored.team_id) {
                    let team = had.restore();
                    self.team_becomes(team);
                }
            }
            Event::TeamMoved(moved) => {
                moment(&moved.occurred_at)?;
                if let Some(had) = self.team_written(&moved.team_id) {
                    let team = had
                        .with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the team", why.code()))?;
                    self.team_becomes(team);
                }
            }
            Event::TeamsSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.team_ids.iter().enumerate() {
                    if let Some(had) = self.team_written(written) {
                        #[expect(
                            clippy::cast_possible_wrap,
                            clippy::cast_precision_loss,
                            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                        )]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let team = had
                            .with_order(order)
                            .map_err(|why| unreadable("the team", why.code()))?;
                        self.team_becomes(team);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    // The second version of a team player's update, whoever caused it, and kept as a rename where
    // nobody did. Apart from the other kinds, so that `apply_to_its_team_players` stays short.
    fn apply_a_team_player_updated(
        &mut self,
        updated: &TeamPlayerUpdatedV2,
    ) -> Result<(), TournamentError> {
        // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
        let at = moment(&updated.occurred_at)?;
        let known = |state: &Self| {
            state
                .team_written(&updated.team_id)
                .and_then(|team| team.player_written(&updated.player_id))
                .map(|player| known_by(player.world_ranking_name(), player.name()))
        };
        let from = known(self);
        self.team_player_becomes(&updated.team_id, &updated.player_id, |had| {
            let details = TeamPlayerDetails {
                name: &updated.name,
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            };
            // Nobody caused it, so the site followed the rankings, which it does for an archived
            // player too, and leaves them archived.
            if updated.created_by.is_none() {
                had.following_the_rankings(&details)
            } else {
                had.update(&details)
            }
            .map_err(|why| unreadable("the player", why.code()))
        })?;
        // Only one no account caused, as in `apply_a_player_updated`. What is kept of
        // a player the tournament does not have was passed over, and is not told either.
        if let (None, Some(from), Some(to)) = (&updated.created_by, from, known(self)) {
            self.renames.push(Renamed {
                team: Some(updated.team_id.clone()),
                player: updated.player_id.clone(),
                from,
                to,
                at,
            });
        }
        Ok(())
    }

    pub(super) fn apply_to_its_team_players(
        &mut self,
        event: &Event,
    ) -> Result<(), TournamentError> {
        match event {
            // What is kept of a player of a team the tournament does not have is passed over
            // without being read: only a team that is there is asked what its player is.
            Event::TeamPlayerAdded(added) => {
                moment(&added.occurred_at)?;
                if let Some(had) = self.team_written(&added.team_id) {
                    let id = TeamPlayerId::from_str(&added.player_id)
                        .map_err(|why| unreadable("the player", why.code()))?;
                    let slug = Slug::from_str(&added.slug)
                        .map_err(|why| unreadable("the slug", why.code()))?;
                    let player = TeamPlayer::new(
                        id,
                        &TeamPlayerDetails {
                            name: &added.name,
                            world_ranking_name: added.world_ranking_name.as_deref(),
                            world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                        },
                        slug,
                        written_number(&added.order),
                    )
                    .map_err(|why| unreadable("the player", why.code()))?;
                    let team = had.with_player(player);
                    self.team_becomes(team);
                }
            }
            Event::TeamPlayerUpdated(updated) => {
                moment(&updated.occurred_at)?;
                self.team_player_becomes(&updated.team_id, &updated.player_id, |had| {
                    had.update(&TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    })
                    .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerUpdatedV2(updated) => self.apply_a_team_player_updated(updated)?,
            Event::TeamPlayerArchived(archived) => {
                moment(&archived.occurred_at)?;
                self.team_player_becomes(&archived.team_id, &archived.player_id, |had| {
                    had.archive(false)
                        .and_then(|player| player.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerRestored(restored) => {
                moment(&restored.occurred_at)?;
                self.team_player_becomes(&restored.team_id, &restored.player_id, |had| {
                    Ok(had.restore())
                })?;
            }
            Event::TeamPlayerMoved(moved) => {
                moment(&moved.occurred_at)?;
                self.team_player_becomes(&moved.team_id, &moved.player_id, |had| {
                    had.with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the player", why.code()))
                })?;
            }
            Event::TeamPlayerAnonymised(anonymised) => {
                moment(&anonymised.occurred_at)?;
                self.team_player_becomes(&anonymised.team_id, &anonymised.player_id, |had| {
                    Ok(had.anonymise())
                })?;
            }
            Event::TeamPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    #[expect(
                        clippy::cast_possible_wrap,
                        clippy::cast_precision_loss,
                        reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                    )]
                    let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                    self.team_player_becomes(&spaced.team_id, written, |had| {
                        had.with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))
                    })?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
