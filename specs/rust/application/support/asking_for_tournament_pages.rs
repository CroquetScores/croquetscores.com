// The steps of asking for a tournament's page, as those who run it read it, over the world of the
// application's features about accounts and tournaments: askings through the mediator the
// application's tournaments are stood up in, of a tournament found where the scenario says or where
// the tournament it names is found now, and what they answered. Included by the steps of asking for
// a tournament's page.
use croquetscores_application::operations::tournaments::tournament_page::{
    PartInTournament, TournamentAsPaged, TournamentPage,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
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

    // The page answered, once it was not refused: a step reading it from a refused request would say
    // the reader may do nothing when the truth is that nobody was told.
    fn the_page_answered(&self) -> &TournamentAsPaged {
        self.tournaments
            .page_asked_for
            .as_ref()
            .unwrap_or_else(|| panic!("Asking was refused: {:?}", self.failure))
    }
}

// Where the tournament called `name` is found now, as the page is asked for it.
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

#[when(
    expr = "the reader signed in to the account for {string} asks for the page of the tournament at {string}"
)]
async fn asks_for_the_page_at(world: &mut Accounts, address: String, at: String) {
    world.ask_for_the_page(&address, at).await;
}

#[then(expr = "the tournament answered is {string}")]
fn the_tournament_answered_is(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(world.the_page_answered().id, id.value());
}

#[then(expr = "the tournament answered is found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_page_answered().address, address);
}

#[then(expr = "the tournament answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_page_answered().name, name);
}

#[then(expr = "the tournament answered is for the sport {string}")]
fn for_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.the_page_answered().sport, sport);
}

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

#[then(
    expr = "the tournament answered asks its players' world ranking names in the sport {string}"
)]
fn asks_world_ranking_names_in(world: &mut Accounts, sport: String) {
    assert_eq!(
        world.the_page_answered().world_ranking_sport.as_deref(),
        Some(sport.as_str())
    );
}

#[then(expr = "the tournament answered does not ask its players' world ranking names")]
fn does_not_ask_world_ranking_names(world: &mut Accounts) {
    assert_eq!(world.the_page_answered().world_ranking_sport, None);
}

#[then(regex = r"^the tournament answered (counts|does not count) towards the world rankings$")]
fn counts_towards_the_world_rankings(world: &mut Accounts, counts: String) {
    assert_eq!(
        world.the_page_answered().counts_towards_world_rankings,
        counts == "counts"
    );
}

#[then(expr = "the tournament answered is usually played to {int} hoops")]
fn usually_played_to(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.the_page_answered().usual_maximum_hoops, hoops);
}

#[then(regex = r"^the tournament answered is (not )?played by teams$")]
fn played_by_teams(world: &mut Accounts, not: String) {
    assert_eq!(world.the_page_answered().played_by_teams, not.is_empty());
}

#[then(
    regex = r"^the reader is answered as (able|unable) to change its players' world ranking names$"
)]
fn able_to_change_world_ranking_names(world: &mut Accounts, able: String) {
    assert_eq!(
        world.the_page_answered().may_change_world_ranking_names,
        able == "able"
    );
}

#[then(regex = r"^the reader is answered as (able|unable) to write to its managers$")]
fn able_to_write_to_managers(world: &mut Accounts, able: String) {
    assert_eq!(
        world.the_page_answered().may_write_to_managers,
        able == "able"
    );
}

#[then(regex = r"^the reader is answered as (able|unable) to delete it$")]
fn able_to_delete(world: &mut Accounts, able: String) {
    assert_eq!(world.the_page_answered().may_delete, able == "able");
}
