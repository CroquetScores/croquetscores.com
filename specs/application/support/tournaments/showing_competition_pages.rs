//! The steps of showing a competition's page in the admin, over the world of the application's
//! features about accounts and tournaments: pages asked for through the mediator the application's
//! tournaments are stood up in, as the address in the reader's browser names them, and what they
//! answered. Included by the steps of showing a competition's page.
use croquetscores_application::operations::tournaments::public_pages::competition_page::{
    CompetitionAsPaged, CompetitionPage, PagedKind, ReadersPart,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the page of the competition at `slug` of the tournament at `address`, as the
    /// account written as `account`, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or a behaviour or the handler panics on
    /// the query, as `Mediator::query` says.
    async fn ask_for_the_competition_page(
        &mut self,
        account: String,
        address: String,
        slug: String,
    ) {
        let outcome = self
            .mediator()
            .query(CompetitionPage {
                account,
                address,
                website: self.website_asked_from(),
                slug,
            })
            .await;
        self.tournaments.competition_paged = self.answered_or_refused(outcome);
    }

    /// Where the tournament looked at is found now, as the reader's browser names it.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of
    /// the tournament. Otherwise never in practice: only where `Tournament::address` does, and it
    /// says why it does not.
    async fn address_now(&self) -> String {
        self.the_tournament().await.address().to_string()
    }

    /// The slug of the tournament looked at's competition called `name`, archived or not.
    ///
    /// # Panics
    ///
    /// Where the tournament has no competition called `name`; or where the scenario looks at no
    /// tournament, nothing keeps tournaments, or nothing is kept of the tournament.
    async fn competition_slug_of(&self, name: &str) -> String {
        self.the_tournament()
            .await
            .competitions()
            .into_iter()
            .find(|each| each.reference.name().as_str() == name)
            .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
            .reference
            .slug()
            .to_string()
    }

    /// The page answered, once it was not refused: a step reading it from a refused request would
    /// say something of a page nobody was shown.
    ///
    /// # Panics
    ///
    /// Where the page was refused, or none was asked for.
    fn the_page(&self) -> &CompetitionAsPaged {
        self.tournaments
            .competition_paged
            .as_ref()
            .unwrap_or_else(|| panic!("The page was refused: {:?}", self.failure))
    }
}

/// Asks for the page of the competition `name`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament
/// looked at has no competition called `name` or cannot be read back, as `competition_slug_of` says; or where
/// the page cannot be asked for, as `ask_for_the_competition_page` says. Where `address_now` does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of the competition {string}"
)]
async fn asks(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let at = world.address_now().await;
    let slug = world.competition_slug_of(&name).await;
    world.ask_for_the_competition_page(account, at, slug).await;
}

/// Asks for the page of the competition `name`, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the tournament looked at has no competition called
/// `name` or cannot be read back, as `competition_slug_of` says; or where the page cannot be asked for, as
/// `ask_for_the_competition_page` says. Where `address_now` does, as it says.
#[when(expr = "the reader signed in to that account asks for the page of {string}")]
async fn asks_held(world: &mut Accounts, name: String) {
    let account = world.account_held();
    let at = world.address_now().await;
    let slug = world.competition_slug_of(&name).await;
    world.ask_for_the_competition_page(account, at, slug).await;
}

// The tournament by an address the scenario says, which it may have been found at before, or
// never.
/// Asks for the page of the competition `name` at the tournament's address `at`, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the tournament
/// looked at has no competition called `name` or cannot be read back, as `competition_slug_of` says; or where
/// the page cannot be asked for, as `ask_for_the_competition_page` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of {string} at {string}"
)]
async fn asks_at(world: &mut Accounts, address: String, name: String, at: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let slug = world.competition_slug_of(&name).await;
    world.ask_for_the_competition_page(account, at, slug).await;
}

/// Asks for the page at `slug` of the tournament looked at, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// looks at no tournament, nothing keeps tournaments, or nothing is kept of the tournament; or
/// where the page cannot be asked for, as `ask_for_the_competition_page` says. Where `address_now` does, as it
/// says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page at the slug {string}"
)]
async fn asks_at_slug(world: &mut Accounts, address: String, slug: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let at = world.address_now().await;
    world.ask_for_the_competition_page(account, at, slug).await;
}

