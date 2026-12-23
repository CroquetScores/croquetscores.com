//! The steps of asking for the games of a competition for apps, over the world of the application's
//! features about accounts and tournaments: askings sent through the mediator the application's
//! tournaments are stood up in, by the ids of the tournament and the competition looked at, with
//! nobody signed in, and what they told, each game and each match found by its place in the list.
//! Included by the steps of asking for the games of a competition for apps.
use croquetscores_application::operations::tournaments::for_apps::games_for_apps::{
    GameForApps, GamesForApps, GamesOfCompetition, GamesToTell, MatchForApps,
};
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the games of the competition `competition` of the tournament `tournament`, as an
    /// app on `website` does, and keeps what was told.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_games_for_apps(&mut self, website: &str, tournament: &str, competition: &str) {
        let outcome = self
            .mediator()
            .query(GamesForApps {
                website: website.to_owned(),
                tournament: tournament.to_owned(),
                competition: competition.to_owned(),
            })
            .await;
        self.tournaments.games_for_apps = self.answered_or_refused(outcome);
    }

    /// The competition looked at, as its id is written.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no competition.
    fn competition_id_looked_at(&self) -> String {
        self.tournaments
            .competition_looking
            .as_ref()
            .expect("The scenario looks at no competition.")
            .value()
            .to_owned()
    }

    /// What the games told.
    ///
    /// # Panics
    ///
    /// Where nothing was told, the games not having been asked for or the asking having been
    /// refused.
    fn told(&self) -> &GamesToTell {
        self.tournaments
            .games_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was told: {:?}", self.failure))
    }

    /// The games told of a block, a Swiss or a knockout.
    ///
    /// # Panics
    ///
    /// Where the games were told under matches, or where nothing was told, the games not having
    /// been asked for or the asking having been refused.
    fn games_told(&self) -> &[GameForApps] {
        match &self.told().games {
            GamesOfCompetition::Games(games) => games,
            GamesOfCompetition::Matches(_) => panic!("The games were told under matches."),
        }
    }

    /// The matches told of a test.
    ///
    /// # Panics
    ///
    /// Where the games were not told under matches, or where nothing was told, the games not having
    /// been asked for or the asking having been refused.
    fn matches_told(&self) -> &[MatchForApps] {
        match &self.told().games {
            GamesOfCompetition::Matches(matches) => matches,
            GamesOfCompetition::Games(_) => panic!("The games were not told under matches."),
        }
    }

    /// The game told in the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is no place in a list, no game is told there or the games were told under
    /// matches, or where nothing was told, the games not having been asked for or the asking having
    /// been refused.
    fn game_told(&self, ordinal: &str) -> &GameForApps {
        self.games_told()
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is told."))
    }

    /// The match told in the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is no place in a list, no match is told there or the games were not told
    /// under matches, or where nothing was told, the games not having been asked for or the asking
    /// having been refused.
    fn match_told(&self, ordinal: &str) -> &MatchForApps {
        self.matches_told()
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} match is told."))
    }
}

/// The id the tournament keeps its own player called `name` by.
///
/// # Panics
///
/// Where the tournament has no player called `name`.
fn id_of_player(tournament: &Tournament, name: &str) -> String {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no player {name}."))
        .id()
        .value()
        .to_owned()
}

/// The id the tournament keeps the player called `name` of its team called `team` by.
///
/// # Panics
///
/// Where the tournament has no team called `team`, or it has no player called `name`.
fn id_of_team_player(tournament: &Tournament, name: &str, team: &str) -> String {
    tournament
        .teams()
        .into_iter()
        .find(|each| each.name().as_str() == team)
        .unwrap_or_else(|| panic!("The tournament has no team {team}."))
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{team} has no player {name}."))
        .id()
        .value()
        .to_owned()
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the games of the competition looked at, as an app on croquetscores.com does.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the asking could not be sent, as
/// `Accounts::ask_for_games_for_apps` says.
#[when(expr = "an app asks for the games of the competition")]
async fn asks(world: &mut Accounts) {
    let tournament = world.tournament_looked_at();
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps("croquetscores.com", tournament.value(), &competition)
        .await;
}

/// Asks for the games of the competition looked at, as an app on `website` does.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the asking could not be sent, as
/// `Accounts::ask_for_games_for_apps` says.
#[when(expr = "an app on {string} asks for the games of the competition")]
async fn asks_on(world: &mut Accounts, website: String) {
    let tournament = world.tournament_looked_at();
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps(&website, tournament.value(), &competition)
        .await;
}

/// Asks for the games of the competition looked at under the tournament `name`, as an app on
/// croquetscores.com does.
///
/// # Panics
///
/// Where no tournament called `name` was created, the scenario looks at no competition, or the
/// asking could not be sent, as `Accounts::ask_for_games_for_apps` says.
#[when(expr = "an app asks for the games of the competition under {string}")]
async fn asks_under(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name);
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps("croquetscores.com", tournament.value(), &competition)
        .await;
}

