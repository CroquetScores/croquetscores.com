//! What is in each tournament, as `read_models/tournament_contents.rs` keeps it: its teams and
//! their players, added, changed, moved and anonymised.

use std::str::FromStr;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_domain::events::Event;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};

use crate::world_rankings::ids::look_for_ids_again;

use super::competitions::position;
use super::looking::Looking;
use super::{ANONYMISE_TEAM_PLAYER, TournamentContents, millis_of};

// The same of a team, and of a team's player.
fn team_of(id: &str, details: &TeamDetails<'_>) -> Result<Team, Failure> {
    let id = TeamId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(Team::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

pub(super) fn team_player_of(
    id: &str,
    details: &TeamPlayerDetails<'_>,
) -> Result<TeamPlayer, Failure> {
    let id = TeamPlayerId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(TeamPlayer::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

const TEAM_MOVED: &str = "update tournament_teams
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where team_id = $1";

const TEAM_PLAYER_MOVED: &str = "update tournament_team_players
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where player_id = $1";

pub(super) fn team_player_ranked_as(player: &TeamPlayer) -> String {
    player
        .world_ranking_name()
        .map_or_else(|| player.name().to_string(), ToString::to_string)
}

// The same of a team's player.
pub(super) fn team_player_said(event: &Event) -> Option<(&str, TeamPlayerDetails<'_>)> {
    let (id, name, world_ranking_name, world_ranking_player_id) = match event {
        Event::TeamPlayerAdded(added) => (
            &added.player_id,
            &added.name,
            &added.world_ranking_name,
            &added.world_ranking_player_id,
        ),
        Event::TeamPlayerUpdated(updated) => (
            &updated.player_id,
            &updated.name,
            &updated.world_ranking_name,
            &updated.world_ranking_player_id,
        ),
        Event::TeamPlayerUpdatedV2(updated) => (
            &updated.player_id,
            &updated.name,
            &updated.world_ranking_name,
            &updated.world_ranking_player_id,
        ),
        _ => return None,
    };
    Some((
        id.as_str(),
        TeamPlayerDetails {
            name,
            world_ranking_name: world_ranking_name.as_deref(),
            world_ranking_player_id: world_ranking_player_id.as_deref(),
        },
    ))
}

impl TournamentContents {
    // Each team and team player is written alone, as its event says, so that a tournament with
    // many teams changes one row for each event rather than every one of them.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    pub(super) async fn project_teams(
        &self,
        stream: &str,
        event: &Event,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        match event {
            Event::TeamAdded(added) => {
                let team = team_of(
                    &added.team_id,
                    &TeamDetails {
                        name: &added.name,
                        short_name: &added.short_name,
                        flag: added.flag.as_deref(),
                    },
                )?;
                self.keep_team(
                    stream,
                    &team,
                    Some(position(&added.order)?),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamUpdated(updated) => {
                let team = team_of(
                    &updated.team_id,
                    &TeamDetails {
                        name: &updated.name,
                        short_name: &updated.short_name,
                        flag: updated.flag.as_deref(),
                    },
                )?;
                self.keep_team(stream, &team, None, &updated.occurred_at, looking)
                    .await?;
            }
            Event::TeamArchived(archived) => {
                self.write_moved(
                    "update tournament_teams
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where team_id = $1",
                    &archived.team_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TeamRestored(restored) => {
                self.write_moment(
                    "update tournament_teams
                        set archived = false, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where team_id = $1",
                    &restored.team_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TeamMoved(moved) => {
                self.write_moved(
                    TEAM_MOVED,
                    &moved.team_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TeamsSpacedOut(spaced) => {
                for (place, team) in (1..).zip(&spaced.team_ids) {
                    self.write_moved(TEAM_MOVED, team, place * ORDER_STEP, &spaced.occurred_at)
                        .await?;
                }
            }
            Event::TeamPlayerAdded(added) => {
                let player = team_player_of(
                    &added.player_id,
                    &TeamPlayerDetails {
                        name: &added.name,
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &added.team_id,
                    &player,
                    Some((&added.slug, position(&added.order)?)),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamPlayerUpdated(updated) => {
                let player = team_player_of(
                    &updated.player_id,
                    &TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &updated.team_id,
                    &player,
                    None,
                    &updated.occurred_at,
                    looking,
                )
                .await?;
            }
            // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
            Event::TeamPlayerUpdatedV2(updated) => {
                let player = team_player_of(
                    &updated.player_id,
                    &TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &updated.team_id,
                    &player,
                    None,
                    &updated.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamPlayerArchived(archived) => {
                self.write_moved(
                    "update tournament_team_players
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where player_id = $1",
                    &archived.player_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerRestored(restored) => {
                self.write_moment(
                    "update tournament_team_players
                        set archived = false, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where player_id = $1",
                    &restored.player_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerAnonymised(anonymised) => {
                self.anonymise(
                    ANONYMISE_TEAM_PLAYER,
                    &anonymised.player_id,
                    None,
                    &anonymised.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerMoved(moved) => {
                self.write_moved(
                    TEAM_PLAYER_MOVED,
                    &moved.player_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayersSpacedOut(spaced) => {
                for (place, player) in (1..).zip(&spaced.player_ids) {
                    self.write_moved(
                        TEAM_PLAYER_MOVED,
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

    // The team as it is now. Its place is only said when it is added, or moved, so an update keeps
    // the one it has. What a team is called is what its players are told apart by, so their world
    // ranking ids are looked for again.
    async fn keep_team(
        &self,
        stream: &str,
        team: &Team,
        position: Option<i64>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let (name, short_name) = (team.name().to_string(), team.short_name().to_string());
        self.unit_of_work
            .write(
                "insert into tournament_teams
               (team_id, tournament_id, name, short_name, position, changed_at, flag)
             values ($1, $2, $3, $4, $5, least(to_timestamp($6 / 1000.0), now()), $7)
             on conflict (team_id) do update
               set name = excluded.name, short_name = excluded.short_name,
                   changed_at = excluded.changed_at, flag = excluded.flag",
                &[
                    team.id().value().into(),
                    stream.into(),
                    (&name).into(),
                    (&short_name).into(),
                    position.unwrap_or(ORDER_STEP).into(),
                    millis_of(occurred_at)?.into(),
                    team.flag().map(ToString::to_string).into(),
                ],
            )
            .await?;
        looking
            .teams
            .insert(team.id().value().to_owned(), vec![short_name, name]);
        let mut connection = self.unit_of_work.connection_after_sending().await?;
        look_for_ids_again(connection.get(), None, Some(stream)).await?;
        Ok(())
    }

    // The team's player as they are now. Their slug and place are only said when they are added,
    // so an update keeps the ones they have. Their world ranking id is looked for by what they and
    // their team are called, in the tournament's sport and country.
    async fn keep_team_player(
        &self,
        stream: &str,
        team: &str,
        player: &TeamPlayer,
        added: Option<(&str, i64)>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let name = player.name().to_string();
        let world_ranking_name = team_player_ranked_as(player);
        // In the sport and country of the tournament whose events these are, since a tournament's
        // events name only its own teams.
        let (ac, gc) = match looking.team_called(&self.unit_of_work, team).await? {
            Some(called) => {
                looking
                    .ids_of(&self.unit_of_work, stream, &world_ranking_name, &called)
                    .await?
            }
            // A team that is not kept is in no tournament, so has no sport to look in.
            None => (None, None),
        };
        self.unit_of_work
            .write(
                "insert into tournament_team_players
               (player_id, team_id, name, world_ranking_name, position, changed_at, slug,
                ac_world_ranking_id, gc_world_ranking_id, world_ranking_player_id)
             values ($1, $2, $3, $4, $5, least(to_timestamp($6 / 1000.0), now()), $7, $8, $9,
                     $10)
             on conflict (player_id) do update
               set name = excluded.name,
                   world_ranking_name = excluded.world_ranking_name,
                   changed_at = excluded.changed_at,
                   slug = coalesce(tournament_team_players.slug, excluded.slug),
                   ac_world_ranking_id = excluded.ac_world_ranking_id,
                   gc_world_ranking_id = excluded.gc_world_ranking_id,
                   world_ranking_player_id = excluded.world_ranking_player_id",
                &[
                    player.id().value().into(),
                    team.into(),
                    (&name).into(),
                    (&world_ranking_name).into(),
                    (added.map_or(ORDER_STEP, |(_, position)| position)).into(),
                    millis_of(occurred_at)?.into(),
                    (added.map(|(slug, _)| slug)).into(),
                    ac.into(),
                    gc.into(),
                    player.world_ranking_player_id().into(),
                ],
            )
            .await?;
        Ok(())
    }
}
