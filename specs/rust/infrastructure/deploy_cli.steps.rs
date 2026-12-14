//! The steps of `deploy_cli.feature`: the script's function with git and GitHub stood in for.
//! What is under test is which commit is chosen, when the script refuses, what the workflow is
//! told and how the script ends, and not git or GitHub's command line: nothing here reaches GitHub
//! or a server, and nothing is deployed. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (AI.md section 1).
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::deploy_cli::{
    DeployOptions, DeployWorld, GitHubCli, RunEnd, WorkflowRun, run_deploy,
};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

/// The page of the run the stand-in for GitHub starts. On an example repository, so that it is
/// not taken for the address of a real run.
const RUN_ADDRESS: &str = "https://github.com/example/example/actions/runs/123456789";

/// What the stand-in for GitHub says when it refuses to start the workflow. Written as GitHub's
/// command line says it, so that the reason is one the administrator would recognise.
const REFUSAL: &str = "HTTP 422: Workflow does not have 'workflow_dispatch' trigger";

/// A run of the Deploy workflow that was started, with what it was started from and told.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Started {
    from: String,
    commit: String,
    left_database_alone: bool,
}

#[derive(Debug)]
struct Scene {
    /// The commit each reference names, keyed by the full reference, as `refs/heads/trial`.
    references: BTreeMap<String, String>,
    github_out_of_reach: bool,
    github_cli: GitHubCli,
    refuses_to_start: bool,
    run_end: RunEnd,
    /// What was asked of git, in the order it was: "fetch", or the reference looked up.
    asked: Mutex<Vec<String>>,
    started: Mutex<Vec<Started>>,
    said: Mutex<Vec<String>>,
    followed: AtomicBool,
}

