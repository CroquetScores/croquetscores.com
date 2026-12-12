//! The steps of `ssh_cli.feature`: the sign-in script, run as its own function, with the setting
//! and the connection to the server the scenario's own. No ssh is run and no server is reached. Not
//! a harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).
#![warn(clippy::pedantic)]
use std::sync::Mutex;

use async_trait::async_trait;
use croquetscores_infrastructure::ssh_cli::{SshWorld, run_ssh};
use cucumber::{World, given, then, when};

/// A name kept for writing about servers, which is nobody's.
const ADDRESS: &str = "server.example";

/// The connection to the server and whoever ran the script, as the scenario has them.
#[derive(Debug, Default)]
struct Scene {
    /// The status the session ends with.
    session_ends_with: i32,
    /// The account and the address of each sign-in made.
    signed_in_to: Mutex<Vec<(String, String)>>,
    said: Mutex<Vec<String>>,
}

#[async_trait]
impl SshWorld for Scene {
    /// Signs in and stays until the session ends, giving the status it ended with.
    ///
    /// # Panics
    ///
    /// Where a lock on the sign-ins has been poisoned by a panic while it was held.
    async fn sign_in(&self, account: &str, host: &str) -> i32 {
        self.signed_in_to
            .lock()
            .expect("the sign-ins")
            .push((account.to_owned(), host.to_owned()));
        self.session_ends_with
    }

    /// Says `line` to whoever ran the script.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn say(&self, line: &str) {
        self.said
            .lock()
            .expect("what was said")
            .push(line.to_owned());
    }
}

/// What a scenario of the sign-in script knows: the server's setting, the scene the script is run
/// in, and the status it ended with.
#[derive(Debug, Default, World)]
struct SigningIn {
    host: Option<String>,
    scene: Scene,
    exit: Option<i32>,
}

impl SigningIn {
    /// The one sign-in that was made.
    ///
    /// # Panics
    ///
    /// Where not exactly one sign-in was made, or where a lock on the sign-ins has been poisoned
    /// by a panic while it was held.
    fn signed_in(&self) -> (String, String) {
        let made = self.scene.signed_in_to.lock().expect("the sign-ins");
        assert_eq!(made.len(), 1, "Not one sign-in was made.");
        made[0].clone()
    }

    /// The status the script ended with.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet.
    fn exit(&self) -> i32 {
        self.exit.expect("The script was never run.")
    }
}

#[given(expr = "a server to sign in to")]
fn a_server_to_sign_in_to(world: &mut SigningIn) {
    world.host = Some(ADDRESS.to_owned());
}

#[given(expr = "no server to sign in to")]
fn no_server_to_sign_in_to(world: &mut SigningIn) {
    world.host = None;
}

#[given(expr = "the server address {string}")]
fn the_server_address(world: &mut SigningIn, address: String) {
    world.host = Some(address);
}

#[given(expr = "the session ends with status {int}")]
fn the_session_ends_with(world: &mut SigningIn, status: i32) {
    world.scene.session_ends_with = status;
}

/// Runs the sign-in script with the scenario's setting and scene.
///
/// # Panics
///
/// Where a lock on the sign-ins or on what was said has been poisoned by a panic while it was held,
/// as the scene's `SshWorld` methods say.
#[when(expr = "the sign-in script is run")]
async fn the_script_is_run(world: &mut SigningIn) {
    world.exit = Some(run_ssh(world.host.as_deref(), &world.scene).await);
}

/// Checks the one sign-in made was to the server's address.
///
/// # Panics
///
/// Where not exactly one sign-in was made, or it was to another address, as `SigningIn::signed_in`
/// says; or where a lock on the sign-ins has been poisoned by a panic while it was held.
#[then(expr = "the sign-in is to the server address")]
fn the_sign_in_is_to_the_server_address(world: &mut SigningIn) {
    assert_eq!(world.signed_in().1, ADDRESS);
}

/// Checks the one sign-in made was to `address`.
///
/// # Panics
///
/// Where not exactly one sign-in was made, or it was to another address; or where a lock on the
/// sign-ins has been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sign-in is to {string}")]
fn the_sign_in_is_to(world: &mut SigningIn, address: String) {
    assert_eq!(world.signed_in().1, address);
}

/// Checks the one sign-in made was as the account `account`.
///
/// # Panics
///
/// Where not exactly one sign-in was made, or it was as another account; or where a lock on the
/// sign-ins has been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sign-in is as the account {string}")]
fn the_sign_in_is_as(world: &mut SigningIn, account: String) {
    assert_eq!(world.signed_in().0, account);
}

/// Checks the script was run and made no sign-in.
///
/// # Panics
///
/// Where the script has not been run, or a sign-in was made; or where a lock on the sign-ins has
/// been poisoned by a panic while it was held.
#[then(expr = "no sign-in is made")]
fn no_sign_in_is_made(world: &mut SigningIn) {
    let _ = world.exit();
    assert!(
        world
            .scene
            .signed_in_to
            .lock()
            .expect("the sign-ins")
            .is_empty()
    );
}

/// Checks the script ended with `status`.
///
/// # Panics
///
/// Where the script has not been run, or ended with another status.
#[then(expr = "the sign-in script exits with status {int}")]
fn exits_with_status(world: &mut SigningIn, status: i32) {
    assert_eq!(world.exit(), status);
}

/// Checks what the script said holds `words`.
///
/// # Panics
///
/// Where what was said does not hold `words`, or where a lock on what was said has been poisoned by
/// a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sign-in script says {string}")]
fn says(world: &mut SigningIn, words: String) {
    let said = world.scene.said.lock().expect("what was said").join("\n");
    assert!(said.contains(&words), "It said: {said}");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        SigningIn::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/infrastructure/ssh_cli.feature"
            )),
    );
}
