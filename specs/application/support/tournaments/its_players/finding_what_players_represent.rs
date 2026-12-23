//! The steps of finding what players represent that a name typed may be, over the world of the
//! application's features about accounts and tournaments. Players are added as the account that
//! created the tournament, and are named for the order they were added in, since a scenario cares
//! what they represent and not who they are. Archiving, restoring and changing a player are made to
//! the tournament through the domain, as its manager would, and kept, since they are not yet
//! operations of their own. Included by the steps of the feature about finding them.
use croquetscores_application::operations::tournaments::its_players::add_player::{
    AddPlayer, PlayerRequest,
};
use croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingMatching;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::world_ranking_name::WorldRankingName;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// A player of the tournament called `tournament`, representing `representing`, added by its
    /// first manager, and which "that player" is from here on.
    ///
    /// # Panics
    ///
    /// Where no tournament called `tournament` was created, nothing is kept of it, it has no
    /// manager, adding the player was refused, or the mediator panics on the adding.
    async fn a_player_of(&mut self, tournament: &str, representing: Option<String>) {
        let id = self.tournament_named(tournament);
        let manager = self.manager_of(&id).await;
        self.tournaments.representing_added += 1;
        let player = PlayerRequest {
            name: format!("Player {}", self.tournaments.representing_added),
            representing,
            ..PlayerRequest::default()
        };
        let command = AddPlayer::new(manager.value(), id.value(), player, self.moment());
        let added = self
            .mediator()
            .send(command)
            .await
            .unwrap_or_else(|failure| panic!("Adding the player was refused: {failure:?}"));
        self.tournaments.representing_last = Some((id, added));
    }

    /// The first manager of the tournament `id`, who created it.
    ///
    /// # Panics
    ///
    /// Where nothing is kept of the tournament, it has no manager, or the application's tournaments
    /// are not stood up.
    async fn manager_of(&self, id: &TournamentId) -> AccountId {
        self.tournaments_keeping()
            .tournament(id)
            .await
            .expect("the tournament")
            .managers()
            .first()
            .cloned()
            .expect("The tournament has no manager.")
    }

    /// The tournament of "that player", changed by `change` as its first manager asks at the
    /// scenario's moment, and kept, so that the read models are told as they would be of an
    /// operation's change.
    ///
    /// # Panics
    ///
    /// Where the scenario has added no player, nothing is kept of its tournament, the tournament
    /// has no manager, keeping the change fails, or `change` panics.
    async fn change_that_player(
        &mut self,
        change: impl FnOnce(&mut Tournament, &TournamentPlayerId, &Asker, ReadOnlyDate),
    ) {
        let (tournament_id, player) = self
            .tournaments
            .representing_last
            .clone()
            .expect("The scenario has added no player.");
        let keeping = self.tournaments_keeping();
        let mut tournament = keeping
            .tournament(&tournament_id)
            .await
            .expect("the tournament");
        let by = Asker::Account(self.manager_of(&tournament_id).await);
        change(&mut tournament, &player, &by, self.moment());
        keeping
            .append(
                tournament.id().value(),
                tournament.expected_version(),
                tournament.recorded(),
            )
            .await;
    }

    /// What the last finding answered.
    ///
    /// # Panics
    ///
    /// Where finding them was refused, or nothing has been found yet.
    fn what_was_found(&self) -> &[String] {
        &self
            .tournaments
            .representing_found
            .as_ref()
            .unwrap_or_else(|| panic!("Finding them was refused: {:?}.", self.failure))
            .representing
    }
}

// The players --------------------------------------------------------------------------------------

/// Adds a player of the tournament `tournament` representing `representing`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing is kept of it, it has no manager,
/// adding the player was refused, or the mediator panics on the adding.
#[given(expr = "a player of {string} represents {string}")]
async fn a_player_represents(world: &mut Accounts, tournament: String, representing: String) {
    world.a_player_of(&tournament, Some(representing)).await;
}

/// Adds a player of the tournament `tournament` representing nothing.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing is kept of it, it has no manager,
/// adding the player was refused, or the mediator panics on the adding.
#[given(expr = "a player of {string} represents nothing")]
async fn a_player_represents_nothing(world: &mut Accounts, tournament: String) {
    world.a_player_of(&tournament, None).await;
}

