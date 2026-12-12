// The steps of what the public pages of a tournament are told of it, over the world of the
// tournaments the read models hold, in support/held_tournaments.rs: the tournament as every page
// shows it, the teams its pages name, the names of its players as a standing names them, its
// competitions in use, and a competition and its players as its own page asks for them, each asked
// as a page asks it.
// Included by the steps of the feature about what the pages show.
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_pages::{
    CompetitionInUse, CompetitionOfPage, PlayerOfPage, TeamOfTournamentPage, TournamentOfPage,
    TournamentPages as _,
};
use croquetscores_domain::events::Maybe;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then, when};

use crate::held_tournaments::{HeldTournaments, quoted};

impl HeldTournaments {
    /// Reads back the page of the tournament whose id is written `id`, for the steps after to
    /// look at.
    ///
    /// # Panics
    ///
    /// Where the page cannot be read, or where the database cannot be made, as
    /// `HeldTournaments::standing` says.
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

    /// The page that was read back.
    ///
    /// # Panics
    ///
    /// Where no page was asked for, or none was read.
    fn the_page(&self) -> &TournamentOfPage {
        self.of_pages
            .page
            .as_ref()
            .expect("No page was asked for.")
            .as_ref()
            .expect("No page was read.")
    }

    /// The team called `name`, as the pages read it.
    ///
    /// # Panics
    ///
    /// Where no team called `name` was read, or as `HeldTournaments::people_read` does: nobody was
    /// asked for, or reading them failed.
    fn team_of_the_pages(&self, name: &str) -> &TeamOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The competitions found in use.
    ///
    /// # Panics
    ///
    /// Where no competitions in use were asked for.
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

    /// The competition the scenario calls `name`, among those found in use.
    ///
    /// # Panics
    ///
    /// Where no competitions in use were asked for, or `name` is not among them.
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

// The names of its players ----------------------------------------------------------------------

#[when(expr = "the names of the players of {string} are read back")]
async fn names_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let names = standing
        .unit_of_work
        .in_transaction(|| async { pages.names_of_players(&id).await })
        .await
        .expect("read back");
    world.of_pages.names = Some(names);
}

impl HeldTournaments {
    /// The names of the players read, by their ids.
    ///
    /// # Panics
    ///
    /// Where no names of players were asked for.
    fn names_read(&self) -> &HashMap<String, String> {
        self.of_pages
            .names
            .as_ref()
            .expect("No names of players were asked for.")
    }

    /// The id of the player the scenario made as `name` in `tournament`, as it is written.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was made in `tournament`.
    fn player_made(&self, name: &str, tournament: &str) -> String {
        self.games
            .players
            .iter()
            .find(|(key, _)| *key == format!("{name} of {tournament}"))
            .map(|(_, id)| id.value().to_owned())
            .unwrap_or_else(|| panic!("No player called {name} was made in {tournament}."))
    }
}

#[then(expr = "the name of the player {string} of {string} is {string}")]
fn name_of_player(world: &mut HeldTournaments, player: String, tournament: String, name: String) {
    let id = world.player_made(&player, &tournament);
    assert_eq!(world.names_read().get(&id), Some(&name));
}

