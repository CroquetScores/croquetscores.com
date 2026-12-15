//! A tournament's teams and their players, added, changed, moved and archived.

use super::Tournament;
use super::competition_in_tournament::CompetitionShape;
use super::error::TournamentError;
use super::state::known_in_the_rankings_of_team;
use super::state::same_in_the_rankings;
use super::state::same_name;
use crate::accounts::asker::Asker;
use crate::events::{
    Event, Number, TeamAdded, TeamArchived, TeamMoved, TeamPlayerAdded, TeamPlayerAnonymised,
    TeamPlayerArchived, TeamPlayerMoved, TeamPlayerRestored, TeamPlayerUpdatedV2, TeamRestored,
    TeamUpdated, TeamsSpacedOut,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::orders::{Direction, order_after, order_past};
use crate::tournaments::team::{Team, TeamDetails, TeamId};
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};

impl Tournament {
    /// Its teams, lowest order first, the archived after all the others whatever their order.
    #[must_use]
    pub fn teams(&self) -> Vec<&Team> {
        let mut in_order: Vec<&Team> = self.state().teams.iter().collect();
        in_order.sort_by_key(|team| team.order());
        in_order
            .iter()
            .copied()
            .filter(|team| !team.archived())
            .chain(in_order.iter().copied().filter(|team| team.archived()))
            .collect()
    }

    pub(super) fn team_found(&self, id: &TeamId) -> Result<&Team, TournamentError> {
        self.state()
            .teams
            .iter()
            .find(|team| team.id() == id)
            .ok_or(TournamentError::NoSuchTeam)
    }

    // The team `teamId` and its player `id`, once the team is found and in use, and the player is
    // one the team has.
    pub(super) fn team_player_found(
        &self,
        team_id: &TeamId,
        id: &TeamPlayerId,
    ) -> Result<(&Team, &TeamPlayer), TournamentError> {
        let team = self.team_found(team_id)?;
        team.ensure_in_use().map_err(TournamentError::Team)?;
        let player = team
            .player_written(id.value())
            .ok_or(TournamentError::NoSuchTeamPlayer)?;
        Ok((team, player))
    }

