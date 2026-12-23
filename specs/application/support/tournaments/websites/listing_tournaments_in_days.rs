//! The steps of asking for the tournaments starting from one day to another, a page at a time, over
//! the world of the application's features about accounts and tournaments: askings sent through the
//! mediator the application's tournaments are stood up in, with nobody signed in, the filter the
//! scenario chose, the language it said the reader reads and the sorting and page it said are asked
//! for, and what the page answered besides its tournaments. The tournaments on the page are said in
//! the words every list of a website's tournaments shares
//! (`support/tournaments/websites/listing_tournaments_of_website.rs`). Included by the steps of
//! asking for the tournaments in some days.
use croquetscores_application::operations::tournaments::websites::tournaments_in_days::{
    TournamentsInDays, TournamentsPage, TournamentsSorting,
};
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::FilterChosen;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the tournaments starting from `first_day` to `last_day`, and keeps what was
    /// answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_tournaments_from(
        &mut self,
        first_day: Option<String>,
        last_day: Option<String>,
    ) {
        let outcome = self
            .mediator()
            .query(TournamentsInDays {
                website: self.website_asked_from(),
                // The first page where the scenario says none.
                page: self.tournaments.page_asked.unwrap_or(1.0),
                chose: FilterChosen {
                    first_day,
                    last_day,
                    ..self.tournaments.filter_chosen.clone()
                },
                sorting: self.tournaments.sorting_asked.clone(),
                // The question's own language where the scenario says none.
                language: self
                    .tournaments
                    .language_read
                    .clone()
                    .unwrap_or_else(|| "en".to_owned()),
            })
            .await;
        let answered = self.answered_or_refused(outcome);
        self.tournaments.listed_of_website = answered.as_ref().map(|page| page.tournaments.clone());
        self.tournaments.page_answered = answered;
    }

    /// The page the last asking answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_days_page_answered(&self) -> &TournamentsPage {
        self.tournaments
            .page_answered
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

#[given(expr = "the reader reads the language {string}")]
fn reads_the_language(world: &mut Accounts, tag: String) {
    world.tournaments.language_read = Some(tag);
}

// The column as the request names it, and the order as the request names it unless it is the
// smallest or the largest, so that one there is not can be asked for and refused.
#[given(regex = r"^the list is to be sorted by (\w+) from the (\w+)$")]
fn sorted_by(world: &mut Accounts, column: String, way: String) {
    let order = match way.as_str() {
        "smallest" => "up".to_owned(),
        "largest" => "down".to_owned(),
        _ => way,
    };
    world.tournaments.sorting_asked = Some(TournamentsSorting { column, order });
}

// Any number is a page for this step, so that one there is not can be asked for and refused.
#[given(expr = "the page is to be {float}")]
fn the_page_is_to_be(world: &mut Accounts, page: f64) {
    world.tournaments.page_asked = Some(page);
}

/// Asks for the tournaments on any day.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world.ask_for_the_tournaments_from(None, None).await;
}

/// Asks for the tournaments from `first` on.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments are asked for from {string} only")]
async fn asked_for_from_only(world: &mut Accounts, first: String) {
    world.ask_for_the_tournaments_from(Some(first), None).await;
}

/// Asks for the tournaments up to `last`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments are asked for to {string} only")]
async fn asked_for_to_only(world: &mut Accounts, last: String) {
    world.ask_for_the_tournaments_from(None, Some(last)).await;
}

/// Asks for the tournaments from `first` to `last`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments from {string} to {string} are asked for")]
async fn asked_for_from_to(world: &mut Accounts, first: String, last: String) {
    world
        .ask_for_the_tournaments_from(Some(first), Some(last))
        .await;
}

/// Checks the number of tournaments in all the page answered says.
///
/// # Panics
///
/// Where it says another, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the number of tournaments in all is {int}")]
fn in_all(world: &mut Accounts, total: usize) {
    assert_eq!(world.the_days_page_answered().total, total);
}

/// Checks the last page the page answered says.
///
/// # Panics
///
/// Where it says another, or nothing was answered: nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the last page is {int}")]
fn the_last_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_days_page_answered().last_page, page);
}
