//! A tournament's players, and how they are added, changed, moved and archived.

use super::Tournament;
use super::error::TournamentError;
use super::state::known_in_the_rankings;
use super::state::same_name;
use super::state::same_player;
use crate::accounts::asker::Asker;
use crate::events::{
    Event, Number, TournamentPlayerAdded, TournamentPlayerAnonymised, TournamentPlayerArchived,
    TournamentPlayerMoved, TournamentPlayerRestored, TournamentPlayerUpdatedV2,
    TournamentPlayersSpacedOut,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::anonymised_player::{PairSide, anonymised_name_of, anonymised_on_side};
use crate::tournaments::free_slugs::first_free;
use crate::tournaments::orders::{
    Direction, Moving, NoSuchPlace, order_after, order_past, passing,
};
use crate::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};

impl Tournament {
    /// Its players, lowest order first, the archived after all the others whatever their order.
    #[must_use]
    pub fn players(&self) -> Vec<&TournamentPlayer> {
        let in_order = self.players_by_order();
        in_order
            .iter()
            .copied()
            .filter(|player| !player.archived())
            .chain(in_order.iter().copied().filter(|player| player.archived()))
            .collect()
    }

    // Every player lowest order first, archived or not: the order that room to move into and
    // spacing out are reckoned in, since an archived player's order still counts, wherever they
    // are listed. Players of the same order are in the order they were first added.
    pub(super) fn players_by_order(&self) -> Vec<&TournamentPlayer> {
        let mut players: Vec<&TournamentPlayer> = self.state().players.iter().collect();
        players.sort_by_key(|player| player.order());
        players
    }

    // A step more than the highest order there is, for a player put last: one added, or one
    // archived. Archived players still count, so that no order is ever given twice.
    pub(super) fn next_player_order(&self) -> i64 {
        order_after(self.state().players.iter().map(TournamentPlayer::order))
    }

    pub(super) fn player_found(
        &self,
        id: &TournamentPlayerId,
    ) -> Result<&TournamentPlayer, TournamentError> {
        self.state()
            .players
            .iter()
            .find(|player| player.id() == id)
            .ok_or(TournamentError::NoSuchPlayer)
    }

    // Another player's name, archived or not, however it is capitalised. An archived player
    // keeps theirs, since the two could not be told apart if they were restored.
    pub(super) fn refuse_a_player_name_taken(
        &self,
        player: &TournamentPlayer,
    ) -> Result<(), TournamentError> {
        let name = player.name().to_string();
        if self
            .state()
            .players
            .iter()
            .any(|other| other != player && same_name(&other.name().to_string(), &name))
        {
            return Err(TournamentError::PlayerNameTaken);
        }
        Ok(())
    }

    // A tournament played by teams is played between its teams' players, so it has no players
    // of its own, nor blocks, knockouts or Swiss.
    pub(super) fn refuse_once_played_by_teams(&self) -> Result<(), TournamentError> {
        if self.format().is_team_format() {
            Err(TournamentError::PlayedByTeams)
        } else {
            Ok(())
        }
    }

