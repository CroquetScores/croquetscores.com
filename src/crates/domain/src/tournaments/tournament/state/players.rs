//! What a tournament is, as `tournament/state.rs` applies what has happened to it: the events of its
//! players.

use std::str::FromStr;

use super::super::error::TournamentError;
use super::super::world_ranking_renames::Renamed;
use crate::events::Event;
use crate::text::Slug;
use crate::tournaments::orders::ORDER_STEP;
use crate::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};

use super::competitions::written_number;
use super::names::known_by;
use super::{TournamentState, moment, unreadable};

impl TournamentState {
    // Either version of an update, which differ only in whether an account caused it.
    pub(super) fn apply_a_player_updated(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentPlayerUpdated(updated) => {
                moment(&updated.occurred_at)?;
                // What is kept of a player the tournament does not have is passed over unread.
                if let Some(had) = self.player_written(&updated.player_id) {
                    let player = had
                        .update(&TournamentPlayerDetails {
                            name: &updated.name,
                            representing: updated.representing.as_deref(),
                            handicap: updated.handicap.as_deref(),
                            flag: updated.flag.as_deref(),
                            world_ranking_name: updated.world_ranking_name.as_deref(),
                            world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                        })
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerUpdatedV2(updated) => {
                // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
                let at = moment(&updated.occurred_at)?;
                // What is kept of a player the tournament does not have is passed over unread.
                if let Some(had) = self.player_written(&updated.player_id) {
                    let from = known_by(had.world_ranking_name(), had.name());
                    let details = TournamentPlayerDetails {
                        name: &updated.name,
                        representing: updated.representing.as_deref(),
                        handicap: updated.handicap.as_deref(),
                        flag: updated.flag.as_deref(),
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    };
                    // Nobody caused it, so the site followed the rankings, which it does for an
                    // archived player too, and leaves them archived.
                    let player = if updated.created_by.is_none() {
                        had.following_the_rankings(&details)
                    } else {
                        had.update(&details)
                    }
                    .map_err(|why| unreadable("the player", why.code()))?;
                    // A manager's update is written in the same kind, with their account, so only
                    // one no account caused is the site following the rankings.
                    if updated.created_by.is_none() {
                        self.renames.push(Renamed {
                            team: None,
                            player: updated.player_id.clone(),
                            from,
                            to: known_by(player.world_ranking_name(), player.name()),
                            at,
                        });
                    }
                    self.player_becomes(player);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn apply_to_its_players(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentPlayerAdded(added) => {
                let id = TournamentPlayerId::from_str(&added.player_id)
                    .map_err(|why| unreadable("the player", why.code()))?;
                let slug = Slug::from_str(&added.slug)
                    .map_err(|why| unreadable("the slug", why.code()))?;
                let player = TournamentPlayer::new(
                    id,
                    &TournamentPlayerDetails {
                        name: &added.name,
                        representing: added.representing.as_deref(),
                        handicap: added.handicap.as_deref(),
                        flag: added.flag.as_deref(),
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                    slug,
                    written_number(&added.order),
                )
                .map_err(|why| unreadable("the player", why.code()))?;
                moment(&added.occurred_at)?;
                // Adding under an id the tournament has replaces that player where they stand,
                // rather than adding another.
                match self.players.iter_mut().find(|had| had.id() == player.id()) {
                    Some(had) => *had = player,
                    None => self.players.push(player),
                }
            }
            Event::TournamentPlayerUpdated(_) | Event::TournamentPlayerUpdatedV2(_) => {
                self.apply_a_player_updated(event)?;
            }
            Event::TournamentPlayerArchived(archived) => {
                moment(&archived.occurred_at)?;
                if let Some(had) = self.player_written(&archived.player_id) {
                    // Whether the player had games was asked when it was recorded, and a player
                    // who had any was never archived.
                    let player = had
                        .archive(false)
                        .and_then(|player| player.with_order(written_number(&archived.order)))
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerRestored(restored) => {
                moment(&restored.occurred_at)?;
                if let Some(had) = self.player_written(&restored.player_id) {
                    let player = had.restore();
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerMoved(moved) => {
                moment(&moved.occurred_at)?;
                if let Some(had) = self.player_written(&moved.player_id) {
                    let player = had
                        .with_order(written_number(&moved.order))
                        .map_err(|why| unreadable("the player", why.code()))?;
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayerAnonymised(anonymised) => {
                moment(&anonymised.occurred_at)?;
                if let Some(had) = self.player_written(&anonymised.player_id) {
                    let player = match &anonymised.name {
                        None => had.anonymise(),
                        Some(name) => had
                            .anonymise_as(name)
                            .map_err(|why| unreadable("the anonymised name", why))?,
                    };
                    self.player_becomes(player);
                }
            }
            Event::TournamentPlayersSpacedOut(spaced) => {
                moment(&spaced.occurred_at)?;
                for (index, written) in spaced.player_ids.iter().enumerate() {
                    if let Some(had) = self.player_written(written) {
                        #[expect(
                            clippy::cast_possible_wrap,
                            clippy::cast_precision_loss,
                            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
                        )]
                        let order = ((index as i64 + 1) * ORDER_STEP) as f64;
                        let player = had
                            .with_order(order)
                            .map_err(|why| unreadable("the player", why.code()))?;
                        self.player_becomes(player);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}
