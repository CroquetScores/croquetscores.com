//! The steps of asking for a team's page in the admin, over the world of the application's features
//! about accounts and tournaments: askings sent through the mediator the application's tournaments
//! are stood up in, as the browser's address names the page, by the tournament's address and the
//! team's slug after it, and what they answered. Included by the steps of `team_page.feature`.
use croquetscores_application::operations::tournaments::public_pages::team_page::{
    TeamAsPaged, TeamPage,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the page of the team `slug` of the tournament at `address`, as the account
    /// registered at `reader`, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where `reader` is not an email address or no account was registered at it, or no part of the
    /// application has been stood up or the asking panics in the mediator, as `Mediator::query`
    /// says.
    async fn ask_for_the_team_page(&mut self, reader: &str, address: String, slug: String) {
        let account = self.account_id_for(reader);
        let outcome = self
            .mediator()
            .query(TeamPage {
                account: account.value().to_owned(),
                address,
                website: self.website_asked_from(),
                slug,
            })
            .await;
        self.tournaments.team_page = self.answered_or_refused(outcome);
    }

    /// Where the tournament the scenario looks at is found now.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, or the application's
    /// tournaments are not stood up or cannot be read. Otherwise never in practice: only where
    /// `Tournament::address` does, and it says why it does not.
    async fn address_looked_at(&self) -> String {
        self.the_tournament().await.address().to_string()
    }

    /// The slug of the team called `name`, whichever tournament the scenario created it in.
    ///
    /// # Panics
    ///
    /// Where no tournament the scenario created has a team called `name`, or the application's
    /// tournaments are not stood up or cannot be read.
    async fn slug_of(&self, name: &str) -> String {
        self.team_called(name)
            .await
            .unwrap_or_else(|| panic!("No tournament has a team called {name}."))
            .slug()
            .to_string()
    }

    /// The team's page answered.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the page not having been asked for or the asking having been
    /// refused.
    fn team_page_answered(&self) -> &TeamAsPaged {
        self.tournaments
            .team_page
            .as_ref()
            .unwrap_or_else(|| panic!("Asking for the team's page was refused: {:?}", self.failure))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the page of the team `team` of the tournament looked at, as the account registered at
/// `reader`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing is kept of it, no tournament the scenario
/// created has a team called `team`, the application's tournaments are not stood up or cannot be
/// read, or the asking could not be sent, as `Accounts::ask_for_the_team_page` says. Where
/// `address_looked_at` does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of the team {string}"
)]
async fn asks(world: &mut Accounts, reader: String, team: String) {
    let address = world.address_looked_at().await;
    let slug = world.slug_of(&team).await;
    world.ask_for_the_team_page(&reader, address, slug).await;
}

// The team's slug is the one it has in the tournament the scenario made, whatever the address
// leads to, so that the address alone is what is asked about.
/// Asks for the page of the team `team` at the tournament's address `address`, as the account
/// registered at `reader`.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `team`, the application's tournaments
/// are not stood up or cannot be read, or the asking could not be sent, as
/// `Accounts::ask_for_the_team_page` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of the team {string} at {string}"
)]
async fn asks_at(world: &mut Accounts, reader: String, team: String, address: String) {
    let slug = world.slug_of(&team).await;
    world.ask_for_the_team_page(&reader, address, slug).await;
}

/// Asks for the page of a team the tournament looked at does not have, as the account registered at
/// `reader`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing is kept of it, the application's tournaments
/// are not stood up or cannot be read, or the asking could not be sent, as
/// `Accounts::ask_for_the_team_page` says. Where `address_looked_at` does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of a team the tournament does not have"
)]
async fn asks_for_none(world: &mut Accounts, reader: String) {
    let address = world.address_looked_at().await;
    world
        .ask_for_the_team_page(&reader, address, "nobody-here".to_owned())
        .await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks the team page is of the team `name`.
///
/// # Panics
///
/// Where it is of another, no tournament the scenario created has a team called `name`, the
/// application's tournaments are not stood up or cannot be read, or where nothing was answered, the
/// page not having been asked for or the asking having been refused.
#[then(expr = "the team page is of the team {string}")]
async fn of_the_team(world: &mut Accounts, name: String) {
    let team = world
        .team_called(&name)
        .await
        .unwrap_or_else(|| panic!("No tournament has a team called {name}."));
    assert_eq!(world.team_page_answered().id, team.id().to_string());
}

/// Checks the team page is of a team in the tournament `name`.
///
/// # Panics
///
/// Where it is of a team in another, no tournament called `name` was created, or where nothing was
/// answered, the page not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team page is of a team in {string}")]
fn of_a_team_in(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name);
    assert_eq!(world.team_page_answered().tournament, tournament.value());
}