    /// That a player was added, as `details` say, given a step more than the highest order
    /// there is, and found at the first slug of their name that no other player has, archived
    /// or not.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, `Tournament.PlayedByTeams` where it is played by teams, whatever a player
    /// refuses of `details`, `Tournament.PlayerAlreadyAdded` where another player has the id
    /// and `Tournament.PlayerNameTaken` where another has the name.
    ///
    /// # Panics
    ///
    /// Never in practice: a name that passes is one a slug can be made of, `slugs_for` always has a
    /// last, the images there are make flags, a tournament is made by creating it or rebuilt from a
    /// stream that did, and what is recorded is what a tournament can apply. Nor where
    /// `order_after` does, and it says why it does not.
    pub fn add_player(
        &mut self,
        id: TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.refuse_once_played_by_teams()?;
        let details = TournamentPlayerDetails {
            world_ranking_player_id: self.tied_where_ranked(details.world_ranking_player_id),
            ..known_in_the_rankings(details)
        };
        // Asked what a player is first, so that a name that is no name is refused as one
        // rather than as a slug that cannot be made of it.
        TournamentPlayer::ensure_valid(&details).map_err(TournamentError::Player)?;
        let slug = Slug::from_name(details.name).map_err(TournamentError::Slug)?;
        let taken: Vec<String> = self
            .state()
            .players
            .iter()
            .map(|player| player.slug().to_string())
            .collect();
        let slug = first_free(&slug, &id, &taken);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of a tournament's things is far below 2^53, so it is held exactly"
        )]
        let player = TournamentPlayer::new(id, &details, slug, self.next_player_order() as f64)
            .map_err(TournamentError::Player)?;
        if self.player_found(player.id()).is_ok() {
            return Err(TournamentError::PlayerAlreadyAdded);
        }
        self.refuse_a_player_name_taken(&player)?;
        self.record(Event::TournamentPlayerAdded(TournamentPlayerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            representing: player.representing().map(str::to_owned),
            handicap: player.handicap().map(str::to_owned),
            flag: player.flag().map(ToString::to_string),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
            slug: player.slug().to_string(),
            order: Number::from(player.order()),
        }));
        Ok(())
    }

    // In the second version, which says who caused it where an account did (`events.feature`).
    pub(super) fn player_updated(
        player: &TournamentPlayer,
        created_by: Option<String>,
        at: ReadOnlyDate,
    ) -> Event {
        Event::TournamentPlayerUpdatedV2(TournamentPlayerUpdatedV2 {
            created_by,
            occurred_at: at.to_iso_string(),
            player_id: player.id().to_string(),
            name: player.name().to_string(),
            representing: player.representing().map(str::to_owned),
            handicap: player.handicap().map(str::to_owned),
            flag: player.flag().map(ToString::to_string),
            world_ranking_name: player.world_ranking_name().map(ToString::to_string),
            world_ranking_player_id: player.world_ranking_player_id().map(str::to_owned),
        })
    }

    /// That the player `id` is now as `details` say. An update that changes nothing records
    /// nothing. A player updated to no world ranking name is known by their name as it is then,
    /// not by the name they had (`update_player.feature`).
    ///
    /// # Errors
    ///
    /// As `add_player` for who asks and whether it is archived, `Tournament.NoSuchPlayer` where
    /// there is no such player, whatever the player refuses, and `Tournament.PlayerNameTaken`
    /// where another has the name.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply, and the images there are
    /// make flags.
    pub fn update_player(
        &mut self,
        id: &TournamentPlayerId,
        details: &TournamentPlayerDetails<'_>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let tie = self.tied_where_ranked(details.world_ranking_player_id);
        let found = self.player_found(id)?;
        let player = found
            .update(&TournamentPlayerDetails {
                world_ranking_player_id: tie,
                ..known_in_the_rankings(details)
            })
            .map_err(TournamentError::Player)?;
        self.refuse_a_player_name_taken(&player)?;
        if same_player(&player, found) {
            return Ok(());
        }
        self.record(Self::player_updated(
            &player,
            Some(by.account().to_string()),
            at,
        ));
        Ok(())
    }

    /// That the player `id` is set aside. Whether they have played any games is not the
    /// tournament's to know, so whatever asks says, and the player refuses if they have. They
    /// are out of the way, so they are put last, given a step more than the highest order there
    /// is, and keep that order if they are restored. Archiving one who is archived records
    /// nothing.
    ///
    /// # Errors
    ///
    /// As `update_player`, and `TournamentPlayer.HasGames` for a player who has played games.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply. Nor where `order_after`
    /// does, and it says why it does not.
    pub fn archive_player(
        &mut self,
        id: &TournamentPlayerId,
        has_played_games: bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let found = self.player_found(id)?;
        if found.archived() {
            return Ok(());
        }
        found
            .archive(has_played_games)
            .map_err(TournamentError::Player)?;
        self.record(Event::TournamentPlayerArchived(TournamentPlayerArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(self.next_player_order()),
        }));
        Ok(())
    }

    /// That the player `id` is moved a place among those not archived: given the order halfway
    /// between the two they now come between, rounded down, with every player spaced out again
    /// first where there is no whole number left in the room. An archived player keeps their
    /// order and still counts. Moving the first up or the last down records nothing, since
    /// there is nowhere for them to go.
    ///
    /// # Errors
    ///
    /// As `update_player`, and `TournamentPlayer.Archived` for an archived player.
    ///
    /// # Panics
    ///
    /// Never in practice: once the players are spaced out there is room to move into, and what is
    /// recorded is what a tournament can apply. Nor where `order_past` does, and it says why it
    /// does not.
    pub fn move_player(
        &mut self,
        id: &TournamentPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.put_player(id, Moving::Way(direction), by, at)
    }

    /// That the player `id` is put in `place` among those not archived, the first being 1: just
    /// before whoever is there where that is higher up, just after them where it is lower down,
    /// given their order as a move up or down past them would give it. The archived are not
    /// counted, since a list of the players in use does not show them. Putting a player in the
    /// place they have records nothing.
    ///
    /// # Errors
    ///
    /// As `move_player`, and `Tournament.NoSuchPlace` for a place the players in use do not have.
    ///
    /// # Panics
    ///
    /// Never in practice, as `move_player` says.
    pub fn place_player(
        &mut self,
        id: &TournamentPlayerId,
        place: i64,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.put_player(id, Moving::To(place), by, at)
    }

    // What moving a player a place and putting them in one share: both put them past one of those
    // in use, which is where a move up or down and a place differ.
    fn put_player(
        &mut self,
        id: &TournamentPlayerId,
        moving: Moving,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        self.player_found(id)?
            .ensure_movable()
            .map_err(TournamentError::Player)?;
        let in_use: Vec<&TournamentPlayer> = self
            .players_by_order()
            .into_iter()
            .filter(|player| !player.archived())
            .collect();
        let place = in_use
            .iter()
            .position(|player| player.id() == id)
            .expect("a player there is, not archived, is in use");
        let Some((passed, direction)) = passing(place, in_use.len(), moving)
            .map_err(|NoSuchPlace| TournamentError::NoSuchPlace)?
        else {
            return Ok(());
        };
        let passed = in_use
            .get(passed)
            .map(|player| player.id().clone())
            .expect("the place passed is one of those in use");
        let order_past_passed = |tournament: &Self| {
            let all = tournament.players_by_order();
            let orders: Vec<i64> = all.iter().map(|player| player.order()).collect();
            let at = all
                .iter()
                .position(|player| *player.id() == passed)
                .expect("the player passed is one of the players");
            order_past(&orders, at, direction)
        };
        let mut order = order_past_passed(self);
        if order.is_none() {
            let player_ids = self
                .players_by_order()
                .iter()
                .map(|player| player.id().to_string())
                .collect();
            self.record(Event::TournamentPlayersSpacedOut(
                TournamentPlayersSpacedOut {
                    created_by: by.account().to_string(),
                    occurred_at: at.to_iso_string(),
                    player_ids,
                },
            ));
            order = order_past_passed(self);
        }
        let order = order.expect("spaced out, there is room to move into");
        self.record(Event::TournamentPlayerMoved(TournamentPlayerMoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
        Ok(())
    }

    /// That the archived player `id` is restored. One who is not records nothing.
    ///
    /// # Errors
    ///
    /// As `update_player` for who asks, whether it is archived and whether there is such a
    /// player.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn restore_player(
        &mut self,
        id: &TournamentPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.player_found(id)?.archived() {
            return Ok(());
        }
        self.record(Event::TournamentPlayerRestored(TournamentPlayerRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            player_id: id.to_string(),
        }));
        Ok(())
    }

    /// That the player `id` is anonymised: called, found and known in the world rankings by what
    /// an anonymised player is, from their id, tied to no world ranking player, and nothing else
    /// about them changed
    /// (`anonymise_player.feature`). What is recorded holds nothing of the person. Who may ask is
    /// the application's to say, since it is nobody the tournament knows of. An archived player,
    /// and a player of an archived tournament, is anonymised all the same, since archiving keeps a
    /// name and this takes it away. Anonymising one who is anonymised whole records nothing; a pair
    /// with one side anonymised is anonymised whole all the same, since the partner may ask too.
    ///
    /// # Errors
    ///
    /// `Tournament.NoSuchPlayer` where there is no such player.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn anonymise_player(
        &mut self,
        id: &TournamentPlayerId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        if self.player_found(id)?.anonymised_whole() {
            return Ok(());
        }
        self.record_anonymised(id, None, by, at);
        Ok(())
    }

    /// That the `side` of the pair `id` is anonymised, and the partner keeps their name: the pair
    /// is called by its name made again with the anonymous name in place of that side, and is
    /// otherwise anonymised as `anonymise_player` does it (`anonymise_player.feature`). Where the
    /// other side is anonymised already, the pair is anonymised whole. Anonymising the side
    /// anonymised already, or a pair anonymised whole, records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NoSuchPlayer` where there is no such player, and `Tournament.NotAPair` where
    /// their name is not a pair's.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn anonymise_pair_side(
        &mut self,
        id: &TournamentPlayerId,
        side: PairSide,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        let player = self.player_found(id)?;
        if player.anonymised_whole() {
            return Ok(());
        }
        let name = player.name().as_str().to_owned();
        let called = anonymised_on_side(&name, id.uuid(), side).ok_or(TournamentError::NotAPair)?;
        if called == name {
            return Ok(());
        }
        // Called by its id alone, it is said by the id alone, as a player anonymised whole is; and
        // so is a pair whose new name is longer than a name may be, which the tournament could not
        // read back.
        let said = (called != anonymised_name_of(id.uuid())
            && player.anonymise_as(&called).is_ok())
        .then_some(called);
        self.record_anonymised(id, said, by, at);
        Ok(())
    }

    fn record_anonymised(
        &mut self,
        id: &TournamentPlayerId,
        name: Option<String>,
        by: &Asker,
        at: ReadOnlyDate,
    ) {
        self.record(Event::TournamentPlayerAnonymised(
            TournamentPlayerAnonymised {
                created_by: by.account().to_string(),
                occurred_at: at.to_iso_string(),
                player_id: id.to_string(),
                name,
            },
        ));
    }

    // The world ranking player a player is to be tied to, where the sport has world ranking players
    // (`add_player.feature`): in any other there is nobody to be tied to, whatever was given.
    // Asked only where a player is added or changed, since the sport an event was recorded in is
    // the one it was asked of then.
    pub(super) fn tied_where_ranked<'a>(&self, tie: Option<&'a str>) -> Option<&'a str> {
        if self.sport().has_world_rankings() {
            tie
        } else {
            None
        }
    }

    /// Whether `by` may change its players' world ranking names: whoever may manage it, or an
    /// account asking as a world ranking officer, which may do that to every tournament of a
    /// sport ranked across the world that it holds the role for, and nothing else. In any other
    /// sport there are no rankings for it to look after, and in one it holds no role for they
    /// are not its to.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did.
    #[must_use]
    pub fn may_change_world_ranking_names(&self, by: &Asker) -> bool {
        self.may_manage(by)
            || (self.sport().has_world_rankings() && by.looks_after(self.sport().code()))
    }

    /// That the player `id`'s world ranking name is now `world_ranking_name`, their name where
    /// it is blank, tied to the world ranking player `world_ranking_player_id`, or to nobody where
    /// it is nothing, and nothing else about them changed. Recorded as the player being updated.
    /// Changing it to what it is, tied as it is, records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManagerOrRankingOfficer` unless `by` may change world ranking names,
    /// `Tournament.Archived` once it is archived, `Tournament.NoWorldRankings` where the sport
    /// has none, `Tournament.NoSuchPlayer`, and whatever the player refuses.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// what is recorded is what a tournament can apply, and the images there are make flags.
    pub fn change_world_ranking_name(
        &mut self,
        id: &TournamentPlayerId,
        world_ranking_name: &str,
        world_ranking_player_id: Option<&str>,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        if !self.may_change_world_ranking_names(by) {
            return Err(TournamentError::NotAManagerOrRankingOfficer);
        }
        self.refuse_once_archived()?;
        // A sport with no world rankings of its own has no world ranking name to change: one
        // given when a player is added or updated is kept, but there is no officer to say
        // another is better.
        if !self.sport().has_world_rankings() {
            return Err(TournamentError::NoWorldRankings);
        }
        let found = self.player_found(id)?;
        let name = found.name().to_string();
        let flag = found.flag().map(ToString::to_string);
        let player = found
            .update(&known_in_the_rankings(&TournamentPlayerDetails {
                name: &name,
                representing: found.representing(),
                handicap: found.handicap(),
                flag: flag.as_deref(),
                world_ranking_name: Some(world_ranking_name),
                world_ranking_player_id,
            }))
            .map_err(TournamentError::Player)?;
        if same_player(&player, found) {
            return Ok(());
        }
        self.record(Self::player_updated(
            &player,
            Some(by.account().to_string()),
            at,
        ));
        Ok(())
    }
}
