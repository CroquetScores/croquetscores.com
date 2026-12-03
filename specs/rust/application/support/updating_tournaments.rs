// The steps of updating a tournament, over the world of the application's features about accounts
// and tournaments: what the scenario says the update changes, and updates sent through the mediator
// the application's tournaments are stood up in, about the tournament the scenario looks at.
// Included by the steps of updating a tournament.
use croquetscores_application::operations::tournaments::update_tournament::UpdateTournament;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    // Sends the update the scenario describes, about the tournament it looks at, as the reader
    // signed in to the account written as `account`. A tournament there is not is sent what a
    // tournament created would be, since there is nothing to say again.
    async fn update_the_tournament(&mut self, account: &str) {
        let id = self.tournament_looked_at();
        let keeping = self.tournaments_keeping();
        self.tournaments.events_before = keeping.tournament_events(&id).await.len();
        let request = match keeping.tournament(&id).await {
            Some(tournament) => {
                let changed = self.tournaments.updating.clone();
                self.update_of(&tournament, &changed, true)
            }
            None => self.tournament_to_create(true),
        };
        let written = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| id.value().to_owned());
        let command = UpdateTournament::new(account, &written, request, Some(self.moment()))
            .expect("an update");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// What the update changes ------------------------------------------------------------------------

#[given(expr = "the update calls it {string}")]
fn calls_it(world: &mut Accounts, name: String) {
    world.tournaments.updating.name = Some(name);
}

#[given(expr = "the update starts it at {string}")]
fn starts_it_at(world: &mut Accounts, starts: String) {
    world.tournaments.updating.starts = Some(starts);
}

#[given(expr = "the update finishes it at {string}")]
fn finishes_it_at(world: &mut Accounts, finishes: String) {
    world.tournaments.updating.finishes = Some(finishes);
}

#[given(expr = "the update plays it in the sport {string}")]
fn plays_it_in_the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.updating.sport = Some(sport);
}

// Never both, as the form never lets a reader tick both.
#[given(expr = "the update makes it a national event")]
fn makes_it_national(world: &mut Accounts) {
    world.tournaments.updating.national = Some(true);
    world.tournaments.updating.international = Some(false);
}

#[given(expr = "the update makes it an international event")]
fn makes_it_international(world: &mut Accounts) {
    world.tournaments.updating.national = Some(false);
    world.tournaments.updating.international = Some(true);
}

#[given(expr = "the update makes it neither national nor international")]
fn makes_it_neither(world: &mut Accounts) {
    world.tournaments.updating.national = Some(false);
    world.tournaments.updating.international = Some(false);
}

// Updating -----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} updates the tournament")]
async fn updates(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.update_the_tournament(account.value()).await;
}

#[when(expr = "the reader signed in to that account updates the tournament")]
async fn that_account_updates(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.update_the_tournament(&account).await;
}

#[when(expr = "the reader signed in to the account written as {string} updates the tournament")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String) {
    world.update_the_tournament(&written).await;
}