// GitHub's command line ready and the run working, unless a scenario says otherwise, so that a
// scenario about the commit does not have to set up the rest of the world to reach it.
impl Default for Scene {
    fn default() -> Self {
        Self {
            references: BTreeMap::new(),
            github_out_of_reach: false,
            github_cli: GitHubCli::Ready,
            refuses_to_start: false,
            run_end: RunEnd::Success,
            asked: Mutex::default(),
            started: Mutex::default(),
            said: Mutex::default(),
            followed: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl DeployWorld for Scene {
    async fn github_cli(&self) -> GitHubCli {
        self.github_cli
    }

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

    /// Keeps what the run was started from and told, and gives the one run there is. A refusal
    /// keeps nothing, since GitHub started nothing.
    ///
    /// # Panics
    ///
    /// Where a lock on what was started has been poisoned by a panic while it was held.
    async fn start_workflow(
        &self,
        from: &str,
        commit: &str,
        options: DeployOptions,
    ) -> Result<WorkflowRun, Failure> {
        if self.refuses_to_start {
            return Err(REFUSAL.into());
        }
        self.started
            .lock()
            .expect("what was started")
            .push(Started {
                from: from.to_owned(),
                commit: commit.to_owned(),
                left_database_alone: options.skip_database_update,
            });
        Ok(WorkflowRun {
            id: 123_456_789,
            address: RUN_ADDRESS.to_owned(),
        })
    }

    async fn follow(&self, _run: &WorkflowRun) -> RunEnd {
        self.followed.store(true, Ordering::SeqCst);
        self.run_end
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
    scene: Scene,
    exit: Option<Exit>,
}

impl Deploying {
    /// Runs the script with `args`, and keeps how it ended.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked, started or said has been poisoned by a panic while it was
    /// held.
    async fn run(&mut self, args: &[String]) {
        self.exit = Some(run_deploy(args, &self.scene).await);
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

    /// Every run of the Deploy workflow that was started, in the order they were.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet, or where a lock on what was started has been
    /// poisoned by a panic while it was held.
    fn started(&self) -> Vec<Started> {
        let _ = self.exit();
        self.scene.started.lock().expect("what was started").clone()
    }

    /// The one run of the Deploy workflow that was started.
    ///
    /// # Panics
    ///
    /// Where no run was started or more than one, or as `started` does: where the script has not
    /// been run yet.
    fn the_one_started(&self) -> Started {
        let started = self.started();
        assert_eq!(
            started.len(),
            1,
            "Not one run of the Deploy workflow was started. It said: {}",
            self.said()
        );
        started[0].clone()
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is the commit {string}")]
fn is_the_commit(world: &mut Deploying, name: String, commit: String) {
    world
        .scene
        .references
        .insert(format!("refs/remotes/{name}"), commit);
}

#[expect(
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

#[given(expr = "GitHub cannot be reached")]
fn github_cannot_be_reached(world: &mut Deploying) {
    world.scene.github_out_of_reach = true;
}

#[given(expr = "GitHub's command line is not signed in")]
fn github_cli_is_not_signed_in(world: &mut Deploying) {
    world.scene.github_cli = GitHubCli::NotSignedIn;
}

#[given(expr = "GitHub's command line is not installed")]
fn github_cli_is_not_installed(world: &mut Deploying) {
    world.scene.github_cli = GitHubCli::NotInstalled;
}

#[given(expr = "the Deploy workflow's run ends with success")]
fn the_run_ends_with_success(world: &mut Deploying) {
    world.scene.run_end = RunEnd::Success;
}

#[given(expr = "the Deploy workflow's run ends with failure")]
fn the_run_ends_with_failure(world: &mut Deploying) {
    world.scene.run_end = RunEnd::Failure;
}

#[given(expr = "the Deploy workflow's run cannot be followed to its end")]
fn the_run_cannot_be_followed(world: &mut Deploying) {
    world.scene.run_end = RunEnd::NotFollowed;
}

#[given(expr = "GitHub refuses to start the Deploy workflow")]
fn github_refuses_to_start(world: &mut Deploying) {
    world.scene.refuses_to_start = true;
}

/// Runs the script with no branch.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with no branch")]
async fn run_with_no_branch(world: &mut Deploying) {
    world.run(&[]).await;
}

/// Runs the script with the branch `name`.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branch {string}")]
async fn run_with_the_branch(world: &mut Deploying, name: String) {
    world.run(&[name]).await;
}

/// Runs the script with the two branches `first` and `second`.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branches {string} and {string}")]
async fn run_with_the_branches(world: &mut Deploying, first: String, second: String) {
    world.run(&[first, second]).await;
}

/// Runs the script with the flag `flag` and no branch.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with no branch and the flag {string}")]
async fn run_with_the_flag(world: &mut Deploying, flag: String) {
    world.run(&[flag]).await;
}

/// Runs the script with the branch `name` and then the flag `flag`.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the branch {string} and the flag {string}")]
async fn run_with_the_branch_and_the_flag(world: &mut Deploying, name: String, flag: String) {
    world.run(&[name, flag]).await;
}

/// Runs the script with the flag `flag` and then the branch `name`.
///
/// # Panics
///
/// Where a lock on what was asked, started or said has been poisoned by a panic while it was held, as
/// `Deploying::run` says.
#[when(expr = "the script is run with the flag {string} and the branch {string}")]
async fn run_with_the_flag_and_the_branch(world: &mut Deploying, flag: String, name: String) {
    world.run(&[flag, name]).await;
}

/// Checks one run of the Deploy workflow was started, told to deploy the commit `commit`.
///
/// # Panics
///
/// Where the script has not been run yet, where no run was started, more than one, or one told
/// another commit, or where a lock on what was started or said has been poisoned by a panic while
/// it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the Deploy workflow is started for the commit {string}")]
fn started_for_the_commit(world: &mut Deploying, commit: String) {
    assert_eq!(world.the_one_started().commit, commit);
}

/// Checks one run of the Deploy workflow was started, from the branch `branch`.
///
/// # Panics
///
/// Where the script has not been run yet, where no run was started, more than one, or one from
/// another branch, or where a lock on what was started or said has been poisoned by a panic while
/// it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the Deploy workflow is started from {string}")]
fn started_from(world: &mut Deploying, branch: String) {
    assert_eq!(world.the_one_started().from, branch);
}

/// Checks the script ran and started no run of the Deploy workflow.
///
/// # Panics
///
/// Where the script has not been run yet, where a run was started, or where a lock on what was
/// started has been poisoned by a panic while it was held.
#[then(expr = "the Deploy workflow is not started")]
fn not_started(world: &mut Deploying) {
    assert_eq!(world.started(), []);
}

/// Checks the one run of the Deploy workflow that was started was told to leave the database alone.
///
/// # Panics
///
/// Where the script has not been run yet, where no run was started, more than one, or one told to
/// update the database, or where a lock on what was started or said has been poisoned by a panic
/// while it was held.
#[then(expr = "the Deploy workflow is told to leave the database alone")]
fn told_to_leave_the_database_alone(world: &mut Deploying) {
    assert!(world.the_one_started().left_database_alone);
}

/// Checks the one run of the Deploy workflow that was started was not told to leave the database
/// alone.
///
/// # Panics
///
/// Where the script has not been run yet, where no run was started, more than one, or one told to
/// leave the database alone, or where a lock on what was started or said has been poisoned by a
/// panic while it was held.
#[then(expr = "the Deploy workflow is not told to leave the database alone")]
fn not_told_to_leave_the_database_alone(world: &mut Deploying) {
    assert!(!world.the_one_started().left_database_alone);
}

/// Checks the script ran and did not follow a run of the Deploy workflow.
///
/// # Panics
///
/// Where the script has not been run yet, where a run was followed, or where a lock on what was
/// said has been poisoned by a panic while it was held.
#[then(expr = "the Deploy workflow's run is not followed")]
fn not_followed(world: &mut Deploying) {
    let _ = world.exit();
    assert!(
        !world.scene.followed.load(Ordering::SeqCst),
        "A run was followed. It said: {}",
        world.said()
    );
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

/// Checks the script ran and did not have git fetch what is new from GitHub.
///
/// # Panics
///
/// Where the script has not been run yet, where git was asked to fetch, or where a lock on what was
/// asked has been poisoned by a panic while it was held.
#[then(expr = "GitHub was not asked for what is new")]
fn github_was_not_asked(world: &mut Deploying) {
    let _ = world.exit();
    assert!(
        !world.asked().contains(&"fetch".to_owned()),
        "GitHub was asked."
    );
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the deploy script says {string}")]
fn says(world: &mut Deploying, words: String) {
    let said = world.said();
    assert!(said.contains(&words), "It said: {said}");
}

/// Checks the deploy script said the address of the run it started.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the deploy script says the address of the run")]
fn says_the_address_of_the_run(world: &mut Deploying) {
    let said = world.said();
    assert!(said.contains(RUN_ADDRESS), "It said: {said}");
}

/// Checks the deploy script did not say `words`.
///
/// # Panics
///
/// Where it did, or where a lock on what was said has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the deploy script does not say {string}")]
fn does_not_say(world: &mut Deploying, words: String) {
    let said = world.said();
    assert!(!said.contains(&words), "It said: {said}");
}

/// Checks the deploy script said the reason the stand-in for GitHub gave for refusing.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the deploy script says the reason GitHub gave")]
fn says_the_reason_github_gave(world: &mut Deploying) {
    let said = world.said();
    assert!(said.contains(REFUSAL), "It said: {said}");
}

/// Checks the last thing the deploy script said has the address of the run it started. The last,
/// because the address is also said as the run starts, and it is the closing line that an
/// administrator reads to know what to do next.
///
/// # Panics
///
/// Where it did not, where it said nothing, or where a lock on what was said has been poisoned by
/// a panic while it was held.
#[then(expr = "the deploy script ends by saying the address of the run")]
fn ends_by_saying_the_address_of_the_run(world: &mut Deploying) {
    let said = world.scene.said.lock().expect("what was said").clone();
    let last = said.last().expect("The script said nothing.");
    assert!(last.contains(RUN_ADDRESS), "It ended: {last}");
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
