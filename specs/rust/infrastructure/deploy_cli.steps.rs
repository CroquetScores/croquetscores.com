//! The steps of `deploy_cli.feature`: the script's function with git, the settings and the
//! connection to the server stood in for. What is under test is which commit is chosen and when
//! the script refuses, and not git or ssh: nothing here reaches GitHub or a server, and nothing is
//! deployed. Not a harness of cargo's: cucumber reads the feature and calls them, and there are no
//! tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::deploy_cli::{DeployOptions, DeployWorld, run_deploy};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

/// An address kept for writing about computers, which is nobody's.
const ADDRESS: &str = "203.0.113.7";

/// What the server was given to deploy.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Given {
    host: String,
    commit: String,
    left_database_alone: bool,
}

#[derive(Debug, Default)]
struct Scene {
    /// The commit each reference names, keyed by the full reference, as `refs/heads/trial`.
    references: BTreeMap<String, String>,
    on_github: BTreeSet<String>,
    github_out_of_reach: bool,
    server_status: i32,
    /// What was asked of git, in the order it was: "fetch", or the reference looked up.
    asked: Mutex<Vec<String>>,
    given: Mutex<Vec<Given>>,
    said: Mutex<Vec<String>>,
}

#[async_trait]
impl DeployWorld for Scene {
    /// Asks GitHub for what is new.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked has been poisoned by a panic while it was held.
    async fn fetch(&self) -> Result<(), Failure> {
        self.asked
            .lock()
            .expect("what was asked")
            .push("fetch".to_owned());
        if self.github_out_of_reach {
            return Err("no route to github.com".into());
        }
        Ok(())
    }

    /// The commit a reference names, or nothing where there is none.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked has been poisoned by a panic while it was held.
    async fn resolve(&self, reference: &str) -> Option<String> {
        self.asked
            .lock()
            .expect("what was asked")
            .push(reference.to_owned());
        self.references.get(reference).cloned()
    }

    async fn on_github(&self, commit: &str) -> bool {
        self.on_github.contains(commit)
    }

