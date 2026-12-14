//! The script that has GitHub's Deploy workflow put a commit up on the server, from the
//! administrator's own computer (`deploy_cli.feature`).
//!
//! It chooses the commit, says when it will not go on, starts the workflow and ends as the run
//! did, and nothing more: git and GitHub are the world's it is handed, so nothing here reaches
//! GitHub or the server.

use async_trait::async_trait;
use croquetscores_application::failure::Failure;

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

/// The branch the workflow is started from. Its copy of the workflow is the only one the
/// production environment lets read the server's key (`deploying.md` section 8), so the branch
/// being deployed is told to that copy as a commit, and its own copy is never run.
const WORKFLOW_BRANCH: &str = "main";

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

    /// The commit a reference such as `refs/heads/trial` or `refs/remotes/origin/main` names,
    /// or nothing where there is none.
    async fn resolve(&self, reference: &str) -> Option<String>;

    /// Whether some branch on GitHub has the commit in its history.
    async fn on_github(&self, commit: &str) -> bool;

    /// Starts the Deploy workflow from the branch `from`, told to deploy `commit`, and gives the run
    /// it started.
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
  npm run deploy                     deploy origin/main
  npm run deploy -- <branch>         deploy a branch of this computer
  npm run deploy -- origin/<branch>  deploy GitHub's copy of a branch

Add {SKIP_DATABASE_UPDATE_FLAG} to any of them to have the server leave the
database alone: no copy of the data, and no migration."
    )
}

fn failed(world: &dyn DeployWorld, said: &str) -> Exit {
    world.say(said);
    Exit::Failure
}

/// The script's work, with the arguments as the command line gives them.
pub async fn run_deploy(args: &[String], world: &dyn DeployWorld) -> Exit {
    // Taken out before the branch is counted, so that the flag may come on either side of it.
    // Anything else that starts with a dash is a mistyped flag and not a branch, which a branch
    // name may not begin with.
    let skip_database_update = args.iter().any(|arg| arg == SKIP_DATABASE_UPDATE_FLAG);
    let names: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != SKIP_DATABASE_UPDATE_FLAG)
        .collect();
    if names.len() > 1 || names.iter().any(|name| name.starts_with('-')) {
        return failed(world, &usage());
    }
    let branch = names.first().copied().unwrap_or("origin/main");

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

    // Before the branch is looked up, so that origin/main is main as it is now.
    if let Err(failure) = world.fetch().await {
        return failed(
            world,
            &format!("GitHub could not be reached, so what to deploy is not known: {failure}"),
        );
    }

    let on_github = branch.starts_with("origin/");
    let reference = if on_github {
        format!("refs/remotes/{branch}")
    } else {
        format!("refs/heads/{branch}")
    };
    let Some(commit) = world.resolve(&reference).await else {
        return failed(
            world,
            &if on_github {
                format!("GitHub has no branch {branch}.")
            } else {
                format!(
                    "This computer has no branch {branch}. Name GitHub's copy as origin/{branch}."
                )
            },
        );
    };

    // The workflow would only fail to check the commit out, after a wait on a runner. Said here,
    // with the way out.
    if !world.on_github(&commit).await {
        return failed(
            world,
            &format!(
                "The commit of {branch} is only on this computer, and GitHub builds what is deployed. Push {branch} first."
            ),
        );
    }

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
