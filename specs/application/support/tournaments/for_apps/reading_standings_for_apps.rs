//! The steps of asking for a competition's standings as the apps ask, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, by the ids of the tournament and the competition the
//! scenario names, with nobody signed in, and what they answered, each line named by what the
//! tournament calls its player. What was answered is kept where a page read is kept
//! (`reading_tournament_pages.rs`), as a page with no heading above it. Included by the steps of
//! asking for the standings for the apps.
use croquetscores_application::operations::tournaments::for_apps::standings_for_apps::{
    StandingForApps, StandingsForApps, StandingsToTell,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::CompetitionInTournament;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks the mediator for the standings of the competition `competition` of the tournament
    /// `tournament`, both by their ids, on `website`, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or asking the mediator panics, as
    /// `Mediator::query` says.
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

    /// Asks for the standings of the competition `competition` of the tournament `tournament`, both
    /// as the scenario calls them, by their ids.
    ///
    /// # Panics
    ///
    /// Where no tournament called `tournament` was created, nothing keeps tournaments, reading it
    /// from the store fails, nothing is kept of it, or it has no competition called `competition`,
    /// archived or not; or where no part of the application has been stood up, or asking the
    /// mediator panics, as `Mediator::query` says.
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

    /// The standings last answered.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page read was not the standings.
    fn standings_answered(&self) -> &StandingsToTell {
        self.page_answered_as::<StandingsToTell>()
    }

    /// The line of the standings answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no standings were answered, as `standings_answered` says, or they have no line called
    /// `name`.
    fn line_of(&self, name: &str) -> &StandingForApps {
        self.standings_answered()
            .standings
            .iter()
            .find(|line| line.name == name)
            .unwrap_or_else(|| panic!("{name} has no line."))
    }
}

/// What the tournament calls `competition`.
fn name_of(competition: &CompetitionInTournament) -> &str {
    competition.reference.name().as_str()
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the standings of the competition `competition` of the tournament `tournament`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing keeps tournaments, reading it from
/// the store fails, nothing is kept of it, or it has no competition called `competition`; or where
/// no part of the application has been stood up, or asking the mediator panics, as
/// `Mediator::query` says.
#[when(expr = "the standings of {string} of {string} are asked for")]
async fn asked_for(world: &mut Accounts, competition: String, tournament: String) {
    world
        .ask_for_the_standings_of("croquetscores.com", &competition, &tournament)
        .await;
}

/// Asks on `website` for the standings of the competition `competition` of the tournament
/// `tournament`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing keeps tournaments, reading it from
/// the store fails, nothing is kept of it, or it has no competition called `competition`; or where
/// no part of the application has been stood up, or asking the mediator panics, as
/// `Mediator::query` says.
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

/// Asks for the standings of a competition the tournament `tournament` has not got.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or no part of the application has been
/// stood up, or asking the mediator panics, as `Mediator::query` says.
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

/// Checks which competition the standings answered are of.
///
/// # Panics
///
/// Where no standings were answered, or they are of another competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the standings answered are of the competition {string}")]
fn of_the_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.standings_answered().competition.name, name);
}

/// Checks which kind of competition the standings answered are of.
///
/// # Panics
///
/// Where no standings were answered, or they are of another kind of competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the standings answered are of a (block|Swiss)$")]
fn of_a_kind(world: &mut Accounts, kind: String) {
    assert_eq!(
        world.standings_answered().competition.kind,
        kind.to_lowercase()
    );
}

// The lines ---------------------------------------------------------------------------------------

/// Checks how many lines the standings answered have.
///
/// # Panics
///
/// Where no standings were answered, or they have another number of lines.
#[then(expr = "the standings answered have {int} lines")]
fn lines(world: &mut Accounts, count: usize) {
    assert_eq!(world.standings_answered().standings.len(), count);
}

/// Checks whose a line of the standings answered is, by its place.
///
/// # Panics
///
/// Where no standings were answered, or the line at that place is of another, or there is none
/// there.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks which player of the tournament a line of the standings answered is of.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, nothing keeps tournaments, reading it from
/// the store fails, nothing is kept of it, it has no player called `player`, no standings were
/// answered, they have no line called `name`, or the line is of another player.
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
        .unwrap_or_else(|| panic!("{tournament} has no player called {player}."))
        .id()
        .to_string();
    assert_eq!(world.line_of(&name).player_id, player_id);
}

/// Checks how many a line of the standings answered has played.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has another number
/// played.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has {int} played")]
fn played(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).played, count);
}

/// Checks how many a line of the standings answered has won.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has another number won.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has {int} won")]
fn won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).won, count);
}

/// Checks how many a line of the standings answered has lost.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has another number
/// lost, or says nothing of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has {int} lost")]
fn lost(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).lost, Some(count));
}

/// Checks how many games a line of the standings answered has won.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has another number of
/// games won, or says nothing of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has {int} games won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).games_won, Some(count));
}

/// Checks the net games of a line of the standings answered.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has other net games, or
/// says nothing of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has net games of {int}")]
fn net_games(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).net_games, Some(count));
}

/// Checks the net hoops of a line of the standings answered.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has other net hoops.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.line_of(&name).net_hoops, count);
}

/// Checks a line of the standings answered says nothing of matches lost.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it says how many were
/// lost.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} says nothing of matches lost")]
fn no_lost(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).lost, None);
}

/// Checks a line of the standings answered says nothing of games won.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it says how many were won.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} says nothing of games won")]
fn no_games_won(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).games_won, None);
}

/// Checks a line of the standings answered says nothing of net games.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it says what they are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} says nothing of net games")]
fn no_net_games(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).net_games, None);
}

/// Checks the row of the block's grid a line of the standings answered says the player is in.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it says another row, or
/// none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} is {int} in the block's order")]
fn in_the_blocks_order(world: &mut Accounts, name: String, row: i64) {
    assert_eq!(world.line_of(&name).display_order, Some(row));
}

/// Checks a line of the standings answered says nothing of the row of a grid.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it says a row.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} says nothing of the block's order")]
fn nothing_of_the_blocks_order(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).display_order, None);
}

/// Checks the place of a line of the standings answered.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it is placed otherwise, or
/// has no place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} is placed {int}")]
fn placed(world: &mut Accounts, name: String, place: i64) {
    assert_eq!(world.line_of(&name).position, Some(place));
}

/// Checks a line of the standings answered has no place.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it has one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the line of {string} has no place")]
fn no_place(world: &mut Accounts, name: String) {
    assert_eq!(world.line_of(&name).position, None);
}

/// Checks whether a line of the standings answered is shared.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it is shared where the
/// step says not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the line of "(.*)" is (not )?shared$"#)]
fn shared(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.line_of(&name).shared, not.is_empty());
}

/// Checks whether a line of the standings answered is withdrawn.
///
/// # Panics
///
/// Where no standings were answered, they have no line called `name`, or it is withdrawn where the
/// step says not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the line of "(.*)" is (not )?withdrawn$"#)]
fn withdrawn(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.line_of(&name).withdrawn, not.is_empty());
}
