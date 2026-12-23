//! The steps of asking for a tournament to change, over the world of the application's features
//! about tournaments: askings sent through the mediator the application's tournaments are stood up
//! in, about the tournament found at the address the scenario names or by its id, and what they
//! answered.
//! Included by the steps of asking for a tournament to change.
use croquetscores_application::operations::tournaments::itself::tournament_to_change::{
    ChangingTournament, TournamentToChange, TournamentToChangeById,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the tournament at `address` to change, as the account written as `account`, and
    /// keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_a_tournament_to_change(&mut self, account: String, address: String) {
        let outcome = self
            .mediator()
            .query(TournamentToChange {
                account,
                address,
                website: self.website_asked_from(),
            })
            .await;
        self.tournaments.to_change = self.answered_or_refused(outcome);
    }

    /// Asks for the tournament with the id written as `tournament` to change, as the account
    /// written as `account`, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// As `Accounts::ask_for_a_tournament_to_change` says.
    async fn ask_for_a_tournament_to_change_by_id(&mut self, account: String, tournament: String) {
        let outcome = self
            .mediator()
            .query(TournamentToChangeById {
                account,
                tournament,
            })
            .await;
        self.tournaments.to_change = self.answered_or_refused(outcome);
    }

    /// The tournament answered to change.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the tournament not having been asked for or the asking having
    /// been refused.
    fn the_tournament_to_change(&self) -> &ChangingTournament {
        self.tournaments
            .to_change
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }
}

/// Asks for the tournament at `at` to change, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the asking could
/// not be sent, as `Accounts::ask_for_a_tournament_to_change` says.
#[when(
    expr = "the reader signed in to the account for {string} asks to change the tournament at {string}"
)]
async fn asks(world: &mut Accounts, address: String, at: String) {
    let account = world.account_id_for(&address).value().to_owned();
    world.ask_for_a_tournament_to_change(account, at).await;
}

/// Asks for the tournament at `at` to change, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the asking could not be sent, as
/// `Accounts::ask_for_a_tournament_to_change` says.
#[when(expr = "the reader signed in to that account asks to change the tournament at {string}")]
async fn that_account_asks(world: &mut Accounts, at: String) {
    let account = world.account_held();
    world.ask_for_a_tournament_to_change(account, at).await;
}

/// Asks for the tournament the scenario created as `name` to change by its id, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament
/// called `name` was created, or the asking could not be sent.
#[when(
    expr = "the reader signed in to the account for {string} asks to change the tournament {string} by its id"
)]
async fn asks_by_its_id(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let tournament = world.tournament_named(&name).value().to_owned();
    world
        .ask_for_a_tournament_to_change_by_id(account, tournament)
        .await;
}

/// Asks for a tournament there is not to change by an id no tournament has, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the asking
/// could not be sent.
#[when(
    expr = "the reader signed in to the account for {string} asks to change a tournament there is not by its id"
)]
async fn asks_for_none_by_its_id(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let nobody = TournamentId::mint().value().to_owned();
    world
        .ask_for_a_tournament_to_change_by_id(account, nobody)
        .await;
}

/// Asks for the tournament with the id written as `written`, which may be no tournament's id at
/// all, to change, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the asking
/// could not be sent.
#[when(
    expr = "the reader signed in to the account for {string} asks to change the tournament with the id {string}"
)]
async fn asks_with_the_id(world: &mut Accounts, address: String, written: String) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_a_tournament_to_change_by_id(account, written)
        .await;
}

/// Checks the tournament to change is the one the scenario created as `name`.
///
/// # Panics
///
/// Where another is answered, no tournament called `name` was created, or where nothing was
/// answered, the tournament not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is {string}")]
fn is(world: &mut Accounts, name: String) {
    assert_eq!(
        world.the_tournament_to_change().id,
        world.tournament_named(&name).value()
    );
}

/// Checks the tournament to change is found at `address`.
///
/// # Panics
///
/// Where it is found at another, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is found at {string}")]
fn is_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_tournament_to_change().address, address);
}

/// Checks the tournament to change is kept as starting at the moment `moment`.
///
/// # Panics
///
/// Where it is kept as starting at another, or where nothing was answered, the tournament not
/// having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is kept as starting at {string}")]
fn is_kept_as_starting_at(world: &mut Accounts, moment: String) {
    assert_eq!(world.the_tournament_to_change().starts_at, moment);
}

