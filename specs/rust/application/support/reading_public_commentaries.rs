// The steps of reading a tournament's commentaries page, over the world of the application's
// features about accounts and tournaments: askings sent through the mediator the application's
// tournaments are stood up in, by the tournament's address, with nobody signed in, and what they
// answered, each commentary named by its title. What every page says of its tournament is in
// reading_tournament_pages.rs. Included by the steps of reading a tournament's commentaries.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::public_commentaries_of_tournament::{
    PublicCommentariesOfTournament, PublicCommentaryListed, TournamentCommentariesToRead,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_commentaries(&mut self, website: &str, address: &str) {
        let outcome = self
            .mediator()
            .query(PublicCommentariesOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn commentaries_page(&self) -> &TournamentCommentariesToRead {
        self.page_answered_as::<TournamentCommentariesToRead>()
    }

    fn commentary_answered(&self, title: &str) -> &PublicCommentaryListed {
        self.commentaries_page()
            .commentaries
            .iter()
            .find(|commentary| commentary.title == title)
            .unwrap_or_else(|| panic!("{title} is not answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the public commentaries of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world
        .read_the_commentaries("croquetscores.com", &address)
        .await;
}

#[when(expr = "the public commentaries of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_commentaries(&website, &address).await;
}

// The commentaries --------------------------------------------------------------------------------

#[then(expr = "the {word} commentary answered is {string}")]
fn commentary_in_place(world: &mut Accounts, which: String, title: String) {
    assert_eq!(
        world
            .commentaries_page()
            .commentaries
            .get(place(&which))
            .map(|commentary| commentary.title.as_str()),
        Some(title.as_str())
    );
}

#[then(expr = "{int} commentary/commentaries is/are answered")]
fn so_many(world: &mut Accounts, count: usize) {
    assert_eq!(world.commentaries_page().commentaries.len(), count);
}

// Checked against the id the tournament answered keeps it by, so that it is the one started rather
// than any id at all.
#[then(expr = "the commentary {string} is answered with the id it was started with")]
async fn with_its_id(world: &mut Accounts, title: String) {
    let tournament =
        TournamentId::from_str(&world.commentaries_page().id).expect("a tournament's id");
    let kept = world.commentary_in(&tournament, &title).await;
    assert_eq!(world.commentary_answered(&title).id, kept.value());
}

#[then(expr = "the commentary {string} is answered as written by {string}")]
fn written_by(world: &mut Accounts, title: String, writer: String) {
    assert_eq!(world.commentary_answered(&title).writer, writer);
}

#[then(expr = "the commentary {string} is answered as found at {string}")]
fn found_at(world: &mut Accounts, title: String, address: String) {
    assert_eq!(world.commentary_answered(&title).address, address);
}

#[then(expr = "the commentary {string} is answered as last changed at {string}")]
fn last_changed_at(world: &mut Accounts, title: String, at: String) {
    assert_eq!(world.commentary_answered(&title).changed_at, moment(&at));
}

// The tournament ----------------------------------------------------------------------------------

#[then(expr = "the tournament of the commentaries answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.commentaries_page().played_by_teams);
}

#[then(expr = "the tournament of the commentaries answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.commentaries_page().played_by_teams);
}