/// Asks for the games of a competition the tournament looked at does not have.
///
/// # Panics
///
/// Where the scenario looks at no tournament, or the asking could not be sent, as
/// `Accounts::ask_for_games_for_apps` says.
#[when(expr = "an app asks for the games of a competition the tournament does not have")]
async fn asks_for_none(world: &mut Accounts) {
    let tournament = world.tournament_looked_at();
    let competition = croquetscores_domain::tournaments::competition::CompetitionId::mint()
        .value()
        .to_owned();
    world
        .ask_for_games_for_apps("croquetscores.com", tournament.value(), &competition)
        .await;
}

/// Asks for the games of a competition of a tournament there is not.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_games_for_apps` says.
#[when(expr = "an app asks for the games of a competition of a tournament there is not")]
async fn asks_of_no_tournament(world: &mut Accounts) {
    let tournament = croquetscores_domain::tournaments::tournament::TournamentId::mint()
        .value()
        .to_owned();
    let competition = croquetscores_domain::tournaments::competition::CompetitionId::mint()
        .value()
        .to_owned();
    world
        .ask_for_games_for_apps("croquetscores.com", &tournament, &competition)
        .await;
}

// The competition ---------------------------------------------------------------------------------

/// Checks the competition told is the one looked at.
///
/// # Panics
///
/// Where another is told, the scenario looks at no competition, or where nothing was told, the
/// games not having been asked for or the asking having been refused.
#[then(expr = "the competition told is the one asked for")]
fn the_one_asked_for(world: &mut Accounts) {
    assert_eq!(
        world.told().competition.id,
        world.competition_id_looked_at()
    );
}

/// Checks the competition told is called `name`.
///
/// # Panics
///
/// Where it is called something else, or where nothing was told, the games not having been asked
/// for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition told is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.told().competition.name, name);
}

/// Checks the competition told is of the kind `kind`.
///
/// # Panics
///
/// Where it is of another kind, or where nothing was told, the games not having been asked for or
/// the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition told is a {string}")]
fn of_kind(world: &mut Accounts, kind: String) {
    assert_eq!(world.told().competition.kind, kind);
}

/// Checks the competition told last changed at `at`.
///
/// # Panics
///
/// Where it last changed at another moment, `at` is not a moment, or where nothing was told, the
/// games not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition told last changed at {string}")]
fn competition_changed_at(world: &mut Accounts, at: String) {
    assert_eq!(world.told().competition.changed_at, moment(&at));
}

// The games of a block, a Swiss or a knockout ----------------------------------------------------

/// Checks how many games are told.
///
/// # Panics
///
/// Where another number are told or the games were told under matches, or where nothing was told,
/// the games not having been asked for or the asking having been refused.
#[then(expr = "{int} games are told")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.games_told().len(), count);
}

/// Checks the game told in the place `ordinal` is of `winner` beating `loser`.
///
/// # Panics
///
/// Where it is of others, `ordinal` is no place in a list, no game is told there or the games were
/// told under matches, or where nothing was told, the games not having been asked for or the asking
/// having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game told is of {string} beating {string}")]
fn game_of(world: &mut Accounts, ordinal: String, winner: String, loser: String) {
    let game = world.game_told(&ordinal);
    assert_eq!(
        (game.winner.name.as_str(), game.loser.name.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

/// Checks the winner or the loser of the first game told is told by the id the tournament keeps
/// `name` by.
///
/// # Panics
///
/// Where it is told by another id, `side` is neither winner nor loser, the tournament looked at has
/// no player called `name`, the scenario looks at no tournament, nothing is kept of it, the
/// application's tournaments are not stood up or cannot be read, no first game is told or the games
/// were told under matches, or where nothing was told, the games not having been asked for or the
/// asking having been refused.
#[then(expr = "the {word} of the first game told is told by the id of {string}")]
async fn side_told_by_id(world: &mut Accounts, side: String, name: String) {
    let tournament = world.the_tournament().await;
    let game = world.game_told("first");
    let told = match side.as_str() {
        "winner" => &game.winner,
        "loser" => &game.loser,
        _ => panic!("A game has a winner and a loser, not a {side}."),
    };
    assert_eq!(told.player_id, id_of_player(&tournament, &name));
}

/// Checks the first game told was won with `score`.
///
/// # Panics
///
/// Where it was won with another, no first game is told or the games were told under matches, or
/// where nothing was told, the games not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game told was won with {string}")]
fn won_with(world: &mut Accounts, score: String) {
    assert_eq!(world.game_told("first").winner.score, score);
}

/// Checks the first game told was lost with `score`.
///
/// # Panics
///
/// Where it was lost with another, no first game is told or the games were told under matches, or
/// where nothing was told, the games not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game told was lost with {string}")]
fn lost_with(world: &mut Accounts, score: String) {
    assert_eq!(world.game_told("first").loser.score, score);
}

/// Checks the game told in the place `ordinal` is drawn.
///
/// # Panics
///
/// Where it is not drawn, `ordinal` is no place in a list, no game is told there or the games were
/// told under matches, or where nothing was told, the games not having been asked for or the asking
/// having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game told is drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_told(&ordinal).drawn);
}

/// Checks the game told in the place `ordinal` is not drawn.
///
/// # Panics
///
/// Where it is drawn, `ordinal` is no place in a list, no game is told there or the games were told
/// under matches, or where nothing was told, the games not having been asked for or the asking
/// having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game told is not drawn")]
fn not_drawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_told(&ordinal).drawn);
}

