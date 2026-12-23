//! The steps of adding a player to a tournament, over the world of the application's features about
//! accounts and tournaments: addings sent through the mediator the application's tournaments are
//! stood up in, of the player the scenario describes, to the tournament it looks at, and the player
//! added, read back from where the tournament is kept. Included by the steps of adding a player.
use croquetscores_application::operations::tournaments::its_players::add_player::{
    AddPlayer, PlayerRequest,
};
use croquetscores_domain::tournaments::tournament::Tournament;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// The player the scenario describes: Sam Someone, representing nothing and flying no flag,
    /// unless it said otherwise.
    fn player_to_add(&self) -> PlayerRequest {
        PlayerRequest {
            name: self
                .tournaments
                .player_name_said
                .clone()
                .unwrap_or_else(|| "Sam Someone".to_owned()),
            ..self.tournaments.player_said.clone()
        }
    }

    /// Adds `player` as the account written as `account`, to the tournament asked about.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament and has written none, the application's
    /// tournaments are not stood up, or the mediator panics in sending the adding, as
    /// `Mediator::send` says.
    async fn add_the_player(&mut self, account: &str, player: PlayerRequest) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        // Counted where there is a tournament to count, so that what the request leaves recorded
        // can be told from what was there before.
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let command = AddPlayer::new(account, &tournament, player, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.player_added = self.answered_or_refused(outcome);
    }

    /// The player the last adding answered with, as the tournament looked at has them.
    ///
    /// # Panics
    ///
    /// Where no player was added, the scenario looks at no tournament, the application's
    /// tournaments are not stood up, or nothing is kept of the tournament, or it does not have the
    /// player added.
    async fn the_player_added(&self) -> TournamentPlayer {
        let id = self
            .tournaments
            .player_added
            .clone()
            .unwrap_or_else(|| panic!("No player was added: {:?}", self.failure));
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| player.id() == &id)
            .cloned()
            .expect("The tournament does not have the player added.")
    }
}

// What the next player is to be -----------------------------------------------------------------

#[given(expr = "the player's name is to be {string}")]
fn name_is_to_be(world: &mut Accounts, name: String) {
    world.tournaments.player_name_said = Some(name);
}

#[given(expr = "the player is to represent {string}")]
fn to_represent(world: &mut Accounts, representing: String) {
    world.tournaments.player_said.representing = Some(representing);
}

#[given(expr = "the player is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut Accounts, handicap: String) {
    world.tournaments.player_said.handicap = Some(handicap);
}

#[given(expr = "the player is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut Accounts, flag: String) {
    world.tournaments.player_said.flag = Some(flag);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut Accounts, name: String) {
    world.tournaments.player_said.world_ranking_name = Some(name);
}

#[given(expr = "the player is to be tied to the world ranking player whose id is {string}")]
fn to_be_tied_to(world: &mut Accounts, id: String) {
    world.tournaments.player_said.world_ranking_player_id = Some(id);
}

// Said here, where both a tournament's players' and a team's players' updates are described, so
// that it is one step whichever is updated: only the update sent reads it.
#[given(expr = "the update ties the player to the world ranking player whose id is {string}")]
fn the_update_ties_the_player_to(world: &mut Accounts, id: String) {
    world.tournaments.player_update.world_ranking_player_id = Some(id.clone());
    world.tournaments.team_player_update.world_ranking_player_id = Some(id);
}

// What was done before ---------------------------------------------------------------------------

/// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
/// it could be. The player is what the scenario said the next one was to be, but for their name.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the player is
/// refused, the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, or the mediator panics in sending the adding, as `Mediator::send` says.
#[given(expr = "{string} has added the player {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let player = PlayerRequest {
        name,
        ..world.tournaments.player_said.clone()
    };
    world.add_the_player(account.value(), player).await;
    assert_eq!(world.failure, None, "Adding the player was refused.");
}

// Adding ----------------------------------------------------------------------------------------

/// Adds the player the scenario describes, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, or the
/// mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} adds the player")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let player = world.player_to_add();
    world.add_the_player(account.value(), player).await;
}

/// Adds the player the scenario describes, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament and has written
/// none, the application's tournaments are not stood up, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to that account adds the player")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    let player = world.player_to_add();
    world.add_the_player(&account, player).await;
}

/// Adds the player the scenario describes, as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, or the mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account written as {string} adds the player")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    let player = world.player_to_add();
    world.add_the_player(&written, player).await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks `name` is one of the tournament's players.
///
/// # Panics
///
/// Where they are not, the scenario looks at no tournament, the application's tournaments are not
/// stood up, or nothing is kept of the tournament.
#[then(expr = "{string} is one of the tournament's players")]
async fn is_one_of_its_players(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    assert!(
        tournament
            .players()
            .iter()
            .any(|player| player.name().as_str() == name),
        "{name} is not one of its players."
    );
}