    /// Has the server deploy the commit, and gives the status it ended with.
    ///
    /// # Panics
    ///
    /// Where a lock on what was given has been poisoned by a panic while it was held.
    async fn deploy(&self, host: &str, commit: &str, options: DeployOptions) -> i32 {
        self.given.lock().expect("what was given").push(Given {
            host: host.to_owned(),
            commit: commit.to_owned(),
            left_database_alone: options.skip_database_update,
        });
        self.server_status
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

#[derive(Debug, Default, World)]
struct Deploying {
    host: Option<String>,
    scene: Scene,
    exit: Option<Exit>,
}

impl Deploying {
    /// Runs the script with `args`, and keeps how it ended.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked, given or said has been poisoned by a panic while it was
    /// held.
    async fn run(&mut self, args: &[String]) {
        self.exit = Some(run_deploy(args, self.host.as_deref(), &self.scene).await);
    }

    /// How the script ended.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet.
    fn exit(&self) -> Exit {
        self.exit.expect("The script has not been run.")
    }

    /// Everything the script said, a line to each thing.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn said(&self) -> String {
        self.scene.said.lock().expect("what was said").join("\n")
    }

    /// What was asked of git, in the order it was asked.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked has been poisoned by a panic while it was held.
    fn asked(&self) -> Vec<String> {
        self.scene.asked.lock().expect("what was asked").clone()
    }

    /// Every deploy the server was given, in the order it was given them.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet, or where a lock on what was given has been poisoned
    /// by a panic while it was held.
    fn given(&self) -> Vec<Given> {
        let _ = self.exit();
        self.scene.given.lock().expect("what was given").clone()
    }

    /// The one deploy the server was given.
    ///
    /// # Panics
    ///
    /// Where the server was given no deploy or more than one, or as `given` does: where the script
    /// has not been run yet.
    fn the_one_given(&self) -> Given {
        let given = self.given();
        assert_eq!(given.len(), 1, "The server was not given one commit.");
        given[0].clone()
    }
}

#[given(expr = "a server address")]
fn a_server_address(world: &mut Deploying) {
    world.host = Some(ADDRESS.to_owned());
}

#[given(expr = "no server address")]
fn no_server_address(world: &mut Deploying) {
    world.host = None;
}

#[given(expr = "the server address {string}")]
fn the_server_address(world: &mut Deploying, address: String) {
    world.host = Some(address);
}

// A commit on GitHub's copy of a branch is on GitHub by being there.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is the commit {string}")]
fn is_the_commit(world: &mut Deploying, name: String, commit: String) {
    world
        .scene
        .references
        .insert(format!("refs/remotes/{name}"), commit.clone());
    world.scene.on_github.insert(commit);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the branch {string} is the commit {string}")]
fn the_branch_is_the_commit(world: &mut Deploying, name: String, commit: String) {
    world
        .scene
        .references
        .insert(format!("refs/heads/{name}"), commit);
}

#[given(expr = "the commit {string} is on GitHub")]
fn the_commit_is_on_github(world: &mut Deploying, commit: String) {
    world.scene.on_github.insert(commit);
}

#[given(expr = "GitHub cannot be reached")]
fn github_cannot_be_reached(world: &mut Deploying) {
    world.scene.github_out_of_reach = true;
}

#[given(expr = "the server's deploy ends with success")]
fn the_servers_deploy_ends_with_success(world: &mut Deploying) {
    world.scene.server_status = 0;
}

#[given(expr = "the server's deploy ends with failure")]
fn the_servers_deploy_ends_with_failure(world: &mut Deploying) {
    world.scene.server_status = 1;
}

#[given(expr = "the server's deploy ends with status {int}")]
fn the_servers_deploy_ends_with_status(world: &mut Deploying, status: i32) {
    world.scene.server_status = status;
}

/// Runs the script with no branch.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with no branch")]
async fn run_with_no_branch(world: &mut Deploying) {
    world.run(&[]).await;
}

/// Runs the script with the branch `name`.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branch {string}")]
async fn run_with_the_branch(world: &mut Deploying, name: String) {
    world.run(&[name]).await;
}

/// Runs the script with the two branches `first` and `second`.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branches {string} and {string}")]
async fn run_with_the_branches(world: &mut Deploying, first: String, second: String) {
    world.run(&[first, second]).await;
}

/// Runs the script with the flag `flag` and no branch.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with no branch and the flag {string}")]
async fn run_with_the_flag(world: &mut Deploying, flag: String) {
    world.run(&[flag]).await;
}

/// Runs the script with the branch `name` and then the flag `flag`.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branch {string} and the flag {string}")]
async fn run_with_the_branch_and_the_flag(world: &mut Deploying, name: String, flag: String) {
    world.run(&[name, flag]).await;
}

/// Runs the script with the flag `flag` and then the branch `name`.
///
/// # Panics
///
/// Where a lock on what was asked, given or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the flag {string} and the branch {string}")]
async fn run_with_the_flag_and_the_branch(world: &mut Deploying, flag: String, name: String) {
    world.run(&[flag, name]).await;
}

/// Checks the server was given the one deploy, of the commit `commit`.
///
/// # Panics
///
/// Where the script has not been run yet, where the server was given no deploy, more than one, or
/// one of another commit, or where a lock on what was given or said has been poisoned by a panic
/// while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the server is given the commit {string}")]
fn the_server_is_given_the_commit(world: &mut Deploying, commit: String) {
    assert_eq!(
        world.the_one_given().commit,
        commit,
        "It said: {}",
        world.said()
    );
}

/// Checks the one deploy the server was given went to the scenario's server address.
///
/// # Panics
///
/// Where the script has not been run yet, where the server was given no deploy, more than one, or
/// one for another host, or where a lock on what was given has been poisoned by a panic while it
/// was held.
#[then(expr = "the commit is given to the server address")]
fn the_commit_is_given_to_the_server_address(world: &mut Deploying) {
    assert_eq!(world.the_one_given().host, ADDRESS);
}

/// Checks the script ran and the server was given no deploy.
///
/// # Panics
///
/// Where the script has not been run yet, where the server was given a deploy, or where a lock on
/// what was given has been poisoned by a panic while it was held.
#[then(expr = "the server is given no commit")]
fn the_server_is_given_no_commit(world: &mut Deploying) {
    assert_eq!(world.given(), []);
}

/// Checks the one deploy the server was given leaves the database alone.
///
/// # Panics
///
/// Where the script has not been run yet, where the server was given no deploy, more than one, or
/// one that updates the database, or where a lock on what was given has been poisoned by a panic
/// while it was held.
#[then(expr = "the server is told to leave the database alone")]
fn the_server_is_told_to_leave_the_database_alone(world: &mut Deploying) {
    assert!(world.the_one_given().left_database_alone);
}

/// Checks the one deploy the server was given updates the database.
///
/// # Panics
///
/// Where the script has not been run yet, where the server was given no deploy, more than one, or
/// one that leaves the database alone, or where a lock on what was given has been poisoned by a
/// panic while it was held.
#[then(expr = "the server is not told to leave the database alone")]
fn the_server_is_not_told_to_leave_the_database_alone(world: &mut Deploying) {
    assert!(!world.the_one_given().left_database_alone);
}

/// Checks git was asked to fetch what is new from GitHub.
///
/// # Panics
///
/// Where it was not, or where a lock on what was asked has been poisoned by a panic while it was
/// held.
#[then(expr = "GitHub was asked for what is new")]
fn github_was_asked(world: &mut Deploying) {
    assert!(
        world.asked().contains(&"fetch".to_owned()),
        "GitHub was not asked."
    );
}

/// Checks the script ran and asked nothing of git.
///
/// # Panics
///
/// Where the script has not been run yet, where git was asked anything, or where a lock on what was
/// asked has been poisoned by a panic while it was held.
#[then(expr = "GitHub was not asked for what is new")]
fn github_was_not_asked(world: &mut Deploying) {
    let _ = world.exit();
    assert_eq!(world.asked(), Vec::<String>::new());
}

/// Checks git was asked to fetch first, and a branch was looked up after.
///
/// # Panics
///
/// Where git was asked nothing after, or something other than a fetch first, or where a lock on
/// what was asked has been poisoned by a panic while it was held.
#[then(expr = "GitHub was asked for what is new before any branch was looked up")]
fn github_was_asked_first(world: &mut Deploying) {
    let asked = world.asked();
    assert!(asked.len() > 1, "No branch was looked up.");
    assert_eq!(asked[0], "fetch");
}

/// Checks the deploy script ended in success.
///
/// # Panics
///
/// Where the script has not been run yet or ended in failure, or where a lock on what was said has
/// been poisoned by a panic while it was held.
#[then(expr = "the deploy script exits with success")]
fn exits_with_success(world: &mut Deploying) {
    assert_eq!(world.exit(), Exit::Success, "It said: {}", world.said());
}

/// Checks the deploy script ended in failure.
///
/// # Panics
///
/// Where the script has not been run yet or ended in success, or where a lock on what was said has
/// been poisoned by a panic while it was held.
#[then(expr = "the deploy script exits with failure")]
fn exits_with_failure(world: &mut Deploying) {
    assert_eq!(world.exit(), Exit::Failure, "It said: {}", world.said());
}

/// Checks the deploy script said `words`.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the deploy script says {string}")]
fn says(world: &mut Deploying, words: String) {
    let said = world.said();
    assert!(said.contains(&words), "It said: {said}");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Deploying::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/infrastructure/deploy_cli.feature"
            )),
    );
}
