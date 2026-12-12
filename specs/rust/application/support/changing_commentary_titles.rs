//! The steps of changing a commentary's title, over the world of the application's features about
//! commentaries: changings sent through the mediator the application's tournaments are stood up in,
//! alone or beside a starting at once. Included by the steps of changing a commentary's title and
//! by those of starting one, which asks for one at once.
use croquetscores_application::operations::tournaments::change_commentary_title::ChangeCommentaryTitle;
use croquetscores_domain::tournaments::commentary::CommentaryId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Changes, as `account`, the title of `commentary` of `tournament` to `title`.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or sending the changing panics, as
    /// `Mediator::send` says.
    async fn change_a_title(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        commentary: &CommentaryId,
        title: &str,
    ) {
        let command = ChangeCommentaryTitle::new(
            account,
            tournament.value(),
            commentary.value(),
            title,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Asked for with another at once, each in a request of its own.
/// Makes ready a changing of the title of `title` of `name` to `changed`, as the account at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or its commentaries cannot be read, as `Accounts::commentary_in` says.
#[given(
    expr = "the reader signed in to the account for {string} is to change the title of {string} of {string} to {string}"
)]
async fn is_to_change(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
    changed: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let command = ChangeCommentaryTitle::new(
        account.value(),
        tournament.value(),
        commentary.value(),
        &changed,
        world.moment(),
    );
    world.commentaries.changing.push(command);
}

/// Changes the title of `title` of `name` to `changed`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or sending the changing panics, as
/// `Accounts::change_a_title` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the title of {string} of {string} to {string}"
)]
async fn changes(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
    changed: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .change_a_title(account.value(), &tournament, &commentary, &changed)
        .await;
}

/// Changes the title of `title` of `name` to `changed`, as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, its
/// commentaries cannot be read, or sending the changing panics, as `Accounts::change_a_title`
/// says.
#[when(
    expr = "the reader signed in to that account changes the title of {string} of {string} to {string}"
)]
async fn that_account_changes(world: &mut Accounts, title: String, name: String, changed: String) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .change_a_title(&account, &tournament, &commentary, &changed)
        .await;
}

/// Another tournament's commentary, by its id, asked to be changed as one of the tournament named.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `of` or `asked_as` was created, the commentaries of `of` cannot be read, or sending the changing
/// panics, as `Accounts::change_a_title` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the title of {string} of {string} as a commentary of {string} to {string}"
)]
async fn changes_as_a_commentary_of(
    world: &mut Accounts,
    address: String,
    title: String,
    of: String,
    asked_as: String,
    changed: String,
) {
    let account = world.account_id_for(&address);
    let commentary = world
        .commentary_in(&world.tournament_named(&of), &title)
        .await;
    let tournament = world.tournament_named(&asked_as);
    world
        .change_a_title(account.value(), &tournament, &commentary, &changed)
        .await;
}

/// Changes the title of a commentary `name` does not have, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or sending the changing panics, as `Accounts::change_a_title` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the title of a commentary of {string} there is not to {string}"
)]
async fn changes_one_there_is_not(
    world: &mut Accounts,
    address: String,
    name: String,
    changed: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .change_a_title(
            account.value(),
            &tournament,
            &CommentaryId::mint(),
            &changed,
        )
        .await;
}

/// Changes the title of a commentary of a tournament there is not, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or sending the
/// changing panics, as `Accounts::change_a_title` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the title of a commentary of a tournament there is not to {string}"
)]
async fn changes_on_a_tournament_there_is_not(
    world: &mut Accounts,
    address: String,
    changed: String,
) {
    let account = world.account_id_for(&address);
    world
        .change_a_title(
            account.value(),
            &TournamentId::mint(),
            &CommentaryId::mint(),
            &changed,
        )
        .await;
}