/// Checks the team page is of the team called `name`.
///
/// # Panics
///
/// Where it is of a team called something else, or where nothing was answered, the page not having
/// been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team page is of the team called {string}")]
fn of_the_team_called(world: &mut Accounts, name: String) {
    assert_eq!(world.team_page_answered().name, name);
}

/// Checks the team page is of a team known for short as `short_name`.
///
/// # Panics
///
/// Where the team is known for short as something else, or where nothing was answered, the page not
/// having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team page is of a team known for short as {string}")]
fn known_for_short_as(world: &mut Accounts, short_name: String) {
    assert_eq!(world.team_page_answered().short_name, short_name);
}

/// Checks the team page is of a team flying the flag `flag`.
///
/// # Panics
///
/// Where the team flies another flag or none, or where nothing was answered, the page not having
/// been asked for or the asking having been refused.
#[then(expr = "the team page is of a team flying the flag {string}")]
fn flying_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(world.team_page_answered().flag, Some(flag));
}

/// Checks the team page is of a team flying no flag.
///
/// # Panics
///
/// Where the team flies a flag, or where nothing was answered, the page not having been asked for
/// or the asking having been refused.
#[then(expr = "the team page is of a team flying no flag")]
fn flying_no_flag(world: &mut Accounts) {
    assert_eq!(world.team_page_answered().flag, None);
}

/// Checks the team page is of the team found at `slug`.
///
/// # Panics
///
/// Where the team is found at another, or where nothing was answered, the page not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team page is of the team found at {string}")]
fn found_at(world: &mut Accounts, slug: String) {
    assert_eq!(world.team_page_answered().slug, slug);
}

/// Checks the team page is of a team whose tournament is found at `address`.
///
/// # Panics
///
/// Where its tournament is found at another, or where nothing was answered, the page not having
/// been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team page is of a team whose tournament is found at {string}")]
fn tournament_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.team_page_answered().tournament_address, address);
}

/// Checks the team page asks for world ranking names in the sport `sport`.
///
/// # Panics
///
/// Where it asks for them in another sport or for none, or where nothing was answered, the page not
/// having been asked for or the asking having been refused.
#[then(expr = "the team page asks for world ranking names in the sport {string}")]
fn asks_for_world_ranking_names(world: &mut Accounts, sport: String) {
    assert_eq!(world.team_page_answered().world_ranking_sport, Some(sport));
}

/// Checks the team page asks for no world ranking names.
///
/// # Panics
///
/// Where it asks for some, or where nothing was answered, the page not having been asked for or the
/// asking having been refused.
#[then(expr = "the team page asks for no world ranking names")]
fn asks_for_no_world_ranking_names(world: &mut Accounts) {
    assert_eq!(world.team_page_answered().world_ranking_sport, None);
}

/// Checks the team page says the reader manages the tournament.
///
/// # Panics
///
/// Where it says they do not, or where nothing was answered, the page not having been asked for or
/// the asking having been refused.
#[then(expr = "the team page says the reader manages the tournament")]
fn says_the_reader_manages(world: &mut Accounts) {
    assert!(world.team_page_answered().manages);
}

/// Checks the team page says the reader does not manage the tournament.
///
/// # Panics
///
/// Where it says they do, or where nothing was answered, the page not having been asked for or the
/// asking having been refused.
#[then(expr = "the team page says the reader does not manage the tournament")]
fn says_the_reader_does_not_manage(world: &mut Accounts) {
    assert!(!world.team_page_answered().manages);
}
