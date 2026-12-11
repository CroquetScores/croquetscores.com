// The steps of reading a commentary's page, over the world of the application's features about
// accounts and tournaments: askings sent through the mediator the application's tournaments are
// stood up in, by the tournament's address and the commentary's slug, with nobody signed in or as a
// reader signed in, and what they answered, each comment named by what it says. What every page
// says of its tournament is in reading_tournament_pages.rs. Included by the steps of reading a
// commentary.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::public_commentary_of_tournament::{
    PublicComment, PublicCommentary, PublicCommentaryOfTournament, TournamentCommentaryToRead,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_commentary(
        &mut self,
        website: &str,
        address: &str,
        slug: &str,
        account: Option<String>,
    ) {
        let outcome = self
            .mediator()
            .query(PublicCommentaryOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
                account,
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn commentary_page(&self) -> &TournamentCommentaryToRead {
        self.page_answered_as::<TournamentCommentaryToRead>()
    }

    fn the_commentary_answered(&self) -> &PublicCommentary {
        &self.commentary_page().commentary
    }

    fn comment_answered(&self, text: &str) -> &PublicComment {
        self.the_commentary_answered()
            .comments
            .iter()
            .find(|comment| comment.text == text)
            .unwrap_or_else(|| panic!("{text} is not answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the public commentary {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_commentary("croquetscores.com", &address, &slug, None)
        .await;
}

#[when(
    expr = "the public commentary {string} of the tournament on {string} at {string} is asked for"
)]
async fn asked_for_on(world: &mut Accounts, slug: String, website: String, address: String) {
    world
        .read_the_commentary(&website, &address, &slug, None)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} asks for the public commentary {string} of the tournament at {string}"
)]
async fn asked_for_by(world: &mut Accounts, signed_in: String, slug: String, address: String) {
    let account = world.account_id_for(&signed_in).value().to_owned();
    world
        .read_the_commentary("croquetscores.com", &address, &slug, Some(account))
        .await;
}

// The commentary ----------------------------------------------------------------------------------

#[then(expr = "the commentary answered is titled {string}")]
fn titled(world: &mut Accounts, title: String) {
    assert_eq!(world.the_commentary_answered().title, title);
}

#[then(expr = "the commentary answered is written by {string}")]
fn written_by(world: &mut Accounts, writer: String) {
    assert_eq!(world.the_commentary_answered().writer, writer);
}

#[then(expr = "the commentary answered is found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_commentary_answered().address, address);
}

// Checked against the tournament the answer names, which its own scenario checks.
#[then(expr = "the commentary answered has the id {string} was started with")]
async fn with_its_id(world: &mut Accounts, title: String) {
    let tournament =
        TournamentId::from_str(&world.commentary_page().id).expect("a tournament's id");
    let kept = world.commentary_in(&tournament, &title).await;
    assert_eq!(world.the_commentary_answered().id, kept.value());
}

#[then(expr = "the commentary answered is of the tournament {string}")]
fn of_the_tournament(world: &mut Accounts, name: String) {
    assert_eq!(
        world.commentary_page().id,
        world.tournament_named(&name).value()
    );
}

#[then(expr = "the commentary answered is written by the reader asking")]
fn written_by_reader(world: &mut Accounts) {
    assert!(world.the_commentary_answered().written_by_reader);
}

#[then(expr = "the commentary answered is not written by the reader asking")]
fn not_written_by_reader(world: &mut Accounts) {
    assert!(!world.the_commentary_answered().written_by_reader);
}

// Its comments ------------------------------------------------------------------------------------

#[then(expr = "{int} comment(s) is/are answered")]
fn so_many_comments(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_commentary_answered().comments.len(), count);
}

#[then(expr = "the {word} comment answered is {string}")]
fn comment_in_place(world: &mut Accounts, which: String, text: String) {
    assert_eq!(
        world
            .the_commentary_answered()
            .comments
            .get(place(&which))
            .map(|comment| comment.text.as_str()),
        Some(text.as_str())
    );
}

#[then(expr = "the comment {string} is answered with the id it was added with")]
fn comment_with_its_id(world: &mut Accounts, text: String) {
    assert_eq!(
        world.comment_answered(&text).id,
        world.comment_saying(&text).value()
    );
}

#[then(expr = "the comment {string} is answered as written at {string}")]
fn comment_written_at(world: &mut Accounts, text: String, at: String) {
    assert_eq!(world.comment_answered(&text).written_at, moment(&at));
}

#[then(expr = "the comment {string} is answered as not edited")]
fn comment_not_edited(world: &mut Accounts, text: String) {
    assert_eq!(world.comment_answered(&text).last_edited_at, None);
}

#[then(expr = "the comment {string} is answered as last edited at {string}")]
fn comment_edited_at(world: &mut Accounts, text: String, at: String) {
    assert_eq!(
        world.comment_answered(&text).last_edited_at,
        Some(moment(&at))
    );
}

// The tournament ----------------------------------------------------------------------------------

#[then(expr = "the tournament of the commentary answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.commentary_page().played_by_teams);
}

#[then(expr = "the tournament of the commentary answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.commentary_page().played_by_teams);
}
