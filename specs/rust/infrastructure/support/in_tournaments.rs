// The steps of a tournament's teams, their players and its competitions, and of what an app and the
// players' pages are told of what is in it, over the world of the tournaments the read models hold,
// in support/held_tournaments.rs. Each is added and changed by the tournament itself, so that what
// the read model is given is what the application would give it, and what it answers is asked as
// the application asks. Included by the steps of the features about what is in a tournament.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_contents::{
    CompetitionForApps, CompetitionOfApps, PlayerForApps, TeamForApps, TournamentContents as _,
    TournamentForAppsRead,
};
use croquetscores_application::operations::tournaments::tournament_pages::{
    PeopleOfTournament, PlayerOfTournamentPage, TeamPlayerOfTournamentPage, TournamentPages as _,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{TestDetails, TestPlayed};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::held_tournaments::{CompetitionMade, HeldTournaments, TeamMade, TeamPlayerMade};

// The website every tournament is on, where a scenario names none.
const ITS_WEBSITE: &str = "croquetscores.com";

// The names a step says, each in quotes, in the order it says them.
fn quoted(said: &str) -> Vec<&str> {
    said.split('"').skip(1).step_by(2).collect()
}

fn one() -> BestOf {
    BestOf::from(1.0).expect("a best of")
}

fn named(name: &str) -> CompetitionName {
    CompetitionName::from(name).expect("a name")
}

impl HeldTournaments {
    fn the_id_of(&self, called: &str) -> String {
        self.made
            .iter()
            .find(|(each, _, _)| each == called)
            .map(|(_, id, _)| id.value().to_owned())
            .unwrap_or_else(|| panic!("No tournament called {called} was created."))
    }

    fn the_team_made(&mut self, name: &str, tournament: &str) -> &mut TeamMade {
        self.in_it
            .teams
            .iter_mut()
            .find(|made| made.name == name && made.tournament == tournament)
            .unwrap_or_else(|| panic!("{tournament} has no team called {name}."))
    }

    fn the_team_player_made(&self, name: &str, team: &str, tournament: &str) -> TeamPlayerMade {
        self.in_it
            .team_players
            .iter()
            .find(|made| made.name == name && made.team == team && made.tournament == tournament)
            .cloned()
            .unwrap_or_else(|| panic!("{team} of {tournament} has no player called {name}."))
    }

    fn the_competition_id(&mut self, name: &str, tournament: &str) -> CompetitionId {
        CompetitionId::read(&self.the_competition_made(name, tournament).id).expect("an id")
    }

    // The team said again as it is now, since an update says everything it is.
    async fn team_updated(&mut self, name: &str, tournament: &str) {
        let team = self.the_team_made(name, tournament).clone();
        self.done_to(tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.called,
                short_name: &team.short_name,
                flag: None,
            };
            each.update_team(&team.id, &details, by, at)
        })
        .await;
    }

    // A competition of the tournament `called` remembered by `name`, which is what a scenario goes
    // on calling it whatever it is renamed.
    fn competition_remembered(&mut self, name: &str, called: &str) -> CompetitionId {
        let id = CompetitionId::mint();
        self.competitions_made.push(CompetitionMade {
            name: name.to_owned(),
            tournament: called.to_owned(),
            id: id.value().to_owned(),
            now: Value::Null,
        });
        id
    }

    fn read_for_an_app(&self) -> &TournamentForAppsRead {
        self.in_it
            .read
            .as_ref()
            .expect("No tournament was asked for.")
            .as_ref()
            .expect("No tournament was read.")
    }

    fn player_read(&self, name: &str) -> &PlayerForApps {
        self.read_for_an_app()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn team_read(&self, name: &str) -> &TeamForApps {
        self.read_for_an_app()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn competition_read(&self, name: &str) -> &CompetitionForApps {
        self.read_for_an_app()
            .competitions
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn people_read(&self) -> &PeopleOfTournament {
        self.in_it
            .people
            .as_ref()
            .expect("Nobody was asked for.")
            .as_ref()
            .unwrap_or_else(|failure| panic!("Nobody was read back: {failure}"))
    }

    fn player_of_the_pages(&self, name: &str) -> &PlayerOfTournamentPage {
        self.people_read()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn team_player_of_the_pages(&self, name: &str, team: &str) -> &TeamPlayerOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == team)
            .and_then(|team| team.players.iter().find(|each| each.name == name))
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn held_team_player(&self, name: &str) -> &Value {
        self.in_it
            .team_players_held
            .iter()
            .find(|held| held["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.in_it.team_players_held))
    }

    // The tournament whose id is written `id` asked for as the API asks, in a request of its own.
    async fn ask_for_an_app(&mut self, website: &str, id: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async { contents.tournament(website, id).await })
            .await
            .expect("read");
        self.in_it.read = Some(read);
    }

    async fn ask_for_a_competition(&mut self, tournament: &str, competition: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async {
                contents
                    .competition(ITS_WEBSITE, tournament, competition)
                    .await
            })
            .await
            .expect("read");
        self.in_it.competition = Some(read);
    }
}

// Its teams and their players ---------------------------------------------------------------------

#[given(expr = "the team {string} is added to {string} with the short name {string}")]
async fn team_added(world: &mut HeldTournaments, name: String, tournament: String, short: String) {
    let team = TeamMade {
        called: name.clone(),
        name,
        tournament: tournament.clone(),
        id: TeamId::mint(),
        short_name: short,
    };
    world.in_it.teams.push(team.clone());
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.name,
                short_name: &team.short_name,
                flag: None,
            };
            each.add_team(&team.id, &details, by, at)
        })
        .await;
}

