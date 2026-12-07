// The steps of showing a competition's page in the admin, over the world of the application's
// features about accounts and tournaments: pages asked for through the mediator the application's
// tournaments are stood up in, as the address in the reader's browser names them, and what they
// answered. Included by the steps of showing a competition's page.
use croquetscores_application::operations::tournaments::competition_page::{
    CompetitionAsPaged, CompetitionPage, PagedKind, ReadersPart,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_the_page(&mut self, account: String, address: String, slug: String) {
        let outcome = self
            .mediator()
            .query(CompetitionPage {
                account,
                address,
                slug,
            })
            .await;
        self.tournaments.competition_paged = self.answered_or_refused(outcome);
    }

    // Where the tournament looked at is found now, as the reader's browser names it.
    async fn address_now(&self) -> String {
        self.the_tournament().await.address().to_string()
    }

    // The slug of the tournament looked at's competition called `name`, archived or not.
    async fn slug_of(&self, name: &str) -> String {
        self.the_tournament()
            .await
            .competitions()
            .into_iter()
            .find(|each| each.reference.name().as_str() == name)
            .map(|each| each.reference.slug().to_string())
            .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
    }

    // The page answered, once it was not refused: a step reading it from a refused request would
    // say something of a page nobody was shown.
    fn the_page(&self) -> &CompetitionAsPaged {
        self.tournaments
            .competition_paged
            .as_ref()
            .unwrap_or_else(|| panic!("The page was refused: {:?}", self.failure))
    }
}

#[when(expr = "the reader signed in to the account for {string} asks for the page of {string}")]
async fn asks(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let at = world.address_now().await;
    let slug = world.slug_of(&name).await;
    world.ask_for_the_page(account, at, slug).await;
}

#[when(expr = "the reader signed in to that account asks for the page of {string}")]
async fn asks_held(world: &mut Accounts, name: String) {
    let account = world.account_held();
    let at = world.address_now().await;
    let slug = world.slug_of(&name).await;
    world.ask_for_the_page(account, at, slug).await;
}

// The tournament by an address the scenario says, which it may have been found at before, or
// never.
#[when(
    expr = "the reader signed in to the account for {string} asks for the page of {string} at {string}"
)]
async fn asks_at(world: &mut Accounts, address: String, name: String, at: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let slug = world.slug_of(&name).await;
    world.ask_for_the_page(account, at, slug).await;
}

#[when(
    expr = "the reader signed in to the account for {string} asks for the page at the slug {string}"
)]
async fn asks_at_slug(world: &mut Accounts, address: String, slug: String) {
    let account = world.account_id_for(&address).value().to_owned();
    let at = world.address_now().await;
    world.ask_for_the_page(account, at, slug).await;
}

#[then(expr = "the competition's page is of the competition {string}")]
async fn of_the_competition(world: &mut Accounts, name: String) {
    let id = world
        .the_tournament()
        .await
        .competitions()
        .into_iter()
        .find(|each| each.reference.name().as_str() == name)
        .map(|each| each.reference.id().to_string())
        .unwrap_or_else(|| panic!("The tournament has no competition called {name}."));
    assert_eq!(world.the_page().id, id);
}

#[then(expr = "the competition's page is of a competition of the tournament {string}")]
fn of_the_tournament(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(world.the_page().tournament, id.to_string());
}

#[then(expr = "the competition's page is of a competition called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_page().name, name);
}

#[then(expr = "the competition's page is of a competition found at the slug {string}")]
fn at_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_page().slug, slug);
}

#[then(expr = "the competition's page is of a competition of the tournament found at {string}")]
fn of_the_tournament_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_page().tournament_address, address);
}

// Said as the features say a kind, "a Swiss" among them.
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

#[then(
    regex = r"^the competition's page (does not offer|offers) to set the competition's players$"
)]
fn offers_to_set_players(world: &mut Accounts, offers: String) {
    assert_eq!(world.the_page().can_set_players, offers == "offers");
}

#[then(regex = r"^the competition's page is shown to a (manager|scorer)$")]
fn shown_to(world: &mut Accounts, part: String) {
    let expected = if part == "manager" {
        ReadersPart::Manager
    } else {
        ReadersPart::Scorer
    };
    assert_eq!(world.the_page().part, expected);
}

#[then(regex = r"^the competition's page is of a competition with (no )?games$")]
fn with_games(world: &mut Accounts, no: String) {
    assert_eq!(world.the_page().has_games, no.is_empty());
}

#[then(expr = "the competition's page is of a competition of the world ranking sport {string}")]
fn of_the_world_ranking_sport(world: &mut Accounts, code: String) {
    assert_eq!(world.the_page().world_ranking_sport, Some(code));
}

#[then(expr = "the competition's page is of a competition of no world ranking sport")]
fn of_no_world_ranking_sport(world: &mut Accounts) {
    assert_eq!(world.the_page().world_ranking_sport, None);
}

#[then(expr = "the competition's page is of a competition usually played to {int} hoops")]
fn usually_played_to(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.the_page().usual_maximum_hoops, hoops);
}

#[then(regex = r"^the competition's page is of a competition (not )?played as Advantage$")]
fn played_as_advantage(world: &mut Accounts, not: String) {
    assert_eq!(world.the_page().advantage, not.is_empty());
}
