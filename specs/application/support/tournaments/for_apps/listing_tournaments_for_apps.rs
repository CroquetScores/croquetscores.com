//! The steps of asking for a year's tournaments for an app, over the world of the application's
//! features about accounts and tournaments: askings sent through the mediator the application's
//! tournaments are stood up in, with nobody signed in, narrowed to the sport of the filter the
//! scenario chose, since that is the one thing of it an app can narrow by, and what the page
//! answered besides its tournaments. The tournaments on the page are said in the words every list
//! of a website's tournaments shares
//! (`support/tournaments/websites/listing_tournaments_of_website.rs`). The tournaments that changed
//! year are asked in the same terms, so what the scenario says of the moment and the size of a page
//! is said here for both (`support/tournaments/itself/listing_tournaments_changed_year.rs`). What a
//! page says besides its tournaments is said here for those and for the archived as well
//! (`support/tournaments/itself/asking_for_archived_tournaments.rs`). Included by the steps of
//! asking for any of them.
use croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::{
    TournamentsForApps, TournamentsForAppsPage,
};
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentChanged;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Asks for page `page` of the tournaments for apps on `website` in `year`, and keeps what was
    /// answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_tournaments_for_apps(&mut self, website: &str, year: f64, page: f64) {
        let outcome = self
            .mediator()
            .query(TournamentsForApps {
                website: website.to_owned(),
                year,
                sport: self.tournaments.filter_chosen.sport.clone(),
                changed_since: self.tournaments.changed_since_asked,
                page,
                // A page of 100 where the scenario says nothing, as the feature says, and not the
                // handler's most: the feature is what the scenarios are held to.
                page_size: self.tournaments.page_size_asked.unwrap_or(100.0),
            })
            .await;
        let answered = self.answered_or_refused(outcome);
        self.tournaments.listed_of_website = answered.as_ref().map(|page| {
            page.tournaments
                .iter()
                .map(|changed| changed.tournament.clone())
                .collect()
        });
        self.tournaments.page_for_apps = answered;
        self.tournaments.page_changed_year = None;
        self.tournaments.page_archived = None;
    }

    /// The page the last asking for a year's tournaments for apps answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_year_for_apps(&self) -> &TournamentsForAppsPage {
        self.tournaments
            .page_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    /// What the last page answered says besides its tournaments, of whichever list was asked for.
    ///
    /// # Panics
    ///
    /// Where nothing was answered: nothing has been asked yet, or the last asking was refused.
    fn the_page_for_apps(&self) -> TournamentsForAppsPage<()> {
        fn said<T>(page: &TournamentsForAppsPage<T>) -> TournamentsForAppsPage<()> {
            TournamentsForAppsPage {
                tournaments: vec![(); page.tournaments.len()],
                total: page.total,
                page: page.page,
                page_size: page.page_size,
                next: page.next,
                changed_at: page.changed_at,
            }
        }
        if let Some(page) = &self.tournaments.page_changed_year {
            return said(page);
        }
        if let Some(page) = &self.tournaments.page_archived {
            return said(page);
        }
        said(self.the_year_for_apps())
    }

    /// The tournament called `name` on the page the last asking answered.
    ///
    /// # Panics
    ///
    /// Where `name` is not answered, or nothing was answered.
    fn the_listed_tournament_for_apps(&self, name: &str) -> &TournamentChanged {
        let page = self.the_year_for_apps();
        page.tournaments
            .iter()
            .find(|changed| changed.tournament.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered: {page:?}"))
    }
}

/// Notes the moment only the tournaments changed since are to be asked for.
///
/// # Panics
///
/// Where `written` cannot be read as a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "only the tournaments changed since {string} are to be asked for")]
fn changed_since(world: &mut Accounts, written: String) {
    world.tournaments.changed_since_asked = Some(moment(&written));
}

// Any number is a size for this step, so that one that cannot be asked for can be asked for and
// refused.
#[given(regex = r"^pages of (-?[\d.]+) tournaments? are to be asked for$")]
fn pages_of(world: &mut Accounts, size: f64) {
    world.tournaments.page_size_asked = Some(size);
}

// Any number is a year for these steps, and a page, so that one that cannot be asked for can be
// asked for and refused.
/// Asks for the first page of the tournaments for apps on `croquetscores.com` in `year`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments for apps in {float} are asked for")]
async fn asked_for(world: &mut Accounts, year: f64) {
    world
        .ask_for_the_tournaments_for_apps("croquetscores.com", year, 1.0)
        .await;
}

/// Asks for the first page of the tournaments for apps on `website` in `year`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments for apps on {string} in {float} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, year: f64) {
    world
        .ask_for_the_tournaments_for_apps(&website, year, 1.0)
        .await;
}

/// Asks for page `page` of the tournaments for apps on `croquetscores.com` in `year`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "page {float} of the tournaments for apps in {float} is asked for")]
async fn page_asked_for(world: &mut Accounts, page: f64, year: f64) {
    world
        .ask_for_the_tournaments_for_apps("croquetscores.com", year, page)
        .await;
}

/// Checks the moment `name` is answered as last changed at.
///
/// # Panics
///
/// Where it is answered as another moment, `name` is not answered, nothing was answered, or
/// `written` cannot be read as a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is answered as last changed at {string}")]
fn last_changed_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_listed_tournament_for_apps(&name).changed_at,
        moment(&written)
    );
}

/// Checks the total the page answered says.
///
/// # Panics
///
/// Where it says another, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the total answered is {int}")]
fn the_total(world: &mut Accounts, total: usize) {
    assert_eq!(world.the_page_for_apps().total, total);
}

/// Checks the page answered says which page it is.
///
/// # Panics
///
/// Where it says another, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the page answered is {int}")]
fn the_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_page_for_apps().page, page);
}

/// Checks the size of a page the page answered says.
///
/// # Panics
///
/// Where it says another, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the page size answered is {int}")]
fn the_page_size(world: &mut Accounts, size: usize) {
    assert_eq!(world.the_page_for_apps().page_size, size);
}

/// Checks the page answered says which page is next.
///
/// # Panics
///
/// Where it says another or none, or nothing was answered: nothing has been asked yet, or the last
/// asking was refused.
#[then(expr = "the next page answered is {int}")]
fn the_next_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_page_for_apps().next, Some(page));
}

/// Checks the page answered says no page is next.
///
/// # Panics
///
/// Where it says one is, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "no next page is answered")]
fn no_next_page(world: &mut Accounts) {
    assert_eq!(world.the_page_for_apps().next, None);
}

/// Checks the moment the page answered says the list last changed at.
///
/// # Panics
///
/// Where it says another moment or none, `written` cannot be read as a moment, or nothing was
/// answered: nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the list is answered as last changed at {string}")]
fn the_list_last_changed_at(world: &mut Accounts, written: String) {
    assert_eq!(world.the_page_for_apps().changed_at, Some(moment(&written)));
}

/// Checks the page answered says the list never changed.
///
/// # Panics
///
/// Where it says a moment the list last changed at, or nothing was answered: nothing has been
/// asked yet, or the last asking was refused.
#[then(expr = "the list is answered as never changed")]
fn the_list_never_changed(world: &mut Accounts) {
    assert_eq!(world.the_page_for_apps().changed_at, None);
}