/// Checks the page answered is of the competition `name` of the tournament looked at.
///
/// # Panics
///
/// Where it is of another, the tournament has no competition called `name`, or the page was
/// refused, or none was asked for; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament.
#[then(expr = "the competition's page is of the competition {string}")]
async fn of_the_competition(world: &mut Accounts, name: String) {
    let id = world
        .the_tournament()
        .await
        .competitions()
        .into_iter()
        .find(|each| each.reference.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
        .reference
        .id()
        .to_string();
    assert_eq!(world.the_page().id, id);
}

/// Checks the page answered is of a competition of the tournament `name`.
///
/// # Panics
///
/// Where it is of another tournament's, no tournament called `name` was created, or the page was
/// refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's page is of a competition of the tournament {string}")]
fn of_the_tournament(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(world.the_page().tournament, id.to_string());
}

/// Checks what the competition of the page answered is called.
///
/// # Panics
///
/// Where it is called something else, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's page is of a competition called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_page().name, name);
}

/// Checks the slug the competition of the page answered is found at.
///
/// # Panics
///
/// Where it is found at another, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's page is of a competition found at the slug {string}")]
fn at_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_page().slug, slug);
}

/// Checks where the tournament of the competition of the page answered is found.
///
/// # Panics
///
/// Where it is found at another address, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's page is of a competition of the tournament found at {string}")]
fn of_the_tournament_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_page().tournament_address, address);
}

// Said as the features say a kind, "a Swiss" among them.
/// Checks the kind of competition the page answered is of.
///
/// # Panics
///
/// Where it is of another kind, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competition's page is of a (block|knockout|Swiss|test)$")]
fn of_a_kind(world: &mut Accounts, kind: String) {
    let expected = match kind.as_str() {
        "block" => PagedKind::Block,
        "knockout" => PagedKind::Knockout,
        "Swiss" => PagedKind::Swiss,
        _ => PagedKind::Test,
    };
    assert_eq!(world.the_page().kind, expected);
}

/// Checks whether the page answered offers to set the competition's players.
///
/// # Panics
///
/// Where it does not as the step says, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the competition's page (does not offer|offers) to set the competition's players$"
)]
fn offers_to_set_players(world: &mut Accounts, offers: String) {
    assert_eq!(world.the_page().can_set_players, offers == "offers");
}

/// Checks the part in the tournament the page answered is shown to.
///
/// # Panics
///
/// Where it is shown to another, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competition's page is shown to a (manager|scorer)$")]
fn shown_to(world: &mut Accounts, part: String) {
    let expected = if part == "manager" {
        ReadersPart::Manager
    } else {
        ReadersPart::Scorer
    };
    assert_eq!(world.the_page().part, expected);
}

/// Checks whether the competition of the page answered has games.
///
/// # Panics
///
/// Where it is not as the step says, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competition's page is of a competition with (no )?games$")]
fn with_games(world: &mut Accounts, no: String) {
    assert_eq!(world.the_page().has_games, no.is_empty());
}

/// Checks the world ranking sport of the competition of the page answered.
///
/// # Panics
///
/// Where it is of another, or of none, or the page was refused, or none was asked for.
#[then(expr = "the competition's page is of a competition of the world ranking sport {string}")]
fn of_the_world_ranking_sport(world: &mut Accounts, code: String) {
    assert_eq!(world.the_page().world_ranking_sport, Some(code));
}

/// Checks the competition of the page answered is of no world ranking sport.
///
/// # Panics
///
/// Where it is of one, or the page was refused, or none was asked for.
#[then(expr = "the competition's page is of a competition of no world ranking sport")]
fn of_no_world_ranking_sport(world: &mut Accounts) {
    assert_eq!(world.the_page().world_ranking_sport, None);
}

/// Checks how many hoops the competition of the page answered is usually played to.
///
/// # Panics
///
/// Where it is usually played to another number, or the page was refused, or none was asked for.
#[then(expr = "the competition's page is of a competition usually played to {int} hoops")]
fn usually_played_to(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.the_page().usual_maximum_hoops, hoops);
}

/// Checks whether the competition of the page answered is played as Advantage.
///
/// # Panics
///
/// Where it is not as the step says, or the page was refused, or none was asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competition's page is of a competition (not )?played as Advantage$")]
fn played_as_advantage(world: &mut Accounts, not: String) {
    assert_eq!(world.the_page().advantage, not.is_empty());
}