// Called by the name it was added with from here on, as a scenario goes on calling it.
#[given(expr = "the team {string} of {string} is renamed {string}")]
async fn team_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    world.the_team_made(&name, &tournament).called = renamed;
    world.team_updated(&name, &tournament).await;
}

#[given(expr = "the team {string} of {string} is given the short name {string}")]
async fn team_given_the_short_name(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
) {
    world.the_team_made(&name, &tournament).short_name = short;
    world.team_updated(&name, &tournament).await;
}

#[given(expr = "the team {string} of {string} is archived")]
async fn team_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.archive_team(&id, by, at))
        .await;
}

#[given(expr = "the team {string} of {string} is restored")]
async fn team_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.restore_team(&id, by, at))
        .await;
}

#[given(expr = "the team {string} of {string} is moved up")]
async fn team_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| {
            each.move_team(&id, Direction::Up, by, at)
        })
        .await;
}

#[given(expr = "the player {string} is added to the team {string} of {string}")]
async fn team_player_added(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = TeamPlayerMade {
        name,
        team_id: world.the_team_made(&team, &tournament).id.clone(),
        team,
        tournament: tournament.clone(),
        id: TeamPlayerId::mint(),
    };
    world.in_it.team_players.push(player.clone());
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &player.name,
                world_ranking_name: None,
            };
            each.add_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

#[given(expr = "the player {string} of the team {string} of {string} is renamed {string}")]
async fn team_player_renamed(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
    renamed: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &renamed,
                world_ranking_name: None,
            };
            each.update_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

#[given(expr = "the player {string} of the team {string} of {string} is archived")]
async fn team_player_archived(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_team_player(&player.team_id, &player.id, false, by, at)
        })
        .await;
}

#[given(expr = "the player {string} of the team {string} of {string} is restored")]
async fn team_player_restored(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_team_player(&player.team_id, &player.id, by, at)
        })
        .await;
}

// Its competitions --------------------------------------------------------------------------------

// A second of a name is the one the scenario means from there on, which is why it says "again".
#[given(regex = r#"^a (block|Swiss|knockout) called "([^"]*)" is added(?: again)? to "([^"]*)"$"#)]
async fn competition_added(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    tournament: String,
) {
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let called = named(&name);
            match kind.as_str() {
                "block" => each.add_block(
                    &id,
                    &called,
                    one(),
                    Rounds::from(1.0).expect("rounds"),
                    None,
                    None,
                    by,
                    at,
                ),
                "Swiss" => each.add_swiss(&id, &called, one(), None, by, at),
                _ => {
                    let draw = KnockoutDraw::from(2.0, &[1.0]).expect("a draw");
                    each.add_knockout(&id, &called, &draw, None, by, at)
                }
            }
        })
        .await;
}

