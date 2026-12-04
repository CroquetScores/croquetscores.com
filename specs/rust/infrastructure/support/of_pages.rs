// The steps of what the public pages of a tournament are told of it, over the world of the
// tournaments the read models hold, in support/held_tournaments.rs: the tournament as every page
// shows it, the teams its pages name, and its competitions in use, each asked as a page asks it.
// Included by the steps of the feature about what the pages show.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_pages::{
    CompetitionInUse, TeamOfTournamentPage, TournamentOfPage, TournamentPages as _,
};
use cucumber::{given, then, when};

use crate::held_tournaments::{HeldTournaments, quoted};

impl HeldTournaments {
    async fn page_read_back(&mut self, id: &str) {
        let standing = self.standing().await;
        let pages = Arc::clone(&standing.pages);
        let page = standing
            .unit_of_work
            .in_transaction(|| async { pages.tournament(id).await })
            .await
            .expect("read back");
        self.of_pages.page = Some(page);
    }

    fn the_page(&self) -> &TournamentOfPage {
        self.of_pages
            .page
            .as_ref()
            .expect("No page was asked for.")
            .as_ref()
            .expect("No page was read.")
    }

    fn team_of_the_pages(&self, name: &str) -> &TeamOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    fn in_use(&self) -> &[CompetitionInUse] {
        self.of_pages
            .in_use
            .as_deref()
            .expect("No competitions in use were asked for.")
    }

    // What the scenario calls the competition whose id is written `id`.
    fn competition_called(&self, id: &str) -> String {
        self.competitions_made
            .iter()
            .find(|made| made.id == id)
            .map_or_else(|| id.to_owned(), |made| made.name.clone())
    }

    fn the_competition_in_use(&mut self, name: &str) -> CompetitionInUse {
        self.in_use()
            .iter()
            .find(|each| self.competition_called(&each.id) == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name} is not in use."))
    }
}

// What is in the tournament, and the games of its competitions, are kept too, since the pages ask
// them together.
#[given(expr = "the tournament pages read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.games.keeping = true;
    world.standing().await;
}

// What a tournament is to be, and what is done to it ----------------------------------------------

#[given(expr = "{string} is subtitled {string}")]
fn is_subtitled(world: &mut HeldTournaments, name: String, subtitle: String) {
    world.the_to_be_of(&name).subtitle = Some(subtitle);
}

#[given(expr = "{string} is to be played by teams")]
fn to_be_played_by_teams(world: &mut HeldTournaments, name: String) {
    world.the_to_be_of(&name).format = "Teams".to_owned();
}

#[given(expr = "the level tests of {string} are drawn")]
async fn level_tests_drawn(world: &mut HeldTournaments, name: String) {
    let at = HeldTournaments::moment().to_iso_string();
    world
        .updated(&name, &at, |to_be| to_be.level_tests_drawn = true)
        .await;
}

// As the read models are before they are made again after an upgrade, which no event of the
// scenario's can make.
#[given(expr = "the format of {string} is not kept")]
async fn format_not_kept(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    sqlx::query("update tournaments set format = null where tournament_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

// The tournament as every page shows it ------------------------------------------------------------

#[when(expr = "the page of {string} is read back")]
async fn the_page_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    world.page_read_back(&id).await;
}

#[when(expr = "the page of a tournament there is not is read back")]
async fn no_page_read_back(world: &mut HeldTournaments) {
    world
        .page_read_back("tournament/00000000-0000-4000-8000-000000000000")
        .await;
}

#[then(expr = "no page is read")]
fn no_page_is_read(world: &mut HeldTournaments) {
    assert_eq!(world.of_pages.page, Some(None));
}

#[then(expr = "the tournament's page is called {string}")]
fn page_called(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_page().name, name);
}

#[then(expr = "the tournament's page has the subtitle {string}")]
fn page_has_the_subtitle(world: &mut HeldTournaments, subtitle: String) {
    assert_eq!(world.the_page().subtitle, Some(subtitle));
}

#[then(expr = "the tournament's page has no subtitle")]
fn page_has_no_subtitle(world: &mut HeldTournaments) {
    assert_eq!(world.the_page().subtitle, None);
}

#[then(expr = "the tournament's page is played in the country {string}")]
fn page_played_in_the_country(world: &mut HeldTournaments, country: String) {
    assert_eq!(world.the_page().country, country);
}

#[then(expr = "the tournament's page starts on {string}")]
fn page_starts_on(world: &mut HeldTournaments, day: String) {
    assert_eq!(world.the_page().starts, day);
}

#[then(expr = "the tournament's page finishes on {string}")]
fn page_finishes_on(world: &mut HeldTournaments, day: String) {
    assert_eq!(world.the_page().finishes, day);
}

#[then(regex = r"^the competitions of the page are (.+)$")]
fn the_competitions_of_the_page_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .the_page()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "the first competition of the page is the test of {string} and {string}")]
fn first_competition_is_the_test_of(world: &mut HeldTournaments, first: String, second: String) {
    let teams = world
        .the_page()
        .competitions
        .first()
        .expect("The page has no competition.")
        .teams
        .as_ref()
        .expect("The first competition of the page is not a test.");
    assert_eq!(
        (teams.first.as_str(), teams.second.as_str()),
        (first.as_str(), second.as_str())
    );
}

#[then(expr = "the tournament's page is played in the format {string}")]
fn page_played_in_the_format(world: &mut HeldTournaments, format: String) {
    assert_eq!(world.the_page().format, Some(format));
}