/// Checks the first game told is withdrawn.
///
/// # Panics
///
/// Where it is not withdrawn, no first game is told or the games were told under matches, or where
/// nothing was told, the games not having been asked for or the asking having been refused.
#[then(expr = "the first game told is withdrawn")]
fn withdrawn(world: &mut Accounts) {
    assert!(world.game_told("first").withdrawn);
}

/// Checks the first game told is not withdrawn.
///
/// # Panics
///
/// Where it is withdrawn, no first game is told or the games were told under matches, or where
/// nothing was told, the games not having been asked for or the asking having been refused.
#[then(expr = "the first game told is not withdrawn")]
fn not_withdrawn(world: &mut Accounts) {
    assert!(!world.game_told("first").withdrawn);
}

/// Checks the first game told last changed at `at`.
///
/// # Panics
///
/// Where it last changed at another moment, `at` is not a moment, no first game is told or the
/// games were told under matches, or where nothing was told, the games not having been asked for or
/// the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game told last changed at {string}")]
fn game_changed_at(world: &mut Accounts, at: String) {
    assert_eq!(world.game_told("first").changed_at, moment(&at));
}

/// Checks the game told in the place `ordinal` was played in round `round`.
///
/// # Panics
///
/// Where it was played in another round or in none, `ordinal` is no place in a list, no game is
/// told there or the games were told under matches, or where nothing was told, the games not having
/// been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game told was played in round {int}")]
fn in_round(world: &mut Accounts, ordinal: String, round: u32) {
    assert_eq!(world.game_told(&ordinal).round, Some(round));
}

/// Checks the first game told was played in no round.
///
/// # Panics
///
/// Where it was played in a round, no first game is told or the games were told under matches, or
/// where nothing was told, the games not having been asked for or the asking having been refused.
#[then(expr = "the first game told was played in no round")]
fn in_no_round(world: &mut Accounts) {
    assert_eq!(world.game_told("first").round, None);
}

// The matches of a test ---------------------------------------------------------------------------

/// Checks how many matches are told.
///
/// # Panics
///
/// Where another number are told or the games were not told under matches, or where nothing was
/// told, the games not having been asked for or the asking having been refused.
#[then(regex = r"^(\d+) match(?:es)? (?:is|are) told$")]
fn so_many_matches(world: &mut Accounts, count: usize) {
    assert_eq!(world.matches_told().len(), count);
}

/// Checks the side in the place `side` of the match told in the place `ordinal` is `name`.
///
/// # Panics
///
/// Where it is another, `side` is neither first nor second, `ordinal` is no place in a list, no
/// match is told there or the games were not told under matches, or where nothing was told, the
/// games not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} side of the {word} match told is {string}")]
fn side_of_match(world: &mut Accounts, side: String, ordinal: String, name: String) {
    let played = world.match_told(&ordinal);
    assert_eq!(played.players[place(&side)].name, name);
}

/// Checks the first side of the first match told is told by the id the tournament keeps the player
/// `name` of the team `team` by.
///
/// # Panics
///
/// Where it is told by another id, the tournament looked at has no team called `team` or it has no
/// player called `name`, the scenario looks at no tournament, nothing is kept of it, the
/// application's tournaments are not stood up or cannot be read, no first match is told or the
/// games were not told under matches, or where nothing was told, the games not having been asked
/// for or the asking having been refused.
#[then(
    expr = "the first side of the first match told is told by the id of {string} of the team {string}"
)]
async fn side_of_match_by_id(world: &mut Accounts, name: String, team: String) {
    let tournament = world.the_tournament().await;
    assert_eq!(
        world.match_told("first").players[0].player_id,
        id_of_team_player(&tournament, &name, &team)
    );
}

/// Checks how many games the first match told has.
///
/// # Panics
///
/// Where it has another number, no first match is told or the games were not told under matches, or
/// where nothing was told, the games not having been asked for or the asking having been refused.
#[then(expr = "the first match told has {int} games")]
fn match_has_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.match_told("first").games.len(), count);
}

/// Checks the game in the place `ordinal` of the first match told is of `winner` beating `loser`.
///
/// # Panics
///
/// Where it is of others, `ordinal` is no place in a list, no game of the match is told there, no
/// first match is told or the games were not told under matches, or where nothing was told, the
/// games not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the first match told is of {string} beating {string}")]
fn game_of_match(world: &mut Accounts, ordinal: String, winner: String, loser: String) {
    let game = world
        .match_told("first")
        .games
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} game of the match is told."));
    assert_eq!(
        (game.winner.name.as_str(), game.loser.name.as_str()),
        (winner.as_str(), loser.as_str())
    );
}
