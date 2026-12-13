//! The script that has the server deploy a commit, from the administrator's own computer
//! (`deploy_cli.feature`).
//!
//! It chooses the commit and says when it will not go on, and nothing more: git, the settings and
//! the connection to the server are the world's it is handed, so nothing here reaches GitHub or
//! the server.

use async_trait::async_trait;
use croquetscores_application::failure::Failure;

use crate::maintenance::Exit;

/// What the administrator asked of the server's deploy besides the commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeployOptions {
    /// Neither the copy of the data before nor the migration after.
    pub skip_database_update: bool,
}

const SKIP_DATABASE_UPDATE_FLAG: &str = "--skip-database-update";

/// What the script is given of the world it runs in.
#[async_trait]
pub trait DeployWorld: Send + Sync {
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

    /// Has the server deploy the commit, and gives the status it ended with.
    async fn deploy(&self, host: &str, commit: &str, options: DeployOptions) -> i32;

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

/// The script's work, with the arguments as the command line gives them and the server's address
/// (`DEPLOY_SSH_HOST`) as the setting gives it.
pub async fn run_deploy(args: &[String], host: Option<&str>, world: &dyn DeployWorld) -> Exit {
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

    let Some(host) = host.map(str::trim).filter(|host| !host.is_empty()) else {
        return failed(
            world,
            "The server's address is needed: set DEPLOY_SSH_HOST (see .env.example).",
        );
    };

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

    // The server fetches from GitHub, so it would only say it has not got the commit, after the
    // connection and a wait. Said here, with the way out.
    if !world.on_github(&commit).await {
        return failed(
            world,
            &format!(
                "The commit of {branch} is only on this computer, and the server gets its commits from GitHub. Push {branch} first."
            ),
        );
    }

    world.say(&format!("Deploying {branch}, the commit {commit}."));
    let options = DeployOptions {
        skip_database_update,
    };
    let status = world.deploy(host, &commit, options).await;
    // The server's own script says why, so this is only the verdict.
    if status != 0 {
        return failed(
            world,
            &format!("The server's deploy ended with status {status}."),
        );
    }
    Exit::Success
}
