//! A tournament: created on a website, and run by its managers.
//!
//! Everything it is, it says was caused by whoever asked for it, since organising a
//! tournament is many people's work. Whoever creates it is its first manager, and only a
//! manager can change it afterwards, so every operation that changes it is told who asks and
//! asks that before anything else. Its scorers enter scores, which nothing records yet, and
//! can do nothing else. Writing commentary is not a change of that kind: any account may
//! (`allow_writing_commentary`).
//!
//! What it is given is refused as each value would be on its own before it gets here; what
//! the tournament refuses is what it asks of them together, and of them against what it
//! already holds.

mod competition_in_tournament;
mod competition_reference;
mod competitions;
mod details;
mod error;
mod following;
mod id;
mod managers;
mod players;
mod state;
mod teams;
mod world_ranking_renames;

pub use details::TournamentDetails;
pub use error::TournamentError;
pub use following::RenameToFollow;
pub use state::TournamentState;

pub use competition_in_tournament::{
    CompetitionInTournament, CompetitionRules, CompetitionRulesSaid, CompetitionShape, KindToMake,
    KnockoutRoundsPlayed, LosersOf, TestDetails, TestPlayed,
};
pub use competition_reference::{
    CompetitionReference, CompetitionReferenceCode, CompetitionReferenceDetails,
    CompetitionReferenceError,
};
pub use id::{TournamentId, TournamentKind};
pub use world_ranking_renames::WorldRankingRename;

use crate::accounts::asker::Asker;
use crate::aggregate_root::AggregateRoot;
use crate::events::{
    Event, TeamPlayersSpacedOut, TournamentArchived, TournamentRestored, TournamentUpdated,
};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::orders::{Direction, order_past};
use crate::tournaments::team::TeamId;
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerId};
use crate::tournaments::value_objects::country::Country;
use crate::tournaments::value_objects::region::Region;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::tournament_address::TournamentAddress;
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use crate::tournaments::value_objects::website::Website;
use state::Settled;
use state::address_for;
use state::creation;
use state::settle;

/// A tournament.
pub type Tournament = AggregateRoot<TournamentState>;

impl Tournament {
    /// A new tournament `id` on `website`, as `details` say, found at the first address of its
    /// year, its sport and its name that `taken` does not say is somebody else's. Whether an
    /// address is taken is not the tournament's to know, since it does not know what other
    /// tournaments there are.
    ///
    /// # Errors
    ///
    /// The first thing asked of `details` together that they do not hold to.
    ///
    /// # Panics
    ///
    /// Never in practice: a name is one a slug can be made of, `slugs_for` always has a last, and
    /// what is recorded is what a tournament can apply.
    pub fn create(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        let settled = settle(website, details, at, false, |year, sport| {
            address_for(&id, None, details.name, year, sport, taken)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// A tournament brought over by the import, as `create` would make it but found at the year
    /// it starts, its sport and `slug`, the slug it had before, so that links to it still find
    /// it. Nothing is asked of whether the address is taken: the sites the import came from
    /// never gave one twice, and the site has no tournament of its own when they are brought
    /// over.
    ///
    /// # Errors
    ///
    /// As `create`, but for how far ahead it finishes.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn bring_over(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        slug: &Slug,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a year is far below 2^53, so it is held exactly"
        )]
        let settled = settle(website, details, at, true, |year, sport| {
            TournamentAddress::new(year as f64, sport, slug.clone())
                .map_err(TournamentError::Address)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// The tournament `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Tournament.Unreadable` where an event says something a tournament cannot be made from,
    /// and `Tournament.NotCreated` where the stream never creates it. A stream like either is
    /// refused whole, and not made into half of a tournament. Where it creates it after something
    /// else, or creates it twice, it is read, each event as it comes.
    ///
    /// # Panics
    ///
    /// Never in practice: see `apply`, on `TournamentState`.
    pub fn from_stream(id: TournamentId, events: &[Event]) -> Result<Self, TournamentError> {
        let tournament = Self::rebuilt_from(id, TournamentState::default(), events)?;
        if tournament.state().settled.is_none() {
            return Err(TournamentError::NotCreated);
        }
        Ok(tournament)
    }

    // Every tournament's stream begins by creating it, which `create`, `bring_over` and
    // `from_stream` see to, so what it was created with is always there.
    const CREATED: &'static str = "a tournament's stream begins by creating it";

    fn now(&self) -> &Settled {
        self.state().settled.as_ref().expect(Self::CREATED)
    }

    /// The website it is run on.
    ///
    /// # Panics
    ///
    /// Never: a tournament is made by creating it, or rebuilt from a stream that did.
    #[must_use]
    pub fn website(&self) -> Website {
        self.now().website
    }

    /// What it is called.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn name(&self) -> &TournamentName {
        &self.now().name
    }

    /// When it starts.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn starts(&self) -> ReadOnlyDate {
        self.now().starts
    }

    /// When it finishes.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn finishes(&self) -> ReadOnlyDate {
        self.now().finishes
    }

