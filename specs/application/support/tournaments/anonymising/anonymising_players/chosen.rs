//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`:
//! the players chosen, the request sent, and what the tournaments are afterwards.

use crate::accounts::Accounts;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::ChosenPlayer;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

#[given(expr = "{string} of {string} is chosen to be anonymised")]
pub(super) async fn chosen(world: &mut Accounts, name: String, tournament: String) {
    world.choose(&name, &tournament).await;
}

#[given(expr = "the team's player {string} of {string} in {string} is chosen to be anonymised")]
pub(super) async fn team_player_chosen(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    let read = world.tournament_called(&tournament).await;
    let found = read
        .teams()
        .into_iter()
        .find(|had| had.name().as_str() == team)
        .unwrap_or_else(|| panic!("{tournament} has no team called {team}."));
    let player = found
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{team} has no player called {name}."))
        .id()
        .value()
        .to_owned();
    world.tournaments.players_chosen.push((
        name,
        ChosenPlayer {
            tournament: read.id().value().to_owned(),
            team: Some(found.id().value().to_owned()),
            player,
            side: None,
        },
    ));
}

#[given(expr = "a player of a tournament there is not is chosen to be anonymised")]
fn player_of_none_chosen(world: &mut Accounts) {
    world.tournaments.players_chosen.push((
        String::new(),
        ChosenPlayer {
            tournament: TournamentId::mint().value().to_owned(),
            team: None,
            player: TournamentPlayerId::mint().value().to_owned(),
            side: None,
        },
    ));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player {string} does not have is chosen to be anonymised")]
fn player_not_had_chosen(world: &mut Accounts, tournament: String) {
    let id = world.tournament_named(&tournament);
    world.tournaments.players_chosen.push((
        String::new(),
        ChosenPlayer {
            tournament: id.value().to_owned(),
            team: None,
            player: TournamentPlayerId::mint().value().to_owned(),
            side: None,
        },
    ));
}

#[when(expr = "the reader signed in to the account for {string} anonymises the players chosen")]
pub(super) async fn anonymises(world: &mut Accounts, address: String) {
    world.anonymise_the_chosen(&address).await;
}

/// Anonymises the players chosen, and expects it done: a scenario that says it was done is not
/// about whether it could be. Those chosen stay chosen, so a scenario that chooses more afterwards
/// asks again for those done already, which anonymises them no further.
///
/// # Panics
///
/// Where it was refused, or as `anonymise_the_chosen` says.
#[given(
    expr = "the reader signed in to the account for {string} has anonymised the players chosen"
)]
async fn has_anonymised(world: &mut Accounts, address: String) {
    world.anonymise_the_chosen(&address).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

/// Checks the player chosen as `name` of the tournament `tournament` is anonymised, and called
/// what an anonymised player is called.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_as` say.
#[then(expr = "the player {string} of {string} is anonymised")]
async fn is_anonymised(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let id = &world.chosen_in(&name, &read).player;
    let player = read
        .players()
        .into_iter()
        .find(|player| player.id().value() == id)
        .unwrap_or_else(|| panic!("{tournament} no longer has {name}."));
    assert!(player.anonymised(), "{player:?}");
    assert_eq!(player.name().as_str(), anonymised_name_of(uuid_of(id)));
}

/// Checks the tournament `tournament` still has a player, or a pair, called `name` and not
/// anonymised.
///
/// # Panics
///
/// Where it has none, or they are anonymised, or as `tournament_called` says.
#[then(regex = r#"^the (?:player|pair) "([^"]*)" of "([^"]*)" is not anonymised$"#)]
async fn is_not_anonymised(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let player = read
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{tournament} has no player called {name}."));
    assert!(!player.anonymised(), "{player:?}");
}

/// Checks the team's player chosen as `name` is anonymised, and called what an anonymised player
/// is called.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_as` say.
#[then(expr = "the team's player {string} of {string} in {string} is anonymised")]
pub(super) async fn team_player_is_anonymised(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let written = chosen.team.clone().expect("a team's player was chosen");
    let found = read
        .teams()
        .into_iter()
        .find(|had| had.id().value() == written)
        .unwrap_or_else(|| panic!("{tournament} no longer has {team}."));
    let player = found
        .player_written(&chosen.player)
        .unwrap_or_else(|| panic!("{team} no longer has {name}."));
    assert!(player.anonymised(), "{player:?}");
    assert_eq!(
        player.name().as_str(),
        anonymised_name_of(uuid_of(&chosen.player))
    );
}

impl Accounts {
    /// The player chosen as `name` in `tournament`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was chosen in it.
    pub(super) fn chosen_in(&self, name: &str, tournament: &Tournament) -> ChosenPlayer {
        self.tournaments
            .players_chosen
            .iter()
            .find(|(called, chosen)| called == name && chosen.tournament == tournament.id().value())
            .map_or_else(
                || panic!("No player called {name} was chosen there."),
                |(_, chosen)| chosen.clone(),
            )
    }
}
