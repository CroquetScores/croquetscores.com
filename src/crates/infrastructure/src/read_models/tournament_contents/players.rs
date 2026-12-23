//! What is in each tournament, as `read_models/tournament_contents.rs` keeps it: its players,
//! added, changed, moved and anonymised, each with the world ranking id it is known by.

use std::str::FromStr;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_domain::events::Event;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};

use super::competitions::position;
use super::looking::Looking;
use super::{ANONYMISE_PLAYER, TournamentContents, millis_of};

// What an event says of a player made into what the tournament makes of it: a name written as the
// domain writes it, a handicap as it keeps one, and the name the world rankings know them by,
// which is their name where none was given. So what is kept is what the tournament says, and not
// what was typed. Their place and their address are not asked of what is made here.
pub(super) fn player_of(
    id: &str,
    details: &TournamentPlayerDetails<'_>,
) -> Result<TournamentPlayer, Failure> {
    let id = TournamentPlayerId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(TournamentPlayer::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

const PLAYER_MOVED: &str = "update tournament_players
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where player_id = $1";

// The name the world rankings know a player by: the one they were given, or their own.
pub(super) fn player_ranked_as(player: &TournamentPlayer) -> String {
    player
        .world_ranking_name()
        .map_or_else(|| player.name().to_string(), ToString::to_string)
}

// The player a tournament's event adds or updates, and what it says they are: read before any of
// the events is written as well as when each is, so that every name the world rankings are asked
// for is known before the first player is kept (`Looking`).
pub(super) fn tournament_player_said(event: &Event) -> Option<(&str, TournamentPlayerDetails<'_>)> {
    match event {
        Event::TournamentPlayerAdded(added) => Some((
            added.player_id.as_str(),
            TournamentPlayerDetails {
                name: &added.name,
                representing: added.representing.as_deref(),
                handicap: added.handicap.as_deref(),
                flag: added.flag.as_deref(),
                world_ranking_name: added.world_ranking_name.as_deref(),
                world_ranking_player_id: added.world_ranking_player_id.as_deref(),
            },
        )),
        _ => player_updated(event).map(|(id, details, _)| (id, details)),
    }
}

// Either version of a player's update, which differ only in whether an account caused it
// (`follow_world_ranking_rename.feature`): the player's id, what they now are, and when.
fn player_updated(event: &Event) -> Option<(&str, TournamentPlayerDetails<'_>, &str)> {
    let (id, details, at) = match event {
        Event::TournamentPlayerUpdated(updated) => (
            updated.player_id.as_str(),
            TournamentPlayerDetails {
                name: &updated.name,
                representing: updated.representing.as_deref(),
                handicap: updated.handicap.as_deref(),
                flag: updated.flag.as_deref(),
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            },
            updated.occurred_at.as_str(),
        ),
        Event::TournamentPlayerUpdatedV2(updated) => (
            updated.player_id.as_str(),
            TournamentPlayerDetails {
                name: &updated.name,
                representing: updated.representing.as_deref(),
                handicap: updated.handicap.as_deref(),
                flag: updated.flag.as_deref(),
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            },
            updated.occurred_at.as_str(),
        ),
        _ => return None,
    };
    Some((id, details, at))
}

impl TournamentContents {
    // Each player is written alone, as their event says, so that a tournament with many players
    // changes one row for each event rather than every one of them.
    pub(super) async fn project_players(
        &self,
        stream: &str,
        event: &Event,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        match event {
            Event::TournamentPlayerAdded(added) => {
                let player = player_of(
                    &added.player_id,
                    &TournamentPlayerDetails {
                        name: &added.name,
                        representing: added.representing.as_deref(),
                        handicap: added.handicap.as_deref(),
                        flag: added.flag.as_deref(),
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_player(
                    stream,
                    &player,
                    Some((&added.slug, position(&added.order)?)),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TournamentPlayerUpdated(_) | Event::TournamentPlayerUpdatedV2(_) => {
                if let Some((id, details, at)) = player_updated(event) {
                    let player = player_of(id, &details)?;
                    self.keep_player(stream, &player, None, at, looking).await?;
                }
            }
            // An archived player is put last, and one restored keeps the order they were put
            // there with, so only archiving says where they are.
            Event::TournamentPlayerArchived(archived) => {
                self.write_moved(
                    "update tournament_players
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where player_id = $1",
                    &archived.player_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerRestored(restored) => {
                self.write_moment(
                    "update tournament_players
                        set archived = false,
                            changed_at = least(to_timestamp($2 / 1000.0), now())
                      where player_id = $1",
                    &restored.player_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerAnonymised(anonymised) => {
                self.anonymise(
                    ANONYMISE_PLAYER,
                    &anonymised.player_id,
                    anonymised.name.as_deref(),
                    &anonymised.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerMoved(moved) => {
                self.write_moved(
                    PLAYER_MOVED,
                    &moved.player_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayersSpacedOut(spaced) => {
                for (place, player) in (1..).zip(&spaced.player_ids) {
                    self.write_moved(
                        PLAYER_MOVED,
                        player,
                        place * ORDER_STEP,
                        &spaced.occurred_at,
                    )
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // The player as they are now. Their slug and order are only said when they are added, and the
    // slug is what their page is found by whatever they are renamed, so an update keeps the ones
    // they have, and the order is changed only by the events that move them. Their
    // world ranking id is looked for by what they are now, in the tournament's sport and country
    // as the tournaments' read model holds them.
    async fn keep_player(
        &self,
        stream: &str,
        player: &TournamentPlayer,
        added: Option<(&str, i64)>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let name = player.name().to_string();
        let world_ranking_name = player_ranked_as(player);
        let represents: Vec<String> = player
            .representing()
            .map(str::to_owned)
            .into_iter()
            .collect();
        let (ac, gc) = looking
            .ids_of(&self.unit_of_work, stream, &world_ranking_name, &represents)
            .await?;
        // Every moment is never later than now, as a read model's moments never are, since an
        // event can say anything.
        self.unit_of_work
            .write(
                "insert into tournament_players
               (player_id, tournament_id, name, world_ranking_name, handicap, representing, flag,
                slug, changed_at, ac_world_ranking_id, gc_world_ranking_id, position,
                world_ranking_player_id)
             values ($1, $2, $3, $4, $5::numeric, $6, $7, $8,
                     least(to_timestamp($9 / 1000.0), now()), $10, $11, $12, $13)
             on conflict (player_id) do update
               set changed_at = excluded.changed_at,
                   name = excluded.name,
                   world_ranking_name = excluded.world_ranking_name,
                   handicap = excluded.handicap,
                   representing = excluded.representing,
                   flag = excluded.flag,
                   slug = coalesce(tournament_players.slug, excluded.slug),
                   ac_world_ranking_id = excluded.ac_world_ranking_id,
                   gc_world_ranking_id = excluded.gc_world_ranking_id,
                   world_ranking_player_id = excluded.world_ranking_player_id",
                &[
                    player.id().value().into(),
                    stream.into(),
                    (&name).into(),
                    (&world_ranking_name).into(),
                    player.handicap().into(),
                    player.representing().into(),
                    player.flag().map(ToString::to_string).into(),
                    (added.map(|(slug, _)| slug)).into(),
                    millis_of(occurred_at)?.into(),
                    ac.into(),
                    gc.into(),
                    (added.map_or(ORDER_STEP, |(_, position)| position)).into(),
                    player.world_ranking_player_id().into(),
                ],
            )
            .await?;
        Ok(())
    }
}