    // What a team player is asked of when it is changed by a manager of a tournament not archived.
    pub(super) fn team_player_to_change(
        &self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        by: &Asker,
    ) -> Result<(&Team, &TeamPlayer), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.team_player_found(team_id, id)
    }

    // Another team's name or short name, archived or not, however it is capitalised: two teams
    // called alike could not be told apart, nor two tests called by the same short names. Name
    // first, then short name, for each other team in turn.
    pub(super) fn refuse_a_team_name_taken(&self, team: &Team) -> Result<(), TournamentError> {
        for other in self
            .state()
            .teams
            .iter()
            .filter(|other| other.id() != team.id())
        {
            if same_name(&other.name().to_string(), &team.name().to_string()) {
                return Err(TournamentError::TeamNameTaken);
            }
            if same_name(
                &other.short_name().to_string(),
                &team.short_name().to_string(),
            ) {
                return Err(TournamentError::TeamShortNameTaken);
            }
        }
        Ok(())
    }

    // Another player in `team` with the player's name, archived or not, however it is
    // capitalised. A player in another team may have it, since a player is always chosen from
    // their team.
    pub(super) fn refuse_a_team_player_name_taken(
        team: &Team,
        player: &TeamPlayer,
    ) -> Result<(), TournamentError> {
        let name = player.name().to_string();
        if team
            .players()
            .iter()
            .any(|other| other.id() != player.id() && same_name(&other.name().to_string(), &name))
        {
            return Err(TournamentError::TeamPlayerNameTaken);
        }
        Ok(())
    }

    // A step more than the highest order there is, for a team put last.
    pub(super) fn next_team_order(&self) -> i64 {
        order_after(self.state().teams.iter().map(Team::order))
    }

    // Refused where the tournament is not played by teams, which is where it has teams.
    pub(super) fn refuse_unless_played_by_teams(&self) -> Result<(), TournamentError> {
        if self.format().is_team_format() {
            Ok(())
        } else {
            Err(TournamentError::NotPlayedByTeams)
        }
    }

    /// That a team was added, as `details` say, found at a slug of its short name that no other team
    /// has, and given a step more than the highest order there is.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once archived,
    /// `Tournament.NotPlayedByTeams` where it is not played by teams, the team's own rules,
    /// `Tournament.TeamAlreadyAdded` where another team has the id, and `Tournament.TeamNameTaken`
    /// or `Tournament.TeamShortNameTaken` where another has the name or short name.
    ///
    /// # Panics
    ///
    /// Never in practice: a team's own rules have it made as a slug, `slugs_for` always has a last,
    /// the images there are make flags, a tournament is made by creating it or rebuilt from a
    /// stream that did, and what is recorded is what a tournament can apply. Nor where
    /// `order_after` does, and it says why it does not.
    pub fn add_team(
        &mut self,
        id: &TeamId,
        details: &TeamDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.refuse_unless_played_by_teams()?;
        Team::ensure_valid(details).map_err(TournamentError::Team)?;
        if self.state().teams.iter().any(|team| team.id() == id) {
            return Err(TournamentError::TeamAlreadyAdded);
        }
        let short = Slug::from_name(details.short_name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .teams
            .iter()
            .map(|team| team.slug().to_string())
            .collect();
        let slug = first_free(&short, id, &taken);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
        )]
        let team = Team::new(
            id.clone(),
            details,
            slug.clone(),
            self.next_team_order() as f64,
        )
        .map_err(TournamentError::Team)?;
        self.refuse_a_team_name_taken(&team)?;
        self.record(Event::TeamAdded(TeamAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
            flag: team.flag().map(ToString::to_string),
            slug: slug.to_string(),
            order: Number::from(team.order()),
        }));
        Ok(())
    }

    /// That the team `id` is now as `details` say, keeping its slug, its order and its players. An
    /// update that changes nothing records nothing.
    ///
    /// # Errors
    ///
    /// As `add_team` for who asks and whether it is archived, `Tournament.NoSuchTeam`, the team's
    /// own refusal of the update (`Team.Archived` for an archived team), and the name or short name
    /// taken by another team.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply, and the images there are
    /// make flags.
    pub fn update_team(
        &mut self,
        id: &TeamId,
        details: &TeamDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.team_found(id)?;
        let team = found.update(details).map_err(TournamentError::Team)?;
        self.refuse_a_team_name_taken(&team)?;
        if team.name() == found.name()
            && team.short_name() == found.short_name()
            && team.flag().map(ToString::to_string) == found.flag().map(ToString::to_string)
        {
            return Ok(());
        }
        self.record(Event::TeamUpdated(TeamUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            name: team.name().to_string(),
            short_name: team.short_name().to_string(),
            flag: team.flag().map(ToString::to_string),
        }));
        Ok(())
    }

    /// That the team `id` is set aside, with its players. A team in a test that is not archived is
    /// refused, since the test would then be against a team no longer there. It is put last, as an
    /// archived player is. Archiving one that is archived records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team`, for who asks and whether it is archived, `Team.InATest` for a team in a
    /// test, and `Tournament.NoSuchTeam`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply. Nor where `order_after`
    /// does, and it says why it does not.
    pub fn archive_team(
        &mut self,
        id: &TeamId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.team_found(id)?;
        if found.archived() {
            return Ok(());
        }
        found
            .archive(self.team_in_a_test(id))
            .map_err(TournamentError::Team)?;
        self.record(Event::TeamArchived(TeamArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            order: Number::from(self.next_team_order()),
        }));
        Ok(())
    }

    /// Whether the team `id` plays in a test that is not archived, which is what stops it being
    /// archived, so that whatever lists the teams says so as archiving would.
    #[must_use]
    pub fn team_in_a_test(&self, id: &TeamId) -> bool {
        self.state().competitions.iter().any(|competition| {
            !competition.reference.archived()
                && matches!(
                    &competition.shape,
                    CompetitionShape::Test { first_team, second_team, .. }
                        if first_team == id || second_team == id
                )
        })
    }

    /// That the archived team `id` is restored. One that is not records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team`, for who asks and whether it is archived, and `Tournament.NoSuchTeam`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn restore_team(
        &mut self,
        id: &TeamId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.team_found(id)?.archived() {
            return Ok(());
        }
        self.record(Event::TeamRestored(TeamRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the team `id` is moved a place among those not archived, as a player is: given the order
    /// halfway between the two it now comes between, with every team spaced out again first where
    /// there is no room. Moving the first up or the last down records nothing.
    ///
    /// # Errors
    ///
    /// As `restore_team`, and `Team.Archived` for an archived team.
    ///
    /// # Panics
    ///
    /// Never in practice: once the teams are spaced out there is room to move into, and what is
    /// recorded is what a tournament can apply. Nor where `order_past` does, and it says why it
    /// does not.
    pub fn move_team(
        &mut self,
        id: &TeamId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.team_found(id)?
            .ensure_movable()
            .map_err(TournamentError::Team)?;
        let Some(order) = self.moved_team_order(id, direction, by, at) else {
            return Ok(());
        };
        self.record(Event::TeamMoved(TeamMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    // The order a team moved past its neighbour is given, spacing the teams out first where there is
    // no room, as `movePlayer` does; nothing where there is nowhere for it to go.
    pub(super) fn moved_team_order(
        &mut self,
        id: &TeamId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Option<i64> {
        let in_use = self.ordered_teams(|team| !team.archived());
        let place = in_use.iter().position(|written| written == id.value())?;
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))?
        .clone();
        let order_past_passed = |tournament: &Self| {
            let all = tournament.ordered_teams(|_| true);
            let orders: Vec<i64> = all
                .iter()
                .map(|written| {
                    tournament
                        .state()
                        .team_written(written)
                        .map_or(0, Team::order)
                })
                .collect();
            let at = all.iter().position(|written| *written == passed)?;
            order_past(&orders, at, direction)
        };
        if let Some(order) = order_past_passed(self) {
            return Some(order);
        }
        let team_ids = self.ordered_teams(|_| true);
        self.record(Event::TeamsSpacedOut(TeamsSpacedOut {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_ids,
        }));
        order_past_passed(self)
    }

    // The ids of the teams in the order they are listed, lowest order first and the archived
    // among those at their own place, that `keep` says.
    pub(super) fn ordered_teams(&self, keep: impl Fn(&Team) -> bool) -> Vec<String> {
        let mut teams: Vec<&Team> = self
            .state()
            .teams
            .iter()
            .filter(|team| keep(team))
            .collect();
        teams.sort_by_key(|team| team.order());
        teams.iter().map(|team| team.id().to_string()).collect()
    }

    /// That a player was added to the team `team_id`, as `details` say, given a step more than the
    /// highest order in the team, and found at a slug of their name that no player of any team has.
    ///
    /// # Errors
    ///
    /// As `add_team` for who asks and whether it is archived, `Tournament.NoSuchTeam`,
    /// `Team.Archived` where the team is archived, the player's own rules, `Tournament.TeamPlayerAlreadyAdded`
    /// where a player in any team has the id, and `Team.PlayerNameTaken` where another in the team has
    /// the name.
    ///
    /// # Panics
    ///
    /// Never in practice: a name that passes is one a slug can be made of, `slugs_for` always has a
    /// last, and what is recorded is what a tournament can apply. Nor where `order_after` does, and
    /// it says why it does not.
    pub fn add_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        details: &TeamPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let team = self.team_found(team_id)?;
        team.ensure_in_use().map_err(TournamentError::Team)?;
        let details = TeamPlayerDetails {
            world_ranking_player_id: self.tied_where_ranked(details.world_ranking_player_id),
            ..known_in_the_rankings_of_team(details)
        };
        TeamPlayer::ensure_valid(&details).map_err(TournamentError::TeamPlayer)?;
        let name = Slug::from_name(details.name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .teams
            .iter()
            .flat_map(|each| {
                each.players()
                    .into_iter()
                    .map(|other| other.slug().to_string())
            })
            .collect();
        let slug = first_free(&name, id, &taken);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
        )]
        let player = TeamPlayer::new(
            id.clone(),
            &details,
            slug.clone(),
            order_after(team.players().iter().map(|other| other.order())) as f64,
        )
        .map_err(TournamentError::TeamPlayer)?;
        if self
            .state()
            .teams
            .iter()
            .any(|each| each.player_written(id.value()).is_some())
        {
            return Err(TournamentError::TeamPlayerAlreadyAdded);
        }
        Self::refuse_a_team_player_name_taken(team, &player)?;
        self.record(Event::TeamPlayerAdded(TeamPlayerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            name: player.name().to_string(),
            slug: slug.to_string(),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
            order: Number::from(player.order()),
        }));
        Ok(())
    }

    /// That the player `id` of the team `team_id` now has the details given. An update that changes
    /// nothing records nothing.
    ///
    /// # Errors
    ///
    /// As `add_team_player` for who asks and the team, `Tournament.NoSuchTeam`, `Team.NoSuchPlayer`,
    /// the player's own refusal (`TeamPlayer.Archived` for an archived one), and
    /// `Team.PlayerNameTaken`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn update_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        details: &TeamPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let tie = self.tied_where_ranked(details.world_ranking_player_id);
        let (team, found) = self.team_player_to_change(team_id, id, by)?;
        let player = found
            .update(&TeamPlayerDetails {
                world_ranking_player_id: tie,
                ..known_in_the_rankings_of_team(details)
            })
            .map_err(TournamentError::TeamPlayer)?;
        Self::refuse_a_team_player_name_taken(team, &player)?;
        if player.name() == found.name() && same_in_the_rankings(&player, found) {
            return Ok(());
        }
        self.record(Self::team_player_updated(
            team_id,
            &player,
            Some(by.account().to_string()),
            at,
        ));
        Ok(())
    }

    /// That the player `id` of the team `team_id` is anonymised, as a tournament's player is
    /// (`anonymise_player`, `anonymise_team_player.feature`). An archived player, a player of an
    /// archived team and a player of an archived tournament are anonymised all the same.
    /// Anonymising one who is anonymised records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NoSuchTeam` where there is no such team, and `Team.NoSuchPlayer` where it has no
    /// such player.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn anonymise_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let player = self
            .team_found(team_id)?
            .player_written(id.value())
            .ok_or(TournamentError::NoSuchTeamPlayer)?;
        if player.anonymised() {
            return Ok(());
        }
        self.record(Event::TeamPlayerAnonymised(TeamPlayerAnonymised {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    pub(super) fn team_player_updated(
        team_id: &TeamId,
        player: &TeamPlayer,
        created_by: Option<String>,
        at: ReadOnlyDate,
    ) -> Event {
        Event::TeamPlayerUpdatedV2(TeamPlayerUpdatedV2 {
            created_by,
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
        })
    }

    /// That the player `id` of the team `team_id` is set aside. Whether they have played games is
    /// not the tournament's to know, so whatever asks says, and the player refuses if they have. They
    /// are put last in their team. Archiving one who is archived records nothing.
    ///
    /// # Errors
    ///
    /// As `update_team_player`, and `TeamPlayer.HasGames` for a player who has played games.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply. Nor where `order_after`
    /// does, and it says why it does not.
    pub fn archive_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        has_played_games: bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (team, found) = self.team_player_to_change(team_id, id, by)?;
        if found.archived() {
            return Ok(());
        }
        found
            .archive(has_played_games)
            .map_err(TournamentError::TeamPlayer)?;
        let order = order_after(team.players().iter().map(|other| other.order()));
        self.record(Event::TeamPlayerArchived(TeamPlayerArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the archived player `id` of the team `team_id` is restored. One who is not records
    /// nothing.
    ///
    /// # Errors
    ///
    /// As `update_team_player`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn restore_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (_, found) = self.team_player_to_change(team_id, id, by)?;
        if !found.archived() {
            return Ok(());
        }
        self.record(Event::TeamPlayerRestored(TeamPlayerRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the player `id` of the team `team_id` is moved a place among the team's players not
    /// archived, as a tournament's player is. Another team's players are no part of it.
    ///
    /// # Errors
    ///
    /// As `update_team_player`, and `TeamPlayer.Archived` for an archived player.
    ///
    /// # Panics
    ///
    /// Never in practice: once the team's players are spaced out there is room to move into, and
    /// what is recorded is what a tournament can apply. Nor where `order_past` does, and it says
    /// why it does not.
    pub fn move_team_player(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let (_, found) = self.team_player_to_change(team_id, id, by)?;
        found.ensure_in_use().map_err(TournamentError::TeamPlayer)?;
        let Some(order) = self.moved_team_player_order(team_id, id, direction, by, at) else {
            return Ok(());
        };
        self.record(Event::TeamPlayerMoved(TeamPlayerMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the player `id` of the team `team_id` now has the world ranking name `world_ranking_name`,
    /// their name where it is blank, tied to the world ranking player `world_ranking_player_id`, or
    /// to nobody where it is nothing, and nothing else changed. Changing it to what it is, tied as
    /// it is, records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManagerOrRankingOfficer` unless `by` may change world ranking names,
    /// `Tournament.Archived` once archived, `Tournament.NoWorldRankings` where the sport has none,
    /// `Tournament.NoSuchTeam`, `Team.Archived`, `Team.NoSuchPlayer`, and the player's own refusal.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// and what is recorded is what a tournament can apply.
    pub fn change_team_player_world_ranking_name(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        world_ranking_name: &str,
        world_ranking_player_id: Option<&str>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        if !self.may_change_world_ranking_names(by) {
            return Err(TournamentError::NotAManagerOrRankingOfficer);
        }
        self.refuse_once_archived()?;
        if !self.sport().has_world_rankings() {
            return Err(TournamentError::NoWorldRankings);
        }
        let (_, found) = self.team_player_found(team_id, id)?;
        let name = found.name().to_string();
        let player = found
            .update(&known_in_the_rankings_of_team(&TeamPlayerDetails {
                name: &name,
                world_ranking_name: Some(world_ranking_name),
                world_ranking_player_id,
            }))
            .map_err(TournamentError::TeamPlayer)?;
        if same_in_the_rankings(&player, found) {
            return Ok(());
        }
        self.record(Self::team_player_updated(
            team_id,
            &player,
            Some(by.account().to_string()),
            at,
        ));
        Ok(())
    }
}
