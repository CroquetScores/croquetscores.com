// The steps of asking for the games of a competition for apps, over the world of the application's
// features about accounts and tournaments: askings sent through the mediator the application's
// tournaments are stood up in, by the ids of the tournament and the competition looked at, with
// nobody signed in, and what they told, each game and each match found by its place in the list.
// Included by the steps of asking for the games of a competition for apps.
use croquetscores_application::operations::tournaments::games_for_apps::{
    GameForApps, GamesForApps, GamesOfCompetition, GamesToTell, MatchForApps,
};
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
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

    // The competition looked at, as its id is written.
    fn competition_id_looked_at(&self) -> String {
        self.tournaments
            .competition_looking
            .as_ref()
            .expect("The scenario looks at no competition.")
            .value()
            .to_owned()
    }

    fn told(&self) -> &GamesToTell {
        self.tournaments
            .games_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was told: {:?}", self.failure))
    }

    fn games_told(&self) -> &[GameForApps] {
        match &self.told().games {
            GamesOfCompetition::Games(games) => games,
            GamesOfCompetition::Matches(_) => panic!("The games were told under matches."),
        }
    }

    fn matches_told(&self) -> &[MatchForApps] {
        match &self.told().games {
            GamesOfCompetition::Matches(matches) => matches,
            GamesOfCompetition::Games(_) => panic!("The games were not told under matches."),
        }
    }

    fn game_told(&self, ordinal: &str) -> &GameForApps {
        self.games_told()
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is told."))
    }

    fn match_told(&self, ordinal: &str) -> &MatchForApps {
        self.matches_told()
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} match is told."))
    }
}

// The id the tournament keeps its own player called `name` by.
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

// The id the tournament keeps the player called `name` of its team called `team` by.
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

#[when(expr = "an app asks for the games of the competition")]
async fn asks(world: &mut Accounts) {
    let tournament = world.tournament_looked_at();
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps("croquetscores.com", tournament.value(), &competition)
        .await;
}

#[when(expr = "an app on {string} asks for the games of the competition")]
async fn asks_on(world: &mut Accounts, website: String) {
    let tournament = world.tournament_looked_at();
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps(&website, tournament.value(), &competition)
        .await;
}

#[when(expr = "an app asks for the games of the competition under {string}")]
async fn asks_under(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name);
    let competition = world.competition_id_looked_at();
    world
        .ask_for_games_for_apps("croquetscores.com", tournament.value(), &competition)
        .await;
}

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

#[then(expr = "the competition told is the one asked for")]
fn the_one_asked_for(world: &mut Accounts) {
    assert_eq!(
        world.told().competition.id,
        world.competition_id_looked_at()
    );
}

#[then(expr = "the competition told is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.told().competition.name, name);
}

#[then(expr = "the competition told is a {string}")]
fn of_kind(world: &mut Accounts, kind: String) {
    assert_eq!(world.told().competition.kind, kind);
}

#[then(expr = "the competition told last changed at {string}")]
fn competition_changed_at(world: &mut Accounts, at: String) {
    assert_eq!(world.told().competition.changed_at, moment(&at));
}

// The games of a block, a Swiss or a knockout ----------------------------------------------------

#[then(expr = "{int} games are told")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.games_told().len(), count);
}

#[then(expr = "the {word} game told is of {string} beating {string}")]
fn game_of(world: &mut Accounts, ordinal: String, winner: String, loser: String) {
    let game = world.game_told(&ordinal);
    assert_eq!(
        (game.winner.name.as_str(), game.loser.name.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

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

#[then(expr = "the first game told was won with {string}")]
fn won_with(world: &mut Accounts, score: String) {
    assert_eq!(world.game_told("first").winner.score, score);
}

#[then(expr = "the first game told was lost with {string}")]
fn lost_with(world: &mut Accounts, score: String) {
    assert_eq!(world.game_told("first").loser.score, score);
}

#[then(expr = "the {word} game told is drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_told(&ordinal).drawn);
}

#[then(expr = "the {word} game told is not drawn")]
fn not_drawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_told(&ordinal).drawn);
}

#[then(expr = "the first game told is withdrawn")]
fn withdrawn(world: &mut Accounts) {
    assert!(world.game_told("first").withdrawn);
}

#[then(expr = "the first game told is not withdrawn")]
fn not_withdrawn(world: &mut Accounts) {
    assert!(!world.game_told("first").withdrawn);
}

#[then(expr = "the first game told last changed at {string}")]
fn game_changed_at(world: &mut Accounts, at: String) {
    assert_eq!(world.game_told("first").changed_at, moment(&at));
}

#[then(expr = "the {word} game told was played in round {int}")]
fn in_round(world: &mut Accounts, ordinal: String, round: u32) {
    assert_eq!(world.game_told(&ordinal).round, Some(round));
}

#[then(expr = "the first game told was played in no round")]
fn in_no_round(world: &mut Accounts) {
    assert_eq!(world.game_told("first").round, None);
}

// The matches of a test ---------------------------------------------------------------------------

#[then(regex = r"^(\d+) match(?:es)? (?:is|are) told$")]
fn so_many_matches(world: &mut Accounts, count: usize) {
    assert_eq!(world.matches_told().len(), count);
}

#[then(expr = "the {word} side of the {word} match told is {string}")]
fn side_of_match(world: &mut Accounts, side: String, ordinal: String, name: String) {
    let played = world.match_told(&ordinal);
    assert_eq!(played.players[place(&side)].name, name);
}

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

#[then(expr = "the first match told has {int} games")]
fn match_has_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.match_told("first").games.len(), count);
}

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