#[then(expr = "the tournament's page has no format")]
fn page_has_no_format(world: &mut HeldTournaments) {
    assert_eq!(world.the_page().format, None);
}

#[then(expr = "the tournament's page draws a test level on matches")]
fn page_draws_a_level_test(world: &mut HeldTournaments) {
    assert!(world.the_page().level_tests_drawn);
}

#[then(expr = "the tournament's page does not draw a test level on matches")]
fn page_does_not_draw_a_level_test(world: &mut HeldTournaments) {
    assert!(!world.the_page().level_tests_drawn);
}

// Its people, as the pages name them ----------------------------------------------------------------

#[then(regex = r"^the teams of the pages are (.+)$")]
fn the_teams_of_the_pages_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .people_read()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "the pages have no teams")]
fn the_pages_have_no_teams(world: &mut HeldTournaments) {
    assert_eq!(world.people_read().teams, Vec::new());
}

#[then(expr = "the team {string} of the pages is archived")]
fn team_of_the_pages_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.team_of_the_pages(&name).archived);
}

#[then(expr = "the team {string} of the pages is not archived")]
fn team_of_the_pages_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.team_of_the_pages(&name).archived);
}

#[then(expr = "the team {string} of the pages is known for short as {string}")]
fn team_of_the_pages_known_for_short(world: &mut HeldTournaments, name: String, short: String) {
    assert_eq!(world.team_of_the_pages(&name).short_name, short);
}

#[then(expr = "the team {string} of the pages flies the flag {string}")]
fn team_of_the_pages_flies(world: &mut HeldTournaments, name: String, flag: String) {
    assert_eq!(world.team_of_the_pages(&name).flag, Some(flag));
}

#[then(expr = "the team {string} of the pages flies no flag")]
fn team_of_the_pages_flies_no_flag(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.team_of_the_pages(&name).flag, None);
}

#[then(regex = r#"^the team "([^"]*)" of the pages has the players (.+)$"#)]
fn team_of_the_pages_has_the_players(world: &mut HeldTournaments, name: String, said: String) {
    let read: Vec<&str> = world
        .team_of_the_pages(&name)
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

// In no order of their own: the pages that list them put them in theirs.
#[then(expr = "{string} is one of the players of the pages")]
fn one_of_the_players_of_the_pages(world: &mut HeldTournaments, name: String) {
    let read = &world.people_read().players;
    assert!(read.iter().any(|each| each.name == name), "{read:?}");
}

#[then(expr = "the pages have no players")]
fn the_pages_have_no_players(world: &mut HeldTournaments) {
    assert_eq!(world.people_read().players, Vec::new());
}

// Its competitions in use ---------------------------------------------------------------------------

#[when(expr = "the competitions in use of {string} are read back")]
async fn in_use_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let in_use = standing
        .unit_of_work
        .in_transaction(|| async { pages.competitions_in_use(&id).await })
        .await
        .expect("read back");
    world.of_pages.in_use = Some(in_use);
}

#[then(regex = r"^the competitions in use are (.+)$")]
fn the_competitions_in_use_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<String> = world
        .in_use()
        .iter()
        .map(|each| world.competition_called(&each.id))
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "no competitions are in use")]
fn no_competitions_are_in_use(world: &mut HeldTournaments) {
    assert_eq!(world.in_use(), Vec::new());
}

#[then(regex = r#"^the competition in use "([^"]*)" is an? (block|knockout|test)$"#)]
fn competition_in_use_is(world: &mut HeldTournaments, name: String, kind: String) {
    assert_eq!(world.the_competition_in_use(&name).kind, kind);
}

#[then(expr = "the competition in use {string} has no teams")]
fn competition_in_use_has_no_teams(world: &mut HeldTournaments, name: String) {
    let found = world.the_competition_in_use(&name);
    assert_eq!((found.first_team, found.second_team), (None, None));
}

#[then(expr = "the competition in use {string} is expected to have {int} matches")]
fn competition_in_use_expected(world: &mut HeldTournaments, name: String, matches: u32) {
    assert_eq!(
        world.the_competition_in_use(&name).expected_matches,
        Some(matches)
    );
}

#[then(expr = "the competition in use {string} has matches the best of {int}")]
fn competition_in_use_best_of(world: &mut HeldTournaments, name: String, games: u32) {
    assert_eq!(world.the_competition_in_use(&name).best_of, Some(games));
}

#[then(expr = "the competition in use {string} has no best-of of a test")]
fn competition_in_use_no_best_of(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_competition_in_use(&name).best_of, None);
}

// Each team by the id the tournament keeps it by, found by the name it was added with.
#[then(
    expr = "the competition in use {string} is between the teams {string} and {string} of {string}"
)]
fn competition_in_use_is_between(
    world: &mut HeldTournaments,
    name: String,
    first: String,
    second: String,
    tournament: String,
) {
    let of = world.the_tournament(&tournament);
    let team = |called: &str| {
        of.teams()
            .into_iter()
            .find(|each| each.name().as_str() == called)
            .map(|each| each.id().value().to_owned())
            .unwrap_or_else(|| panic!("{tournament} has no team called {called}."))
    };
    let found = world.the_competition_in_use(&name);
    assert_eq!(
        (found.first_team, found.second_team),
        (Some(team(&first)), Some(team(&second)))
    );
}