    /// How it is played.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn format(&self) -> TournamentFormat {
        self.now().format
    }

    /// What it is played at.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn sport(&self) -> Sport {
        self.now().sport
    }

    /// The country it is played in.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn country(&self) -> &Country {
        &self.now().country
    }

    /// The region of its country it is played in, or nothing when it is in none.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn region(&self) -> Option<&Region> {
        self.now().region.as_ref()
    }

    /// What is said beneath its name, if anything.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn subtitle(&self) -> Option<&TournamentSubtitle> {
        self.now().subtitle.as_ref()
    }

    /// Whether a test level on matches is drawn, rather than decided by net games and then net
    /// hoops. Only a tournament played by teams draws one.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn level_tests_drawn(&self) -> bool {
        self.now().level_tests_drawn.unwrap_or(false)
    }

    /// Whether it is a national event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn national(&self) -> bool {
        self.now().national
    }

    /// Whether it is an international event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn international(&self) -> bool {
        self.now().international
    }

    /// Where it is found now.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn address(&self) -> &TournamentAddress {
        &self.now().address
    }

    /// Every address it has been found at, the first first, so that an old link can be sent on
    /// to where it is now.
    #[must_use]
    pub fn addresses(&self) -> &[TournamentAddress] {
        &self.state().addresses
    }

    /// Whether it is set aside.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.state().archived
    }

    /// That the tournament is now as `details` say. It keeps its address unless the year it
    /// starts or its sport changes, and is then found at the first address of the new year or
    /// sport that `taken` does not say is somebody else's, which is to say the tournament's own
    /// earlier addresses are not somebody else's: whatever answers `taken` does not count them.
    /// An update that changes nothing records nothing.
    ///
    /// Once the tournament holds players, competitions or teams, an update that changes whether
    /// it is played by teams is refused (`Tournament.PlayedByTeamsFixed`); that comes with them.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, and the first thing asked of `details` together that they do not hold to.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did,
    /// what is recorded is what a tournament can apply, a slug made of a name is one that reading
    /// it back accepts, and `slugs_for` always has a last.
    pub fn update(
        &mut self,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let current = self.now();
        let settled = settle(current.website, details, at, false, |year, sport| {
            address_for(
                self.id(),
                Some(&current.address),
                details.name,
                year,
                sport,
                taken,
            )
        })?;
        // What a tournament holds depends on whether it is played by teams, so once it holds
        // anything, a change to that would leave it holding what it could no longer have. A format
        // played by teams is not changed for another once it holds a team either, since a test in
        // one may be in a group the other has none of, and each team format is as it is held.
        let changes_between_teams_and_not =
            settled.format.is_team_format() != current.format.is_team_format();
        let changes_team_format =
            current.format.is_team_format() && settled.format != current.format;
        if (changes_between_teams_and_not || changes_team_format) && self.holds_anything() {
            return Err(TournamentError::PlayedByTeamsFixed);
        }
        let written = settled.written();
        if written == current.written() {
            return Ok(());
        }
        self.record(Event::TournamentUpdated(TournamentUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            name: written.name,
            starts: written.starts,
            finishes: written.finishes,
            format: written.format,
            sport: written.sport,
            country: written.country,
            region: written.region,
            subtitle: written.subtitle,
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address: written.address,
        }));
        Ok(())
    }

    // Whether it holds anything whose having depends on its format, archived or not. Its
    // players and its competitions are counted so far: its teams are added to this as they are
    // held.
    fn holds_anything(&self) -> bool {
        !self.state().players.is_empty()
            || !self.state().competitions.is_empty()
            || !self.state().teams.is_empty()
    }

    // The order a player of a team moved past their neighbour is given, spacing the team's players out
    // first where there is no room.
    fn moved_team_player_order(
        &mut self,
        team_id: &TeamId,
        id: &TeamPlayerId,
        direction: Direction,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Option<i64> {
        let in_use = self.ordered_team_players(team_id, |player| !player.archived());
        let place = in_use.iter().position(|written| written == id.value())?;
        let passed = match direction {
            Direction::Up => place.checked_sub(1),
            Direction::Down => place.checked_add(1),
        }
        .and_then(|index| in_use.get(index))?
        .clone();
        let order_past_passed = |tournament: &Self| {
            let all = tournament.ordered_team_players(team_id, |_| true);
            let orders: Vec<i64> = all
                .iter()
                .map(|written| {
                    tournament
                        .team_player_order(team_id, written)
                        .unwrap_or_default()
                })
                .collect();
            let at = all.iter().position(|written| *written == passed)?;
            order_past(&orders, at, direction)
        };
        if let Some(order) = order_past_passed(self) {
            return Some(order);
        }
        let player_ids = self.ordered_team_players(team_id, |_| true);
        self.record(Event::TeamPlayersSpacedOut(TeamPlayersSpacedOut {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            team_id: team_id.to_string(),
            player_ids,
        }));
        order_past_passed(self)
    }

    // The ids of the team's players in the order they are listed, lowest order first, among those
    // `keep` says.
    fn ordered_team_players(
        &self,
        team_id: &TeamId,
        keep: impl Fn(&TeamPlayer) -> bool,
    ) -> Vec<String> {
        let Some(team) = self.state().team_written(team_id.value()) else {
            return Vec::new();
        };
        let mut players: Vec<&TeamPlayer> = team
            .players()
            .into_iter()
            .filter(|player| keep(player))
            .collect();
        players.sort_by_key(|player| player.order());
        players
            .iter()
            .map(|player| player.id().to_string())
            .collect()
    }

    fn team_player_order(&self, team_id: &TeamId, written: &str) -> Option<i64> {
        self.state()
            .team_written(team_id.value())?
            .player_written(written)
            .map(TeamPlayer::order)
    }

    /// That the tournament is set aside. Archiving it again records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn archive(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentArchived(TournamentArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// That the tournament is as it was before it was archived. Restoring one that is not
    /// archived records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn restore(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if !self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentRestored(TournamentRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    // Asked before anything else, so that somebody who may not ask is told no more than that,
    // whatever they asked for.
    fn refuse_unless_manager(&self, by: &Asker) -> Result<(), TournamentError> {
        if self.may_manage(by) {
            Ok(())
        } else {
            Err(TournamentError::NotAManager)
        }
    }

    fn refuse_once_archived(&self) -> Result<(), TournamentError> {
        if self.archived() {
            Err(TournamentError::Archived)
        } else {
            Ok(())
        }
    }
}
