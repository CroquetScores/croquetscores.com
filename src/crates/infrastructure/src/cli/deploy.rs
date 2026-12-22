//! The script that has GitHub's Deploy workflow put main's head up on the server, from the
//! administrator's own computer (`cli/deploy.feature`).
//!
//! It finds the commit, says when it will not go on, starts the workflow and ends as the run
//! did, and nothing more: git and GitHub are the world's it is handed, so nothing here reaches
//! GitHub or the server.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;

use crate::maintenance::Exit;

/// What the administrator asked of the server's deploy besides the commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeployOptions {
    /// Neither the copy of the data before nor the migration after.
    pub skip_database_update: bool,
}

/// Whether GitHub's command line can start the workflow for the administrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubCli {
    /// Installed, and signed in.
    Ready,
    /// Installed, and not signed in.
    NotSignedIn,
    /// Not on this computer, or not to be run.
    NotInstalled,
}

/// A run of the Deploy workflow that the script started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowRun {
    /// GitHub's number for the run, by which it is followed.
    pub id: u64,
    /// The run's page, where the administrator can watch it and read why it failed.
    pub address: String,
}

/// How a run of the Deploy workflow ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Every job of it worked.
    Success,
    /// It ended, and not in success: it failed, or was cancelled.
    Failure,
    /// It could not be followed to its end, so how it ended is not known. Kept apart from a run
    /// that failed, since it may still be deploying, and an administrator told it failed might
    /// start putting the old build back under it.
    NotFollowed,
}

const SKIP_DATABASE_UPDATE_FLAG: &str = "--skip-database-update";

/// The branch the workflow is started from, and the only one it deploys. Its copy of the workflow
/// is the only one the production environment lets read the server's key (`deploying.md` section
/// 8), and it builds only its own head, since a run started from main uses main's cache and must
/// not build another commit's code with it.
const WORKFLOW_BRANCH: &str = "main";

/// GitHub's copy of main, which is what is deployed.
const DEPLOYED: &str = "origin/main";

/// What the script is given of the world it runs in.
#[async_trait]
pub trait DeployWorld: Send + Sync {
    /// Whether GitHub's command line is there and signed in.
    async fn github_cli(&self) -> GitHubCli;

    /// Asks GitHub for what is new.
    ///
    /// # Errors
    ///
    /// With the reason, where it cannot.
    async fn fetch(&self) -> Result<(), Failure>;

    /// The commit a reference such as `refs/remotes/origin/main` names, or nothing where there is
    /// none.
    async fn resolve(&self, reference: &str) -> Option<String>;

    /// Starts the Deploy workflow from the branch `from`, told that `commit` is the head it expects
    /// to deploy, and gives the run it started.
    ///
    /// # Errors
    ///
    /// With the reason, where GitHub did not start it or did not say which run it started.
    async fn start_workflow(
        &self,
        from: &str,
        commit: &str,
        options: DeployOptions,
    ) -> Result<WorkflowRun, Failure>;

    /// Follows the run to its end, and gives how it ended.
    async fn follow(&self, run: &WorkflowRun) -> RunEnd;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

// How it is run, with the flag written in from its one name so that the two cannot come apart.
fn usage() -> String {
    format!(
        "Usage:
  npm run deploy  deploy origin/main

Add {SKIP_DATABASE_UPDATE_FLAG} (npm run deploy -- {SKIP_DATABASE_UPDATE_FLAG}) to have
the server leave the database alone: no copy of the data, and no migration.

Only main can be deployed. To deploy a branch, merge it into main first."
    )
}

fn failed(world: &dyn DeployWorld, said: &str) -> Exit {
    world.say(said);
    Exit::Failure
}

/// The script's work, with the arguments as the command line gives them.
pub async fn run_deploy(args: &[String], world: &dyn DeployWorld) -> Exit {
    // Taken out before the rest is looked at, so that a branch named beside it is refused as a
    // branch. Anything else that starts with a dash is a mistyped flag and not a branch, which a
    // branch name may not begin with.
    let skip_database_update = args.iter().any(|arg| arg == SKIP_DATABASE_UPDATE_FLAG);
    let names: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != SKIP_DATABASE_UPDATE_FLAG)
        .collect();
    if names.len() > 1 || names.iter().any(|name| name.starts_with('-')) {
        return failed(world, &usage());
    }

    // Refused before anything is asked of GitHub, since nothing it could answer would change it.
    // The workflow builds only main's head, so a branch's commit would only fail the run, after a
    // wait on a runner. Every name is refused, main's included, so that what is deployed is always
    // GitHub's main as it is now, and never a copy of it on this computer.
    if let Some(name) = names.first() {
        return failed(
            world,
            &format!(
                "Only main can be deployed, and {name} was named. The Deploy workflow builds only the head of main, so that a run started from main never builds another commit's code with main's cache. To deploy {name}, merge it into main, then run npm run deploy with no branch."
            ),
        );
    }
    let branch = DEPLOYED;

    // Before anything is fetched or looked up, so that an administrator who has yet to install or
    // sign in to it is told so at once, and not after the wait for GitHub.
    match world.github_cli().await {
        GitHubCli::Ready => {}
        GitHubCli::NotSignedIn => {
            return failed(
                world,
                "GitHub's command line (gh) is not signed in. Sign in as the administrator with gh auth login, and run this again.",
            );
        }
        GitHubCli::NotInstalled => {
            return failed(
                world,
                "GitHub's command line (gh) starts the Deploy workflow, and it is not on this computer. Install it from https://cli.github.com, sign in with gh auth login, and run this again.",
            );
        }
    }

    // Before main is looked up, so that origin/main is main as it is now.
    if let Err(failure) = world.fetch().await {
        return failed(
            world,
            &format!("GitHub could not be reached, so what to deploy is not known: {failure}"),
        );
    }

    let Some(commit) = world.resolve(&format!("refs/remotes/{branch}")).await else {
        return failed(world, &format!("GitHub has no branch {branch}."));
    };

    world.say(&format!("Deploying {branch}, the commit {commit}."));
    let options = DeployOptions {
        skip_database_update,
    };
    let run = match world
        .start_workflow(WORKFLOW_BRANCH, &commit, options)
        .await
    {
        Ok(run) => run,
        Err(failure) => {
            return failed(
                world,
                &format!("The Deploy workflow could not be started: {failure}"),
            );
        }
    };
    world.say(&format!(
        "The Deploy workflow's run can be watched at {}",
        run.address
    ));

    // The run's own log says why, so this is only the verdict and where to read it.
    match world.follow(&run).await {
        RunEnd::Success => {
            world.say(&format!("Deployed {branch}, the commit {commit}."));
            Exit::Success
        }
        RunEnd::Failure => failed(
            world,
            &format!(
                "The Deploy workflow's run failed. Read why at {}",
                run.address
            ),
        ),
        RunEnd::NotFollowed => failed(
            world,
            &format!(
                "The Deploy workflow's run could not be followed to its end, so how it ended is not known, and it may still be deploying. Watch it at {}",
                run.address
            ),
        ),
    }
}