#[then(expr = "the player {string} of {string} is not named")]
fn player_not_named(world: &mut HeldTournaments, player: String, tournament: String) {
    let id = world.player_made(&player, &tournament);
    assert_eq!(world.names_read().get(&id), None);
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

// A competition as its own page asks for it ---------------------------------------------------------

impl HeldTournaments {
    /// A block whose matches are each the best of `best_of`, played in `rounds` rounds as `rules`
    /// say. Not the block the steps of a competition's games make, which is always the best of 1 in
    /// one round: what these scenarios are about is what a block says it is played as.
    ///
    /// # Panics
    ///
    /// Where `name` is not a competition's name, `best_of` not a best of or `rounds` not a number
    /// of rounds, or as `HeldTournaments::done_to` does: no tournament called `tournament` was
    /// created, it refuses the block, or what it records cannot be projected.
    async fn block_made_as(
        &mut self,
        name: &str,
        tournament: &str,
        (best_of, rounds): (f64, f64),
        rules: Option<&CompetitionRulesSaid>,
    ) {
        let id = self.competition_remembered(name, tournament);
        self.done_to(tournament, |each, by, at| {
            each.add_block(
                &id,
                &CompetitionName::new(name).expect("a name"),
                BestOf::new(best_of).expect("a best of"),
                Rounds::new(rounds).expect("rounds"),
                rules,
                None,
                by,
                at,
            )
        })
        .await;
    }

    /// The competition found for its page.
    ///
    /// # Panics
    ///
    /// Where no competition was asked for, or none was found.
    fn the_competition_found(&self) -> &CompetitionOfPage {
        self.of_pages
            .competition
            .as_ref()
            .expect("No competition was asked for.")
            .as_ref()
            .expect("No competition was found.")
    }

    /// The players read for a page.
    ///
    /// # Panics
    ///
    /// Where no players were asked for, or reading them failed.
    fn the_players_of_the_page(&self) -> &[PlayerOfPage] {
        self.of_pages
            .players
            .as_ref()
            .expect("No players were asked for.")
            .as_deref()
            .unwrap_or_else(|failure| panic!("The players were not read: {failure}"))
    }

    /// The player called `name`, among the players read for a page.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was read, or as `HeldTournaments::the_players_of_the_page`
    /// does.
    fn the_player_of_the_page(&self, name: &str) -> &PlayerOfPage {
        self.the_players_of_the_page()
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }
}

#[given(expr = "a block named {string} played in {int} rounds is made in {string}")]
async fn block_made_in_rounds(
    world: &mut HeldTournaments,
    name: String,
    rounds: u32,
    tournament: String,
) {
    world
        .block_made_as(&name, &tournament, (1.0, f64::from(rounds)), None)
        .await;
}

#[given(expr = "a block named {string} played as the best of {int} is made in {string}")]
async fn block_made_best_of(
    world: &mut HeldTournaments,
    name: String,
    best_of: u32,
    tournament: String,
) {
    world
        .block_made_as(&name, &tournament, (f64::from(best_of), 1.0), None)
        .await;
}

#[given(expr = "a block named {string} played to {int} hoops is made in {string}")]
async fn block_made_to_hoops(
    world: &mut HeldTournaments,
    name: String,
    hoops: u32,
    tournament: String,
) {
    let rules = CompetitionRulesSaid {
        maximum_hoops: Maybe::Value(f64::from(hoops)),
        ..CompetitionRulesSaid::default()
    };
    world
        .block_made_as(&name, &tournament, (1.0, 1.0), Some(&rules))
        .await;
}

#[when(expr = "the competition {string} of {string} is read back")]
async fn competition_read_back(world: &mut HeldTournaments, slug: String, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let found = standing
        .unit_of_work
        .in_transaction(|| async { pages.competition(&id, &slug).await })
        .await
        .expect("read back");
    world.of_pages.competition = Some(found);
}

#[then(expr = "no competition is found for the page")]
fn no_competition_found(world: &mut HeldTournaments) {
    assert_eq!(world.of_pages.competition, Some(None));
}

#[then(expr = "the competition found is called {string}")]
fn competition_found_called(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_competition_found().name, name);
}

#[then(regex = r"^the competition found is an? (block|test)$")]
fn competition_found_is(world: &mut HeldTournaments, kind: String) {
    assert_eq!(world.the_competition_found().kind, kind);
}

#[then(expr = "the competition found is played as the best of {int}")]
fn competition_found_best_of(world: &mut HeldTournaments, games: u32) {
    assert_eq!(world.the_competition_found().best_of, Some(games));
}

#[then(expr = "the competition found has no best-of of its own")]
fn competition_found_no_best_of(world: &mut HeldTournaments) {
    assert_eq!(world.the_competition_found().best_of, None);
}