/// Checks the tournament to change is kept as finishing at the moment `moment`.
///
/// # Panics
///
/// Where it is kept as finishing at another, or where nothing was answered, the tournament not
/// having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is kept as finishing at {string}")]
fn is_kept_as_finishing_at(world: &mut Accounts, moment: String) {
    assert_eq!(world.the_tournament_to_change().finishes_at, moment);
}

/// Checks the tournament to change is called `name`.
///
/// # Panics
///
/// Where it is called something else, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is called {string}")]
fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament_to_change().name, name);
}

/// Checks the tournament to change starts on `day`.
///
/// # Panics
///
/// Where it starts on another day, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change starts on {string}")]
fn starts_on(world: &mut Accounts, day: String) {
    assert_eq!(world.the_tournament_to_change().starts, day);
}

/// Checks the tournament to change finishes on `day`.
///
/// # Panics
///
/// Where it finishes on another day, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change finishes on {string}")]
fn finishes_on(world: &mut Accounts, day: String) {
    assert_eq!(world.the_tournament_to_change().finishes, day);
}

/// Checks the tournament to change is played in the format `format`.
///
/// # Panics
///
/// Where it is played in another, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is played in the format {string}")]
fn is_played_in_the_format(world: &mut Accounts, format: String) {
    assert_eq!(world.the_tournament_to_change().format, format);
}

/// Checks whether a test of the tournament to change may be put in a group.
///
/// # Panics
///
/// Where it is not as the step says, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^a test of the tournament to change may (not )?be put in a group$")]
fn may_be_put_in_a_group(world: &mut Accounts, not: String) {
    assert_eq!(world.the_tournament_to_change().has_groups, not.is_empty());
}

/// Checks the tournament to change is played in the sport `sport`.
///
/// # Panics
///
/// Where it is played in another, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is played in the sport {string}")]
fn is_played_in_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.the_tournament_to_change().sport, sport);
}

/// Checks the tournament to change is played in the country `country`.
///
/// # Panics
///
/// Where it is played in another, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is played in the country {string}")]
fn is_played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.the_tournament_to_change().country, country);
}

/// Checks the tournament to change is played in the region `region`.
///
/// # Panics
///
/// Where it is played in another or in none, or where nothing was answered, the tournament not
/// having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change is played in the region {string}")]
fn is_played_in_the_region(world: &mut Accounts, region: String) {
    assert_eq!(
        world.the_tournament_to_change().region.as_deref(),
        Some(region.as_str())
    );
}

/// Checks the tournament to change is played in no region.
///
/// # Panics
///
/// Where it is played in one, or where nothing was answered, the tournament not having been asked
/// for or the asking having been refused.
#[then(expr = "the tournament to change is played in no region")]
fn is_played_in_no_region(world: &mut Accounts) {
    assert_eq!(world.the_tournament_to_change().region, None);
}

/// Checks the tournament to change has the subtitle `subtitle`.
///
/// # Panics
///
/// Where it has another or none, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament to change has the subtitle {string}")]
fn has_the_subtitle(world: &mut Accounts, subtitle: String) {
    assert_eq!(
        world.the_tournament_to_change().subtitle.as_deref(),
        Some(subtitle.as_str())
    );
}

/// Checks the tournament to change has no subtitle.
///
/// # Panics
///
/// Where it has one, or where nothing was answered, the tournament not having been asked for or the
/// asking having been refused.
#[then(expr = "the tournament to change has no subtitle")]
fn has_no_subtitle(world: &mut Accounts) {
    assert_eq!(world.the_tournament_to_change().subtitle, None);
}

/// Checks the tournament to change draws a level test.
///
/// # Panics
///
/// Where it draws none, or where nothing was answered, the tournament not having been asked for or
/// the asking having been refused.
#[then(expr = "the tournament to change draws a level test")]
fn draws_a_level_test(world: &mut Accounts) {
    assert!(world.the_tournament_to_change().level_tests_drawn);
}

/// Checks the tournament to change draws no level test.
///
/// # Panics
///
/// Where it draws one, or where nothing was answered, the tournament not having been asked for or
/// the asking having been refused.
#[then(expr = "the tournament to change draws no level test")]
fn draws_no_level_test(world: &mut Accounts) {
    assert!(!world.the_tournament_to_change().level_tests_drawn);
}

/// Checks whether the tournament to change is national, or international.
///
/// # Panics
///
/// Where it is not as the step says, or where nothing was answered, the tournament not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament to change is (not )?(national|international)$")]
fn is_national_or_international(world: &mut Accounts, not: String, kind: String) {
    let tournament = world.the_tournament_to_change();
    let is = if kind == "national" {
        tournament.national
    } else {
        tournament.international
    };
    assert_eq!(is, not.is_empty());
}
