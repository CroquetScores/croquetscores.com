// The steps of asking for a competition's standings as the apps ask, over the world of the
// application's features about accounts and tournaments: askings sent through the mediator the
// application's tournaments are stood up in, by the ids of the tournament and the competition the
// scenario names, with nobody signed in, and what they answered, each line named by what the
// tournament calls its player. What was answered is kept where a page read is kept
// (reading_tournament_pages.rs), as a page with no heading above it. Included by the steps of
// asking for the standings for the apps.
use croquetscores_application::operations::tournaments::standings_for_apps::{
    StandingForApps, StandingsForApps, StandingsToTell,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::CompetitionInTournament;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_the_standings(&mut self, website: &str, tournament: &str, competition: &str) {
        let outcome = self
            .mediator()
            .query(StandingsForApps {
                website: website.to_owned(),
                tournament: tournament.to_owned(),
                competition: competition.to_owned(),
            })
            .await;
        self.page_answered_alone(outcome);
    }

    // Asks for the standings of the competition `competition` of the tournament `tournament`, both
    // as the scenario calls them, by their ids.
    async fn ask_for_the_standings_of(
        &mut self,
        website: &str,
        competition: &str,
        tournament: &str,
    ) {
        let id = self.tournament_named(tournament);
        let kept = self
            .tournaments_keeping()
            .tournament(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of {tournament}."));
        let competitions = kept.competitions();
        // An archived competition is renamed "Block A (1)" so that its name is free again, and is
        // still asked for by what the scenario called it.
        let archived = format!("{competition} (");
        let found = competitions
            .iter()
            .find(|each| name_of(each) == competition)
            .or_else(|| {
                competitions
                    .iter()
                    .find(|each| name_of(each).starts_with(&archived))
            })
            .unwrap_or_else(|| panic!("{tournament} has no competition called {competition}."));
        let competition_id = found.reference.id().to_string();
        self.ask_for_the_standings(website, id.value(), &competition_id)
            .await;
    }

    fn standings_answered(&self) -> &StandingsToTell {
        self.page_answered_as::<StandingsToTell>()
    }

    fn line_of(&self, name: &str) -> &StandingForApps {
        self.standings_answered()
            .standings
            .iter()
            .find(|line| line.name == name)
            .unwrap_or_else(|| panic!("{name} has no line."))
    }
}

fn name_of(competition: &CompetitionInTournament) -> &str {
    competition.reference.name().as_str()
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the standings of {string} of {string} are asked for")]
async fn asked_for(world: &mut Accounts, competition: String, tournament: String) {
    world
        .ask_for_the_standings_of("croquetscores.com", &competition, &tournament)
        .await;
}

#[when(expr = "the standings of {string} of {string} are asked for on the website {string}")]
async fn asked_for_on(
    world: &mut Accounts,
    competition: String,
    tournament: String,
    website: String,
) {
    world
        .ask_for_the_standings_of(&website, &competition, &tournament)
        .await;
}

#[when(expr = "the standings of a competition {string} has not got are asked for")]
async fn asked_for_none(world: &mut Accounts, tournament: String) {
    let id = world.tournament_named(&tournament);
    world
        .ask_for_the_standings(
            "croquetscores.com",
            id.value(),
            &CompetitionId::mint().to_string(),
        )
        .await;
}

// The competition ---------------------------------------------------------------------------------

#[then(expr = "the standings answered are of the competition {string}")]
fn of_the_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.standings_answered().competition.name, name);
}

#[then(regex = r"^the standings answered are of a (block|Swiss)$")]
fn of_a_kind(world: &mut Accounts, kind: String) {
    assert_eq!(
        world.standings_answered().competition.kind,
        kind.to_lowercase()
    );
}

// The lines ---------------------------------------------------------------------------------------

#[then(expr = "the standings answered have {int} lines")]
fn lines(world: &mut Accounts, count: usize) {
    assert_eq!(world.standings_answered().standings.len(), count);
}

#[then(regex = r#"^the (first|second|third) line of the standings is of "(.*)"$"#)]
fn line_at(world: &mut Accounts, which: String, name: String) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == which)
        .expect("a place");
    assert_eq!(
        world
            .standings_answered()
            .standings
            .get(at)
            .map(|line| line.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the line of {string} is of the player {string} of {string}")]
async fn of_the_player(world: &mut Accounts, name: String, player: String, tournament: String) {
    let id = world.tournament_named(&tournament);
    let kept = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {tournament}."));
    let player_id = kept
        .players()
        .into_iter()
        .find(|each| each.name().as_str() == player)
        .map(|each| each.id().to_string())
        .unwrap_or_else(|| panic!("{tournament} has no player called {player}."));
    assert_eq!(world.line_of(&name).player_id, player_id);
}

#[then(expr = "the line of {string} has {int} played")]
fn played(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).played, count);
}

#[then(expr = "the line of {string} has {int} won")]
fn won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).won, count);
}

#[then(expr = "the line of {string} has {int} lost")]
fn lost(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).lost, Some(count));
}

#[then(expr = "the line of {string} has {int} games won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).games_won, Some(count));
}

#[then(expr = "the line of {string} has net games of {int}")]
fn net_games(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).net_games, Some(count));
}

#[then(expr = "the line of {string} has net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).net_hoops, count);
}

#[then(expr = "the line of {string} says nothing of matches lost")]
fn no_lost(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).lost, None);
}

#[then(expr = "the line of {string} says nothing of games won")]
fn no_games_won(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).games_won, None);
}

#[then(expr = "the line of {string} says nothing of net games")]
fn no_net_games(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).net_games, None);
}

#[then(expr = "the line of {string} is placed {int}")]
fn placed(world: &mut Accounts, name: String, place: i64) {
    assert_eq!(world.line_of(&name).position, Some(place));
}

#[then(expr = "the line of {string} has no place")]
fn no_place(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).position, None);
}

#[then(regex = r#"^the line of "(.*)" is (not )?shared$"#)]
fn shared(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.line_of(&name).shared, not.is_empty());
}

#[then(regex = r#"^the line of "(.*)" is (not )?withdrawn$"#)]
fn withdrawn(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.line_of(&name).withdrawn, not.is_empty());
}