// Remembered by its two teams' short names as they are when it is added, which is what a scenario
// goes on calling it.
#[given(expr = "the test between {string} and {string} is added to {string}")]
async fn test_added(
    world: &mut HeldTournaments,
    first: String,
    second: String,
    tournament: String,
) {
    let first = world.the_team_made(&first, &tournament).clone();
    let second = world.the_team_made(&second, &tournament).clone();
    let name = format!("{} v {}", first.short_name, second.short_name);
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TestDetails {
                first_team: &first.id,
                second_team: &second.id,
                starts: each.starts(),
                finishes: each.finishes(),
                expected_matches: ExpectedMatches::from(10.0).expect("matches"),
                best_of: one(),
                group: None,
                rules: None,
            };
            each.add_test(&id, &details, by, at)
        })
        .await;
}

#[given(expr = "the block {string} of {string} is renamed {string}")]
async fn block_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.update_block(
                &id,
                &named(&renamed),
                one(),
                Rounds::from(1.0).expect("rounds"),
                false,
                None,
                None,
                by,
                at,
            )
        })
        .await;
}

#[given(regex = r#"^the (?:block|test) "([^"]*)" is archived in "([^"]*)"$"#)]
async fn competition_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_competition(&id, &TestPlayed::default(), by, at)
        })
        .await;
}

#[given(regex = r#"^the (?:block|test) "([^"]*)" is restored in "([^"]*)"$"#)]
async fn competition_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_competition(&id, by, at)
        })
        .await;
}

#[given(expr = "the block {string} is moved up in {string}")]
async fn competition_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.move_competition(&id, Direction::Up, by, at)
        })
        .await;
}

#[given(expr = "the competitions' streams are to be rebuilt before the tournament's")]
fn competitions_first(world: &mut HeldTournaments) {
    world.in_it.competitions_first = true;
}

// What an app is told -----------------------------------------------------------------------------

#[when(expr = "{string} is read for an app")]
async fn read_for_an_app(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(ITS_WEBSITE, &id).await;
}

#[when(expr = "{string} is read for an app on the website {string}")]
async fn read_for_an_app_on(world: &mut HeldTournaments, tournament: String, website: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(&website, &id).await;
}

#[when(expr = "a tournament there is not is read for an app")]
async fn none_read_for_an_app(world: &mut HeldTournaments) {
    world
        .ask_for_an_app(ITS_WEBSITE, "tournament/there-is-not")
        .await;
}

#[when(expr = "the competition {string} of {string} is read for an app")]
async fn competition_read_for_an_app(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&tournament);
    world.ask_for_a_competition(&of, &competition).await;
}

#[when(expr = "the competition {string} of {string} is read for an app as one of {string}")]
async fn competition_read_as_one_of(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    other: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&other);
    world.ask_for_a_competition(&of, &competition).await;
}

#[when(expr = "a competition of a tournament there is not is read for an app")]
async fn competition_of_none_read(world: &mut HeldTournaments) {
    world
        .ask_for_a_competition("tournament/there-is-not", "competition/there-is-not")
        .await;
}

#[then(expr = "no tournament is read")]
fn no_tournament_is_read(world: &mut HeldTournaments) {
    assert_eq!(world.in_it.read, Some(None));
}

#[then(regex = r"^the players read are (.+)$")]
fn the_players_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "no players are read")]
fn no_players_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().players, Vec::new());
}

#[then(expr = "the player {string} is read with the world ranking name {string}")]
fn player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    said: String,
) {
    assert_eq!(world.player_read(&name).world_ranking_name, said);
}

#[then(expr = "the player {string} is read with the handicap {string}")]
fn player_read_with_the_handicap(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).handicap, Some(said));
}

#[then(expr = "the player {string} is read with no handicap")]
fn player_read_with_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_read(&name).handicap, None);
}

#[then(expr = "the player {string} is read representing {string}")]
fn player_read_representing(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).representing, Some(said));
}

#[then(regex = r"^the teams read are (.+)$")]
fn the_teams_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "the team {string} is read with the short name {string}")]
fn team_read_with_the_short_name(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.team_read(&name).short_name, said);
}

#[then(regex = r#"^the team "([^"]*)" is read with the players (.+)$"#)]
fn team_read_with_the_players(world: &mut HeldTournaments, name: String, said: String) {
    let read: Vec<&str> = world
        .team_read(&name)
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "the team {string} is read with no players")]
fn team_read_with_no_players(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.team_read(&name).players, Vec::new());
}

#[then(
    expr = "the player {string} of the team {string} is read with the world ranking name {string}"
)]
fn team_player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    said: String,
) {
    let player = world
        .team_read(&team)
        .players
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} was not read."));
    assert_eq!(player.world_ranking_name, said);
}

