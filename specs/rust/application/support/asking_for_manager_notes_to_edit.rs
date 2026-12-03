// The steps of asking for a manager note to edit, over the world of the application's features about
// manager notes: askings sent through the mediator the application's tournaments are stood up in,
// about the note the scenario names by its title, and what they answered. Included by the steps of
// asking for a manager note to edit.
use croquetscores_application::operations::tournaments::manager_note_to_edit::ManagerNoteToEdit;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_a_manager_note_to_edit(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        note: &ManagerNoteId,
    ) {
        let outcome = self
            .mediator()
            .query(ManagerNoteToEdit {
                account: account.to_owned(),
                tournament: tournament.value().to_owned(),
                note: note.value().to_owned(),
            })
            .await;
        self.manager_notes.to_edit = self.answered_or_refused(outcome);
    }

    fn the_manager_note_answered(
        &self,
    ) -> &croquetscores_application::operations::tournaments::manager_note_to_edit::ManagerNoteAsItIs
    {
        self.manager_notes
            .to_edit
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }
}

#[when(
    expr = "the reader signed in to the account for {string} asks for the manager note {string} of {string} to edit"
)]
async fn asks(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &note)
        .await;
}

#[when(
    expr = "the reader signed in to that account asks for the manager note {string} of {string} to edit"
)]
async fn that_account_asks(world: &mut Accounts, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .ask_for_a_manager_note_to_edit(&account, &tournament, &note)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note {string} does not have to edit"
)]
async fn asks_for_one_there_is_not(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &ManagerNoteId::mint())
        .await;
}

// What was written where a note's id is, which is no note's id.
#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note of {string} written as {string} to edit"
)]
async fn asks_for_one_written_as(
    world: &mut Accounts,
    address: String,
    name: String,
    written: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let outcome = world
        .mediator()
        .query(ManagerNoteToEdit {
            account: account.value().to_owned(),
            tournament: tournament.value().to_owned(),
            note: written,
        })
        .await;
    world.manager_notes.to_edit = world.answered_or_refused(outcome);
}

// Another tournament's note, by its id, asked for as one of the tournament named.
#[when(
    expr = "the reader signed in to the account for {string} asks for the manager note {string} of {string} as a note of {string} to edit"
)]
async fn asks_as_a_note_of(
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
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &note)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note of a tournament there is not to edit"
)]
async fn asks_in_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_for_a_manager_note_to_edit(
            account.value(),
            &TournamentId::mint(),
            &ManagerNoteId::mint(),
        )
        .await;
}

#[then(expr = "the manager note answered is called {string}")]
fn answered_is_called(world: &mut Accounts, title: String) {
    assert_eq!(world.the_manager_note_answered().title, title);
}

#[then(expr = "the manager note answered says {string}")]
fn answered_says(world: &mut Accounts, said: String) {
    assert_eq!(
        world.the_manager_note_answered().description.as_deref(),
        Some(said.replace("\\n", "\n").as_str())
    );
}

#[then(expr = "the manager note answered says nothing more")]
fn answered_says_nothing_more(world: &mut Accounts) {
    assert_eq!(world.the_manager_note_answered().description, None);
}
