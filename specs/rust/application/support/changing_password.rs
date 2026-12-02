// The steps of changing a password with the one the account has now, over the world of the
// application's features about accounts: its handler, and its validator, are put in the mediator
// asking for a way back in is stood up in. Included by the steps of changing a password.
use croquetscores_application::moments::shifted_by;
use croquetscores_application::operations::accounts::change_password::ChangePassword;
use croquetscores_application::validation_behaviour::broken_by;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    // From the site's own website, unless the scenario said otherwise, with the passwords the
    // scenario gave, the new one confirmed as it was typed unless the scenario said otherwise.
    async fn change_password(&mut self, account: String) {
        let changing = self.changing.clone();
        let current = changing
            .current
            .expect("No current password has been given.");
        let password = changing.new.expect("No new password has been given.");
        let confirmation = changing.confirmed.unwrap_or_else(|| password.clone());
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = ChangePassword::new(
            &account,
            &current,
            &password,
            &confirmation,
            "en",
            &website,
            Some(self.moment()),
        )
        .expect("a change");
        let outcome = self.mediator().send(command).await;
        self.broken = Vec::new();
        self.rules_checked = 0;
        if let Err(failure) = &outcome
            && let Some(broken) = broken_by(failure)
        {
            self.broken = broken.to_vec();
        }
        self.signed_in(outcome.map_err(|failure| code_of(&failure).into()));
    }
}

// What is given ------------------------------------------------------------------------------------

#[given(expr = "the password the account has now is given as {string}")]
fn the_current_password(world: &mut Accounts, password: String) {
    world.changing.current = Some(password);
}

#[given(expr = "the new password is given as {string}")]
fn the_new_password(world: &mut Accounts, password: String) {
    world.changing.new = Some(password);
}

#[given(expr = "the new password is confirmed as {string}")]
fn the_new_password_confirmed(world: &mut Accounts, password: String) {
    world.changing.confirmed = Some(password);
}

// Changed in a request of its own, as changing it from another tab would.
#[given(
    expr = "the password of the account for {string} is changed to {string} while the new one is asked about"
)]
async fn changed_meanwhile(world: &mut Accounts, address: String, password: String) {
    let hash = world.passwords().hash(&password).await.expect("hashed");
    let done = world
        .changed_later(&address, |account, at| {
            account.set_new_password(&hash, at).expect("set");
        })
        .await;
    *world.breaches.meanwhile.0.lock().expect("what is done") = Some(done);
}

#[given(expr = "a minute has passed")]
fn a_minute_has_passed(world: &mut Accounts) {
    world.now = Some(shifted_by(world.moment(), 60 * 1000));
}

// Changing ----------------------------------------------------------------------------------------

#[given(expr = "the reader signed in to the account for {string} has changed its password")]
#[when(expr = "the reader signed in to the account for {string} changes its password")]
async fn changes_its_password(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.change_password(account).await;
}

#[when(expr = "the reader signed in to that account changes its password")]
async fn changes_that_accounts(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.change_password(account).await;
}

#[when(expr = "the reader signed in to the account written as {string} changes its password")]
async fn changes_written_as(world: &mut Accounts, account: String) {
    world.change_password(account).await;
}

// What came of it ---------------------------------------------------------------------------------

#[then(expr = "{string} is not the password of the account for {string}")]
async fn is_not_the_password(world: &mut Accounts, password: String, address: String) {
    let account = world.the_account_at(&address).await;
    let checked = world
        .passwords()
        .check(&password, account.password_hash())
        .await
        .expect("checked");
    assert!(!checked.matches, "It is the account's password.");
}

// Looked for in the events as they are kept, and in the account as it reads back, opened: the
// events seal what is personal, so a password kept as itself would be sealed out of sight of the
// first look, and only the second would find it.
#[then(expr = "nothing kept for the account for {string} contains {string}")]
async fn nothing_kept_contains(world: &mut Accounts, address: String, text: String) {
    let account = world.the_account_at(&address).await;
    for (_, data) in world.events_of(account.id()).await {
        assert!(
            !data.to_string().contains(&text),
            "An event holds it: {data}"
        );
    }
    let hash = account.password_hash().expect("a password hash");
    assert!(
        !hash.contains(&text),
        "The password is kept as it was typed."
    );
}
