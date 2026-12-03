// The steps of deleting a comment, over the world of the application's features about
// commentaries: deletings sent through the mediator the application's tournaments are stood up in,
// about the comment the scenario names by what it says. Included by the steps of deleting a comment.
use croquetscores_application::operations::commentaries::delete_comment::DeleteComment;
use croquetscores_domain::tournaments::commentary::{CommentId, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    async fn delete_a_comment(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        commentary: &CommentaryId,
        comment: &CommentId,
    ) {
        let command = DeleteComment::new(
            account,
            tournament.value(),
            commentary.value(),
            comment.value(),
            Some(self.moment()),
        )
        .expect("a deleting");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

#[when(
    expr = "the reader signed in to the account for {string} deletes the comment {string} in {string} of {string}"
)]
async fn deletes(world: &mut Accounts, address: String, text: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    world
        .delete_a_comment(account.value(), &tournament, &commentary, &comment)
        .await;
}

#[when(
    expr = "the reader signed in to that account deletes the comment {string} in {string} of {string}"
)]
async fn that_account_deletes(world: &mut Accounts, text: String, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    world
        .delete_a_comment(&account, &tournament, &commentary, &comment)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} deletes a comment in {string} of {string} there is not"
)]
async fn deletes_one_there_is_not(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    world
        .delete_a_comment(
            account.value(),
            &tournament,
            &commentary,
            &CommentId::mint(),
        )
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} deletes a comment in a commentary of {string} there is not"
)]
async fn deletes_in_a_commentary_there_is_not(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .delete_a_comment(
            account.value(),
            &tournament,
            &CommentaryId::mint(),
            &CommentId::mint(),
        )
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} deletes a comment in a commentary of a tournament there is not"
)]
async fn deletes_in_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .delete_a_comment(
            account.value(),
            &TournamentId::mint(),
            &CommentaryId::mint(),
            &CommentId::mint(),
        )
        .await;
}
