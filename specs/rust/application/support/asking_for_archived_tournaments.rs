// The steps of asking for the archived tournaments for an app, over the world of the application's
// features about accounts and tournaments: askings sent through the mediator the application's
// tournaments are stood up in, with nobody signed in, and the tournaments the page answered, found
// by the names the scenario gave them. What the page says besides its tournaments is said in the
// words of a year's tournaments for an app (support/listing_tournaments_for_apps.rs), which read
// the page of a year's, so what this page says of itself is put there as well. Included by the
// steps of asking for the archived tournaments.
use croquetscores_application::operations::tournaments::tournaments_archived::{
    TournamentArchived, TournamentsArchived,
};
use croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsPage;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    async fn ask_for_the_archived_tournaments(&mut self, website: &str, page: f64) {
        let outcome = self
            .mediator()
            .query(TournamentsArchived {
                website: website.to_owned(),
                archived_since: self.tournaments.archived_since_asked,
                page,
                // A page of 100 where the scenario says nothing, as the feature says, and not the
                // handler's most: the feature is what the scenarios are held to.
                page_size: self.tournaments.page_size_asked.unwrap_or(100.0),
            })
            .await;
        let answered = self.answered_or_refused(outcome);
        // The page of a year's holds no tournaments here: those on this page are only ever read
        // from `archived_answered`.
        self.tournaments.page_for_apps = answered.as_ref().map(|page| TournamentsForAppsPage {
            tournaments: Vec::new(),
            total: page.total,
            page: page.page,
            page_size: page.page_size,
            next: page.next,
            changed_at: page.changed_at,
        });
        self.tournaments.archived_answered = answered.map(|page| page.tournaments);
    }

    fn the_archived_answered(&self) -> &[TournamentArchived] {
        self.tournaments
            .archived_answered
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    fn the_archived_called(&self, name: &str) -> Vec<&TournamentArchived> {
        let id = self.tournament_named(name);
        self.the_archived_answered()
            .iter()
            .filter(|each| each.tournament_id == id.value())
            .collect()
    }
}

#[given(expr = "only the tournaments archived since {string} are to be asked for")]
fn archived_since(world: &mut Accounts, written: String) {
    world.tournaments.archived_since_asked = Some(moment(&written));
}

// Any number is a size for this step, so that one that cannot be asked for can be asked for and
// refused.
#[given(regex = r"^pages of (-?[\d.]+) archived tournaments? are to be asked for$")]
fn pages_of(world: &mut Accounts, size: f64) {
    world.tournaments.page_size_asked = Some(size);
}

#[when(expr = "the archived tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world
        .ask_for_the_archived_tournaments("croquetscores.com", 1.0)
        .await;
}

#[when(expr = "the archived tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_archived_tournaments(&website, 1.0).await;
}

// Any number is a page for this step, so that one that cannot be asked for can be asked for and
// refused.
#[when(expr = "page {float} of the archived tournaments is asked for")]
async fn page_asked_for(world: &mut Accounts, page: f64) {
    world
        .ask_for_the_archived_tournaments("croquetscores.com", page)
        .await;
}

#[then(expr = "{string} is answered as archived")]
fn answered(world: &mut Accounts, name: String) {
    assert_eq!(world.the_archived_called(&name).len(), 1);
}

#[then(expr = "{string} is not answered as archived")]
fn not_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.the_archived_called(&name).len(), 0);
}

#[then(expr = "{string} is answered as archived at {string}")]
fn archived_at(world: &mut Accounts, name: String, written: String) {
    let called = world.the_archived_called(&name);
    assert_eq!(called.len(), 1, "{name} is not answered.");
    assert_eq!(called[0].archived_at, moment(&written));
}

#[then(regex = r#"^the (first|second) archived tournament answered is "(.*)"$"#)]
fn in_place(world: &mut Accounts, which: String, name: String) {
    let place = usize::from(which != "first");
    let id = world.tournament_named(&name);
    assert_eq!(
        world
            .the_archived_answered()
            .get(place)
            .map(|each| each.tournament_id.as_str()),
        Some(id.value())
    );
}

#[then(regex = r"^(\d+) archived tournaments? (?:is|are) answered$")]
fn how_many(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_archived_answered().len(), count);
}
