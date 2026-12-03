// The steps the application's features about commentaries share, over the world of its features
// about accounts and tournaments, since a commentary is written by an account on a tournament: what
// was done before the request the scenario is about, and what a tournament's commentaries are
// afterwards, read back from where they are kept through `KeepsCommentaries`. Each operation's own
// steps are beside this, in support/starting_commentaries.rs and the rest. Included by the steps of
// every feature of the application about commentaries.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::start_commentary::StartCommentary;
use croquetscores_application::operations::tournaments::tournament_for_readers::CommentaryListed;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsCommentaries};

impl Accounts {
    pub fn commentaries_keeping(&self) -> Arc<dyn KeepsCommentaries> {
        Arc::clone(
            &self
                .commentaries
                .keeping
                .as_ref()
                .expect(
                    "Nothing keeps commentaries: the application's tournaments are not stood up.",
                )
                .0,
        )
    }

    // The commentaries of the tournament named `name`, as its read model lists them.
    pub async fn commentaries_named(&self, name: &str) -> Vec<CommentaryListed> {
        let tournament = self.tournament_named(name);
        self.commentaries_keeping()
            .commentaries_of(&tournament)
            .await
    }

    // The id of the commentary of the tournament `tournament` called `title`, as the read model of
    // its commentaries finds it, or one that names nothing where it has none.
    pub async fn commentary_in(&self, tournament: &TournamentId, title: &str) -> CommentaryId {
        self.commentaries_keeping()
            .commentaries_of(tournament)
            .await
            .into_iter()
            .find(|listed| listed.title == title)
            .map_or_else(CommentaryId::mint, |listed| {
                CommentaryId::read(&listed.id).expect("a commentary's id")
            })
    }

    // The commentary called `title` of the tournament named `name`, as it is kept now.
    pub async fn commentary_called(&self, title: &str, name: &str) -> Commentary {
        let id = self
            .commentary_in(&self.tournament_named(name), title)
            .await;
        self.commentaries_keeping()
            .commentary(&id)
            .await
            .unwrap_or_else(|| panic!("{} has no events.", id.value()))
    }

    // The start the scenario asks for, as the account written as `account` would ask for it.
    pub fn start_of(&self, account: &str, tournament: &str, title: &str) -> StartCommentary {
        StartCommentary::new(account, tournament, title, Some(self.moment())).expect("a starting")
    }
}

// What was done before ---------------------------------------------------------------------------

// Sent as the scenario's own requests are, and not refused: a scenario that says it was done is not
// about whether it could be. Then the tournament is the one the scenario looks at.
#[given(expr = "{string} has started the commentary {string} on {string}")]
async fn has_started_the_commentary(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = world.start_of(account.value(), tournament.value(), &title);
    world.mediator().send(command).await.expect("started");
    world.tournaments.looking = Some(tournament);
}

// What the commentary is afterwards ---------------------------------------------------------------

#[then(expr = "the writer of the commentary {string} of {string} is the account for {string}")]
async fn the_writer_is(world: &mut Accounts, title: String, name: String, address: String) {
    let commentary = world.commentary_called(&title, &name).await;
    assert_eq!(commentary.writer(), &world.account_id_for(&address));
}

#[then(
    expr = "the last thing the commentary {string} of {string} recorded was caused by the account for {string}"
)]
async fn last_caused_by(world: &mut Accounts, title: String, name: String, address: String) {
    let id = world
        .commentary_in(&world.tournament_named(&name), &title)
        .await;
    let events = world.commentaries_keeping().commentary_events(&id).await;
    let last = events.last().expect("The commentary recorded nothing.");
    assert_eq!(
        last.data()["createdBy"],
        world.account_id_for(&address).value()
    );
}

#[then(expr = "the commentary {string} of {string} is found at {string}")]
async fn found_at(world: &mut Accounts, title: String, name: String, slug: String) {
    let commentary = world.commentary_called(&title, &name).await;
    assert_eq!(commentary.slug().to_string(), slug);
}

// What the tournament's commentaries are afterwards -----------------------------------------------

#[then(expr = "the tournament {string} has the commentary {string}")]
async fn has_the_commentary(world: &mut Accounts, name: String, title: String) {
    let titles: Vec<String> = world
        .commentaries_named(&name)
        .await
        .into_iter()
        .map(|listed| listed.title)
        .collect();
    assert!(titles.contains(&title), "It has {titles:?}.");
}

#[then(expr = "the tournament {string} has no commentaries")]
async fn has_no_commentaries(world: &mut Accounts, name: String) {
    let kept = world.commentaries_named(&name).await;
    assert!(kept.is_empty(), "It has {kept:?}.");
}
