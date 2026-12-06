// The world and the steps of the password reset askings' feature. What stands behind "a record of
// password reset askings" is for the infrastructure's steps to say
// (specs/rust/infrastructure/support/postgres_askings.rs), since the feature is written for any
// record and these steps may name none.
use std::sync::Arc;

use croquetscores_application::password_reset_askings::PasswordResetAskings;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

#[derive(Debug, Default, World)]
pub struct Asking {
    pub askings: Option<Opaque<Arc<dyn PasswordResetAskings>>>,
    // Where a request's transaction is begun, which an asking is made in, as a request makes it.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    pub behind: Behind,
    moment: Option<ReadOnlyDate>,
    // The most let through an hour, which the caller gives with every asking.
    most: Option<u32>,
    // What each asking was answered, in order: true for let through.
    answered: Vec<bool>,
}

impl Asking {
    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is nothing to begin a request's transaction with.")
                .0,
        )
    }

    fn askings(&self) -> Arc<dyn PasswordResetAskings> {
        Arc::clone(
            &self
                .askings
                .as_ref()
                .expect("There is no record of password reset askings.")
                .0,
        )
    }

    fn moment(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    fn most(&self) -> u32 {
        self.most.expect("No most has been given.")
    }

    // Asked as a request would ask: inside the request's transaction, kept when it answers.
    async fn ask(&mut self, ip_address: &str, at: ReadOnlyDate) -> bool {
        let askings = self.askings();
        let most = self.most();
        let mut let_through = false;
        self.transactions()
            .in_transaction(Box::pin(async {
                let_through = askings.ask(ip_address, at, most).await?;
                Ok(())
            }))
            .await
            .expect("asked");
        self.answered.push(let_through);
        let_through
    }

    // The last asking the scenario made, which is the one it is asking about.
    fn last_answer(&self) -> bool {
        *self.answered.last().expect("Nothing has been asked.")
    }
}

// The features write a moment as the old site's tests do, without the milliseconds.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

#[given(expr = "at most {int} askings an hour")]
fn at_most(world: &mut Asking, most: u32) {
    world.most = Some(most);
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Asking, written: String) {
    world.moment = Some(moment(&written));
}

// What has happened already ------------------------------------------------------

// Each says what it was answered as well as when it was asked, so that a scenario that sets itself
// up wrongly fails where it does rather than at the asking it is about.
#[given(expr = "{string} was let through at {string}")]
async fn was_let_through_at(world: &mut Asking, ip_address: String, at: String) {
    assert!(
        world.ask(&ip_address, moment(&at)).await,
        "{ip_address} was held at {at}."
    );
}

#[given(expr = "{string} was held at {string}")]
async fn was_held_at(world: &mut Asking, ip_address: String, at: String) {
    assert!(
        !world.ask(&ip_address, moment(&at)).await,
        "{ip_address} was let through at {at}."
    );
}

// Asking --------------------------------------------------------------------------

#[when(expr = "{string} asks")]
async fn asks(world: &mut Asking, ip_address: String) {
    let at = world.moment();
    world.ask(&ip_address, at).await;
}

// Each in a transaction of its own, the second begun once the first has asked and before the first
// is kept, so that the second meets the first's asking before it is anybody's to see: only askings
// counted one after another can tell the second there is no room left.
#[when(expr = "{string} asks twice at once")]
async fn asks_twice_at_once(world: &mut Asking, ip_address: String) {
    let at = world.moment();
    let most = world.most();
    let askings = world.askings();
    let transactions = world.transactions();
    let asked = tokio::sync::Notify::new();
    let (mut first, mut second) = (false, false);
    let first_asking = transactions.in_transaction(Box::pin(async {
        first = askings.ask(&ip_address, at, most).await?;
        asked.notify_one();
        // Held open a moment, so that the second asks while this one is not yet kept.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        Ok(())
    }));
    let second_asking = async {
        asked.notified().await;
        transactions
            .in_transaction(Box::pin(async {
                second = askings.ask(&ip_address, at, most).await?;
                Ok(())
            }))
            .await
    };
    let (first_asking, second_asking) = tokio::join!(first_asking, second_asking);
    first_asking.expect("asked");
    second_asking.expect("asked");
    world.answered.push(first);
    world.answered.push(second);
}

// What asking answered ---------------------------------------------------------------

#[then(expr = "the asking is let through")]
fn is_let_through(world: &mut Asking) {
    assert!(world.last_answer(), "It was held.");
}

#[then(expr = "the asking is held")]
fn is_held(world: &mut Asking) {
    assert!(!world.last_answer(), "It was let through.");
}

#[then(expr = "one of the two askings was held")]
fn one_was_held(world: &mut Asking) {
    let both = world
        .answered
        .len()
        .checked_sub(2)
        .map(|from| &world.answered[from..]);
    let both = both.expect("Two askings were not made.");
    assert!(both[0] != both[1], "Both askings came back {}.", both[0]);
}