#[then(expr = "the competition found is played in {int} rounds")]
fn competition_found_rounds(world: &mut HeldTournaments, rounds: u32) {
    assert_eq!(world.the_competition_found().rounds, Some(rounds));
}

#[then(expr = "the competition found is played to {int} hoops")]
fn competition_found_hoops(world: &mut HeldTournaments, hoops: u32) {
    assert_eq!(
        world.the_competition_found().maximum_hoops,
        Some(Some(hoops))
    );
}

// Never said, which leaves it to the tournament's sport, and not said to have no most.
#[then(expr = "the competition found does not say its most hoops")]
fn competition_found_says_no_hoops(world: &mut HeldTournaments) {
    assert_eq!(world.the_competition_found().maximum_hoops, None);
}

// The players of a competition, as its page names them ----------------------------------------------

// Made as the steps of a competition's games make a player, and remembered where they remember
// theirs, so that the player can be entered in a competition by the same words.
#[given(expr = "the player {string} with the handicap {string} is made in {string}")]
async fn player_made_with_handicap(
    world: &mut HeldTournaments,
    name: String,
    handicap: String,
    tournament: String,
) {
    let id = TournamentPlayerId::mint();
    world
        .games
        .players
        .push((format!("{name} of {tournament}"), id.clone()));
    world
        .done_to(&tournament, |each, by, at| {
            let details = TournamentPlayerDetails {
                name: &name,
                representing: None,
                handicap: Some(&handicap),
                flag: None,
                world_ranking_name: None,
            };
            each.add_player(id, &details, by, at)
        })
        .await;
}

// As the read models are before they are made again after an upgrade, which no event of the
// scenario's can make.
#[given(expr = "the slug of the player {string} of {string} is no longer kept")]
async fn player_slug_not_kept(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.player_made(&name, &tournament);
    let standing = world.standing().await;
    sqlx::query("update tournament_players set slug = null where player_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

#[when(expr = "the players of {string} of {string} are read back for its page")]
async fn players_read_back(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let players = standing
        .unit_of_work
        .in_transaction(|| async { pages.players_of(id.value()).await })
        .await
        .map_err(|failure| failure.to_string());
    world.of_pages.players = Some(players);
}

#[then(regex = r"^the players of the page are (.+)$")]
fn the_players_of_the_page_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .the_players_of_the_page()
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

#[then(expr = "the players of the page cannot be read")]
fn the_players_cannot_be_read(world: &mut HeldTournaments) {
    let read = world
        .of_pages
        .players
        .as_ref()
        .expect("No players were asked for.");
    assert!(read.is_err(), "{read:?}");
}

#[then(expr = "the player {string} of the page has the handicap {string}")]
fn player_of_the_page_handicap(world: &mut HeldTournaments, name: String, handicap: String) {
    assert_eq!(world.the_player_of_the_page(&name).handicap, Some(handicap));
}

#[then(expr = "the player {string} of the page has no handicap")]
fn player_of_the_page_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_player_of_the_page(&name).handicap, None);
}

#[then(expr = "no players are read for the page")]
fn the_page_has_no_players(world: &mut HeldTournaments) {
    assert_eq!(world.the_players_of_the_page(), Vec::new());
}

#[then(expr = "the player {string} of the page has the slug {string}")]
fn player_of_the_page_has_the_slug(world: &mut HeldTournaments, name: String, slug: String) {
    assert_eq!(world.the_player_of_the_page(&name).slug, slug);
}

#[then(expr = "the player {string} of the page is withdrawn")]
fn player_of_the_page_withdrawn(world: &mut HeldTournaments, name: String) {
    assert!(world.the_player_of_the_page(&name).withdrawn);
}

#[then(expr = "the player {string} of the page is not withdrawn")]
fn player_of_the_page_not_withdrawn(world: &mut HeldTournaments, name: String) {
    assert!(!world.the_player_of_the_page(&name).withdrawn);
}