/// Each club of its own, numbered after what they all begin with.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing is kept of it, it has no manager,
/// adding the player was refused, or the mediator panics on the adding.
#[given(expr = "{int} players of {string} each represent a club beginning {string}")]
async fn players_each_represent(
    world: &mut Accounts,
    count: usize,
    tournament: String,
    beginning: String,
) {
    for each in 1..=count {
        world
            .a_player_of(&tournament, Some(format!("{beginning} {each}")))
            .await;
    }
}

/// Archives the player the scenario added last.
///
/// # Panics
///
/// Where archiving them is refused, or the scenario has added no player, nothing is kept of its
/// tournament, the tournament has no manager, or keeping the change fails. Otherwise never in
/// practice: only where `Tournament::archive_player` does, and it says why it does not.
#[given(expr = "that player is archived")]
async fn that_player_is_archived(world: &mut Accounts) {
    world
        .change_that_player(|tournament, player, by, at| {
            tournament
                .archive_player(player, false, by, at)
                .expect("archived");
        })
        .await;
}

/// Restores the player the scenario added last.
///
/// # Panics
///
/// Where restoring them is refused, or the scenario has added no player, nothing is kept of its
/// tournament, the tournament has no manager, or keeping the change fails. Otherwise never in
/// practice: only where `Tournament::restore_player` does, and it says why it does not.
#[given(expr = "that player is restored")]
async fn that_player_is_restored(world: &mut Accounts) {
    world
        .change_that_player(|tournament, player, by, at| {
            tournament.restore_player(player, by, at).expect("restored");
        })
        .await;
}

/// Everything else about them as it was.
///
/// # Panics
///
/// Where the tournament no longer has the player, changing them is refused, or the scenario has
/// added no player, nothing is kept of its tournament, the tournament has no manager, or keeping
/// the change fails. Otherwise never in practice: only where `Tournament::update_player` does, and
/// it says why it does not.
#[given(expr = "that player is changed to represent {string}")]
async fn that_player_represents(world: &mut Accounts, representing: String) {
    world
        .change_that_player(|tournament, player, by, at| {
            let found = tournament
                .players()
                .into_iter()
                .find(|each| each.id() == player)
                .cloned()
                .expect("the player");
            let details = TournamentPlayerDetails {
                name: found.name().as_str(),
                representing: Some(&representing),
                handicap: found.handicap(),
                flag: found.flag().map(Flag::name),
                world_ranking_name: found.world_ranking_name().map(WorldRankingName::as_str),
                world_ranking_player_id: None,
            };
            tournament
                .update_player(player, &details, by, at)
                .expect("changed");
        })
        .await;
}

// Finding ---------------------------------------------------------------------------------------

/// Finds what players represent matching `typed`, and keeps what it was answered with.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the finding.
#[when(expr = "what players represent matching {string} is found")]
async fn found_matching(world: &mut Accounts, typed: String) {
    let outcome = world.mediator().query(RepresentingMatching { typed }).await;
    world.tournaments.representing_found = world.answered_or_refused(outcome);
}

/// Checks `representing` is among what was found.
///
/// # Panics
///
/// Where it is not, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among those found")]
fn is_among(world: &mut Accounts, representing: String) {
    let found = world.what_was_found();
    assert!(found.contains(&representing), "Found {found:?}.");
}

/// Checks nothing was found.
///
/// # Panics
///
/// Where something was, finding them was refused, or nothing has been found yet.
#[then(expr = "none is found")]
fn none_is_found(world: &mut Accounts) {
    let found = world.what_was_found();
    assert!(found.is_empty(), "Found {found:?}.");
}

/// Checks how many were found.
///
/// # Panics
///
/// Where another number were, finding them was refused, or nothing has been found yet.
#[then(regex = r"^(\d+) (?:is|are) found$")]
fn so_many_are_found(world: &mut Accounts, count: usize) {
    assert_eq!(world.what_was_found().len(), count);
}

/// Checks `representing` is the first found.
///
/// # Panics
///
/// Where another is or none is, finding them was refused, or nothing has been found yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first found is {string}")]
fn the_first_found(world: &mut Accounts, representing: String) {
    assert_eq!(world.what_was_found().first(), Some(&representing));
}
