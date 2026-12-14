//! The steps of asking for a tournament's page, as those who run it read it, over the world of the
//! application's features about accounts and tournaments: askings through the mediator the
//! application's tournaments are stood up in, of a tournament found where the scenario says or
//! where the tournament it names is found now, and what they answered. Included by the steps of
//! asking for a tournament's page.
use croquetscores_application::operations::tournaments::tournament_page::{
    PartInTournament, TournamentAsPaged, TournamentPage,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the page of the tournament at `at`, as the account registered at `address`, and
    /// keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address or no account was registered at it, or no part of
    /// the application has been stood up or the asking panics in the mediator, as `Mediator::query`
    /// says.
    async fn ask_for_the_page(&mut self, address: &str, at: String) {
        let account = self.account_id_for(address);
        let outcome = self
            .mediator()
            .query(TournamentPage {
                account: account.value().to_owned(),
                address: at,
            })
            .await;
        self.tournaments.page_asked_for = self.answered_or_refused(outcome);
    }

    /// The page answered, once it was not refused: a step reading it from a refused request would
    /// say the reader may do nothing when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the page not having been asked for or the asking having been
    /// refused.
    fn the_page_answered(&self) -> &TournamentAsPaged {
        self.tournaments
            .page_asked_for
            .as_ref()
            .unwrap_or_else(|| panic!("Asking was refused: {:?}", self.failure))
    }
}

/// Where the tournament called `name` is found now, as the page is asked for it.
///
/// # Panics
///
/// Where no tournament called `name` was created, nothing is kept of it, the application's
/// tournaments are not stood up or cannot be read, or the asking could not be sent, as
/// `Accounts::ask_for_the_page` says. Otherwise never in practice: only where `Tournament::address`
/// does, and it says why it does not.
#[when(expr = "the reader signed in to the account for {string} asks for the page of {string}")]
async fn asks_for_the_page_of(world: &mut Accounts, address: String, name: String) {
    let id = world.tournament_named(&name);
    let found = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {name}."));
    world
        .ask_for_the_page(&address, found.address().to_string())
        .await;
}

/// Asks for the page of the tournament at `at`, as the account registered at `address`.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_page` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of the tournament at {string}"
)]
async fn asks_for_the_page_at(world: &mut Accounts, address: String, at: String) {
    world.ask_for_the_page(&address, at).await;
}

/// Checks the tournament answered is the one the scenario created as `name`.
///
/// # Panics
///
/// Where another is answered, no tournament called `name` was created, or where nothing was
/// answered, the page not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is {string}")]
fn the_tournament_answered_is(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(world.the_page_answered().id, id.value());
}

/// Checks the tournament answered is found at `address`.
///
/// # Panics
///
/// Where it is found at another, or where nothing was answered, the page not having been asked for
/// or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_page_answered().address, address);
}

/// Checks the tournament answered is called `name`.
///
/// # Panics
///
/// Where it is called something else, or where nothing was answered, the page not having been asked
/// for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_page_answered().name, name);
}

/// Checks the tournament answered is for the sport `sport`.
///
/// # Panics
///
/// Where it is for another, or where nothing was answered, the page not having been asked for or
/// the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is for the sport {string}")]
fn for_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.the_page_answered().sport, sport);
}

/// Checks the reader is answered as a manager, a scorer or a world ranking officer of the
/// tournament, as `part` says.
///
/// # Panics
///
/// Where they are answered as another, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the reader is answered as a (manager|scorer|world ranking officer) of the tournament$"
)]
fn answered_as_a(world: &mut Accounts, part: String) {
    let expected = match part.as_str() {
        "manager" => PartInTournament::Manager,
        "scorer" => PartInTournament::Scorer,
        _ => PartInTournament::RankingOfficer,
    };
    assert_eq!(world.the_page_answered().part, expected);
}

/// Checks the tournament answered asks its players' world ranking names in the sport `sport`.
///
/// # Panics
///
/// Where it asks them in another sport or does not ask them, or where nothing was answered, the
/// page not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the tournament answered asks its players' world ranking names in the sport {string}"
)]
fn asks_world_ranking_names_in(world: &mut Accounts, sport: String) {
    assert_eq!(
        world.the_page_answered().world_ranking_sport.as_deref(),
        Some(sport.as_str())
    );
}

/// Checks the tournament answered does not ask its players' world ranking names.
///
/// # Panics
///
/// Where it asks them, or where nothing was answered, the page not having been asked for or the
/// asking having been refused.
#[then(expr = "the tournament answered does not ask its players' world ranking names")]
fn does_not_ask_world_ranking_names(world: &mut Accounts) {
    assert_eq!(world.the_page_answered().world_ranking_sport, None);
}

/// Checks whether the tournament answered counts towards the world rankings.
///
/// # Panics
///
/// Where it does not as the step says, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament answered (counts|does not count) towards the world rankings$")]
fn counts_towards_the_world_rankings(world: &mut Accounts, counts: String) {
    assert_eq!(
        world.the_page_answered().counts_towards_world_rankings,
        counts == "counts"
    );
}

/// Checks the tournament answered is usually played to `hoops` hoops.
///
/// # Panics
///
/// Where it is usually played to another number, or where nothing was answered, the page not having
/// been asked for or the asking having been refused.
#[then(expr = "the tournament answered is usually played to {int} hoops")]
fn usually_played_to(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.the_page_answered().usual_maximum_hoops, hoops);
}

/// Checks whether the tournament answered is played by teams.
///
/// # Panics
///
/// Where it is not as the step says, or where nothing was answered, the page not having been asked
/// for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament answered is (not )?played by teams$")]
fn played_by_teams(world: &mut Accounts, not: String) {
    assert_eq!(world.the_page_answered().played_by_teams, not.is_empty());
}

/// Checks whether the reader is answered as able to change the players' world ranking names.
///
/// # Panics
///
/// Where they are not as the step says, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the reader is answered as (able|unable) to change its players' world ranking names$"
)]
fn able_to_change_world_ranking_names(world: &mut Accounts, able: String) {
    assert_eq!(
        world.the_page_answered().may_change_world_ranking_names,
        able == "able"
    );
}

/// Checks whether the reader is answered as able to write to the tournament's managers.
///
/// # Panics
///
/// Where they are not as the step says, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the reader is answered as (able|unable) to write to its managers$")]
fn able_to_write_to_managers(world: &mut Accounts, able: String) {
    assert_eq!(
        world.the_page_answered().may_write_to_managers,
        able == "able"
    );
}

/// Checks whether the reader is answered as able to delete the tournament.
///
/// # Panics
///
/// Where they are not as the step says, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the reader is answered as (able|unable) to delete it$")]
fn able_to_delete(world: &mut Accounts, able: String) {
    assert_eq!(world.the_page_answered().may_delete, able == "able");
}
