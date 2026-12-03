// The steps of editing a manager note, over the world of the application's features about manager
// notes: editings sent through the mediator the application's tournaments are stood up in, about
// the note the scenario names by its title. Included by the steps of editing a manager note.
use croquetscores_application::operations::tournaments::edit_manager_note::EditManagerNote;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    // What the note is edited to say is what the scenario said the next one is to.
    async fn edit_a_manager_note(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        note: &ManagerNoteId,
        title: &str,
    ) {
        let command = EditManagerNote::new(
            account,
            tournament.value(),
            note.value(),
            title,
            &self.manager_notes.saying,
            Some(self.moment()),
        )
        .expect("an editing");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

#[when(
    expr = "the reader signed in to the account for {string} edits the manager note {string} of {string} to {string}"
)]
async fn edits(world: &mut Accounts, address: String, title: String, name: String, to: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .edit_a_manager_note(account.value(), &tournament, &note, &to)
        .await;
}

#[when(
    expr = "the reader signed in to that account edits the manager note {string} of {string} to {string}"
)]
async fn that_account_edits(world: &mut Accounts, title: String, name: String, to: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .edit_a_manager_note(&account, &tournament, &note, &to)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} edits a manager note {string} does not have"
)]
async fn edits_one_there_is_not(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .edit_a_manager_note(
            account.value(),
            &tournament,
            &ManagerNoteId::mint(),
            "Lunch",
        )
        .await;
}

// What was written where a note's id is, which is no note's id.
#[when(
    expr = "the reader signed in to the account for {string} edits a manager note of {string} written as {string}"
)]
async fn edits_one_written_as(
    world: &mut Accounts,
    address: String,
    name: String,
    written: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = EditManagerNote::new(
        account.value(),
        tournament.value(),
        &written,
        "Lunch",
        "",
        Some(world.moment()),
    )
    .expect("an editing");
    let outcome = world.mediator().send(command).await;
    world.answered_or_refused(outcome);
}

// Another tournament's note, by its id, asked to be edited as one of the tournament named.
#[when(
    expr = "the reader signed in to the account for {string} edits the manager note {string} of {string} as a note of {string}"
)]
async fn edits_as_a_note_of(
    world: &mut Accounts,
    address: String,
    title: String,
    of: String,
    asked_as: String,
) {
    let account = world.account_id_for(&address);
    let note = world
        .manager_note_in(&world.tournament_named(&of), &title)
        .await;
    let tournament = world.tournament_named(&asked_as);
    world
        .edit_a_manager_note(account.value(), &tournament, &note, &title)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} edits a manager note of a tournament there is not"
)]
async fn edits_in_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .edit_a_manager_note(
            account.value(),
            &TournamentId::mint(),
            &ManagerNoteId::mint(),
            "Lunch",
        )
        .await;
}

#[then(expr = "the manager note {string} of {string} was last edited by the account for {string}")]
async fn was_last_edited_by(world: &mut Accounts, title: String, name: String, address: String) {
    let id = world
        .manager_note_in(&world.tournament_named(&name), &title)
        .await;
    let events = world.manager_notes_keeping().manager_note_events(&id).await;
    let last = events.last().expect("The note recorded nothing.");
    assert_eq!(
        last.data()["createdBy"],
        world.account_id_for(&address).value()
    );
}