/// Checks the last adding was answered with the id of the tournament's player `name`.
///
/// # Panics
///
/// Where it was refused or answered with another id, the tournament has no player called `name`,
/// the scenario looks at no tournament, the application's tournaments are not stood up, or nothing
/// is kept of the tournament.
#[then(expr = "it is answered with the id of the tournament's player {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let found = tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
        .id()
        .clone();
    assert_eq!(world.tournaments.player_added, Some(found));
}

/// Checks the player added is called `name`.
///
/// # Panics
///
/// Where they are called something else, or no player was added, the scenario looks at no
/// tournament, nothing is kept of it, or it does not have the player added, as
/// `Accounts::the_player_added` says.
#[then(expr = "the player added is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_added().await.name().as_str(), name);
}

/// Checks the player added represents `representing`.
///
/// # Panics
///
/// Where they represent another or nothing, or no player was added, the scenario looks at no
/// tournament, nothing is kept of it, or it does not have the player added, as
/// `Accounts::the_player_added` says.
#[then(expr = "the player added represents {string}")]
async fn represents(world: &mut Accounts, representing: String) {
    assert_eq!(
        world.the_player_added().await.representing(),
        Some(representing.as_str())
    );
}

/// Checks the player added has the handicap `handicap`.
///
/// # Panics
///
/// Where they have another or none, or no player was added, the scenario looks at no tournament,
/// nothing is kept of it, or it does not have the player added, as `Accounts::the_player_added`
/// says.
#[then(expr = "the player added has the handicap {string}")]
async fn has_the_handicap(world: &mut Accounts, handicap: String) {
    assert_eq!(
        world.the_player_added().await.handicap(),
        Some(handicap.as_str())
    );
}

/// Checks the player added flies the flag `flag`.
///
/// # Panics
///
/// Where they fly another or none, or no player was added, the scenario looks at no tournament,
/// nothing is kept of it, or it does not have the player added, as `Accounts::the_player_added`
/// says.
#[then(expr = "the player added flies the flag {string}")]
async fn flies_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(
        world
            .the_player_added()
            .await
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the player added has the world ranking name `name`.
///
/// # Panics
///
/// Where they have another or none, or no player was added, the scenario looks at no tournament,
/// nothing is kept of it, or it does not have the player added, as `Accounts::the_player_added`
/// says.
#[then(expr = "the player added has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_player_added()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

/// Checks the tournament's player `name` has the world ranking name `ranked`.
///
/// # Panics
///
/// Where they have another or none; or where the scenario looks at no tournament, nothing is kept
/// of it, or it has no player called `name`, or more than one.
#[then(expr = "the tournament's player {string} has the world ranking name {string}")]
async fn the_tournaments_player_has_the_world_ranking_name(
    world: &mut Accounts,
    name: String,
    ranked: String,
) {
    let tournament = world.the_tournament().await;
    player_has_the_world_ranking_name(&tournament, &name, &ranked);
}

// Named rather than looked at, so that a scenario can check several tournaments after one step
// that changed them all, where looking at each in turn would take a `Given` after its `When`.
/// Checks the player `name` of the tournament the scenario created as `called` has the world
/// ranking name `ranked`.
///
/// # Panics
///
/// Where they have another or none; or where no tournament called `called` was created, nothing is
/// kept of it, or it has no player called `name`, or more than one.
#[then(expr = "the player {string} of the tournament {string} has the world ranking name {string}")]
async fn the_player_of_the_named_tournament_has_the_world_ranking_name(
    world: &mut Accounts,
    name: String,
    called: String,
    ranked: String,
) {
    let id = world.tournament_named(&called);
    let tournament = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {called}."));
    player_has_the_world_ranking_name(&tournament, &name, &ranked);
}

/// Checks the player `name` of `tournament` has the world ranking name `ranked`.
///
/// # Panics
///
/// Where they have another or none, or `tournament` has no player called `name`, or more than one.
fn player_has_the_world_ranking_name(tournament: &Tournament, name: &str, ranked: &str) {
    let called: Vec<_> = tournament
        .players()
        .into_iter()
        .filter(|player| player.name().as_str() == name)
        .collect();
    let [player] = called.as_slice() else {
        panic!("The tournament has {} players called {name}.", called.len());
    };
    assert_eq!(
        player.world_ranking_name().map(ToString::to_string),
        Some(ranked.to_owned())
    );
}

/// Checks the player added is tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where they are tied to another world ranking player or to nobody, or as `the_player_added` says.
#[then(expr = "the player added is tied to the world ranking player whose id is {string}")]
async fn is_tied_to(world: &mut Accounts, id: String) {
    assert_eq!(
        world.the_player_added().await.world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks the tournament looked at has no players.
///
/// # Panics
///
/// Where it has one, the scenario looks at no tournament, the application's tournaments are not
/// stood up, or nothing is kept of the tournament.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the tournament has no players")]
async fn has_no_players(world: &mut Accounts) {
    assert!(world.the_tournament().await.players().is_empty());
}