#[then(regex = r"^the competitions read are (.+)$")]
fn the_competitions_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "no competitions are read")]
fn no_competitions_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().competitions, Vec::new());
}

#[then(regex = r#"^the competition "([^"]*)" is read as an? (block|swiss|knockout|test)$"#)]
fn competition_read_as(world: &mut HeldTournaments, name: String, kind: String) {
    assert_eq!(world.competition_read(&name).kind, kind);
}

#[then(expr = "the competition {string} is read at the address {string}")]
fn competition_read_at(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.competition_read(&name).address, address);
}

#[then(expr = "the competition is found")]
fn the_competition_is_found(world: &mut HeldTournaments) {
    assert!(
        matches!(
            world.in_it.competition,
            Some(CompetitionOfApps::Competition { .. })
        ),
        "{:?}",
        world.in_it.competition
    );
}

#[then(expr = "no competition is found")]
fn no_competition_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoCompetition)
    );
}

#[then(expr = "no tournament is found")]
fn no_tournament_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoTournament)
    );
}

// What the players' pages are told ----------------------------------------------------------------

// A refusal is what some scenarios are about, so it is kept to be asked of.
#[when(expr = "the people of {string} are read back for its pages")]
async fn people_read_back(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let people = standing
        .unit_of_work
        .in_transaction(|| async { pages.people_of(&id).await })
        .await;
    world.in_it.people = Some(people.map_err(|failure| failure.to_string()));
}

// As a player kept before slugs were is, which no event of the scenario's can make.
#[given(expr = "the slug kept for {string} of {string} is lost")]
async fn slug_lost(world: &mut HeldTournaments, name: String, tournament: String) {
    let (_, of, player) = world.the_player_made(&name).clone();
    assert_eq!(of, tournament, "{name} is not a player of {tournament}.");
    let standing = world.standing().await;
    sqlx::query("update tournament_players set slug = null where player_id = $1")
        .bind(player["playerId"].as_str())
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

#[then(expr = "the player {string} is read with no slug")]
fn read_with_no_slug(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_of_the_pages(&name).slug, None);
}

#[then(expr = "the people are not read back")]
fn people_not_read_back(world: &mut HeldTournaments) {
    assert!(
        matches!(world.in_it.people, Some(Err(_))),
        "{:?}",
        world.in_it.people
    );
}

#[then(expr = "the player {string} is read as archived")]
fn read_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.player_of_the_pages(&name).archived);
}

#[then(expr = "the player {string} of the team {string} is read with the slug {string}")]
fn team_player_read_with_the_slug(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    slug: String,
) {
    assert_eq!(
        world.team_player_of_the_pages(&name, &team).slug,
        Some(slug)
    );
}

#[then(expr = "the player {string} of the team {string} is read as archived")]
fn team_player_read_as_archived(world: &mut HeldTournaments, name: String, team: String) {
    assert!(world.team_player_of_the_pages(&name, &team).archived);
}

// What is held of a team's players -----------------------------------------------------------------

// The ids a team's player is kept with, one for each sport, read from the table, since what an app
// is told does not say them.
#[when(expr = "the players of the team {string} of {string} are read back")]
async fn team_players_read_back(world: &mut HeldTournaments, team: String, tournament: String) {
    let id = world.the_team_made(&team, &tournament).id.clone();
    let standing = world.standing().await;
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "select name, ac_world_ranking_id, gc_world_ranking_id
           from tournament_team_players
          where team_id = $1",
    )
    .bind(id.value())
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
    world.in_it.team_players_held = rows
        .into_iter()
        .map(|(name, ac, gc)| json!({"name": name, "ac": ac, "gc": gc}))
        .collect();
}

#[then(expr = "the team's player {string} is held as golf croquet player {int}")]
async fn team_player_held_as_golf_croquet(world: &mut HeldTournaments, name: String, number: i32) {
    let id = world
        .ranked_id("gc_world_ranking_players", "gc_world_ranking_id", number)
        .await;
    assert_eq!(world.held_team_player(&name)["gc"], json!(id));
}

#[then(expr = "the team's player {string} is held as no association croquet player")]
fn team_player_held_as_no_association_croquet(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_team_player(&name)["ac"], Value::Null);
}
