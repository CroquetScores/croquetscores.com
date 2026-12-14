//! `npm run deploy`, `npm run deploy -- my-branch` and `npm run deploy -- origin/my-branch`, each of
//! which may be given `--skip-database-update`: has GitHub's Deploy workflow put a commit up on the
//! server, from the administrator's own computer (`deploy_cli.feature`). The workflow builds the
//! Rust programs for the commit and hands both to the server's own script (deploying.md sections 8
//! and 9); this chooses the commit, starts the workflow with GitHub's command line, signed in as
//! the administrator, and follows the run to its end. Not to be confused with `scripts/deploy.sh`,
//! which is the server's script, and is why this is not called `croquetscores-deploy`, the name
//! that script is installed under on the server.

use std::io::ErrorKind;
use std::process::{Command, ExitCode};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::deploy_cli::{
    DeployOptions, DeployWorld, GitHubCli, RunEnd, WorkflowRun, run_deploy,
};

#[path = "support/mod.rs"]
mod support;

// Asks git and gives what it wrote, or nothing where it failed or could not be run.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The repository whose production environment holds the server's key. Named, rather than left
/// to GitHub's command line to work out from the checkout's remotes, so that a checkout with more
/// than one, such as a fork beside this, cannot start the workflow somewhere else or stop to ask
/// which.
const REPOSITORY: &str = "CroquetScores/croquetscores.com";

/// The workflow's file, by which GitHub names it.
const WORKFLOW: &str = "deploy.yml";

/// Runs GitHub's command line with `args`, and gives what it wrote, or the reason where it failed
/// or could not be run.
fn gh(args: &[&str]) -> Result<String, Failure> {
    let output = Command::new("gh")
        .args(args)
        .output()
        .map_err(|failure| -> Failure { format!("gh could not be run: {failure}").into() })?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
    // gh says what went wrong on its error stream, and GitHub's own answer, where there was one,
    // on its output: both are given, since either may be the one that says why.
    let said = [&output.stderr, &output.stdout]
        .iter()
        .map(|bytes| String::from_utf8_lossy(bytes).trim().to_owned())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    Err(said.into())
}

struct Computer;

#[async_trait]
impl DeployWorld for Computer {
    // Asked of github.com alone, so that a sign-in to another host that has lapsed does not stop a
    // deploy that does not need it.
    async fn github_cli(&self) -> GitHubCli {
        match Command::new("gh")
            .args(["auth", "status", "--hostname", "github.com"])
            .output()
        {
            Ok(output) if output.status.success() => GitHubCli::Ready,
            Ok(_) => GitHubCli::NotSignedIn,
            Err(failure) if failure.kind() == ErrorKind::NotFound => GitHubCli::NotInstalled,
            // Found and not to be run, which installing it again is the likeliest cure for. The
            // reason is said too, since it may be something else.
            Err(failure) => {
                eprintln!("gh could not be run: {failure}");
                GitHubCli::NotInstalled
            }
        }
    }

    async fn fetch(&self) -> Result<(), Failure> {
        let output = Command::new("git")
            .args(["fetch", "--quiet", "origin"])
            .output()
            .map_err(|failure| -> Failure { format!("git could not be run: {failure}").into() })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr)
                .trim()
                .to_owned()
                .into())
        }
    }

    async fn resolve(&self, reference: &str) -> Option<String> {
        git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{reference}^{{commit}}"),
        ])
    }

    // A git that fails is not an answer that the commit is only here: the run stops and says why,
    // rather than telling the administrator to push a commit GitHub may already have. The script's world can answer only yes or no, so the
    // program ends here.
    async fn on_github(&self, commit: &str) -> bool {
        let output = Command::new("git")
            .args([
                "branch",
                "--remotes",
                "--contains",
                commit,
                "--list",
                "origin/*",
            ])
            .output();
        match output {
            Ok(output) if output.status.success() => {
                !String::from_utf8_lossy(&output.stdout).trim().is_empty()
            }
            Ok(output) => {
                eprintln!(
                    "git could not say whether GitHub has the commit: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
                std::process::exit(1)
            }
            Err(failure) => {
                eprintln!("git could not be run: {failure}");
                std::process::exit(1)
            }
        }
    }

    // Through GitHub's API rather than `gh workflow run`, which says the run's address only in
    // words meant for a person and only in newer versions of gh. Asked with return_run_details, the
    // API answers with the run it started, so it is that run that is followed, and not whichever
    // run of the workflow was started last, which may be somebody else's. Every input is sent as
    // text, as the Actions page sends them; the workflow reads "true" as its boolean.
    async fn start_workflow(
        &self,
        from: &str,
        commit: &str,
        options: DeployOptions,
    ) -> Result<WorkflowRun, Failure> {
        let answer = gh(&[
            "api",
            "--method",
            "POST",
            &format!("repos/{REPOSITORY}/actions/workflows/{WORKFLOW}/dispatches"),
            "-f",
            &format!("ref={from}"),
            "-f",
            &format!("inputs[commit]={commit}"),
            "-f",
            &format!(
                "inputs[skip-database-update]={}",
                options.skip_database_update
            ),
            "-F",
            "return_run_details=true",
        ])?;
        let answer: serde_json::Value = serde_json::from_str(&answer).map_err(|failure| -> Failure {
            format!("GitHub did not say which run it started ({failure}). Look for it on the Actions page.").into()
        })?;
        let id = answer["workflow_run_id"].as_u64();
        let address = answer["html_url"].as_str();
        match (id, address) {
            (Some(id), Some(address)) => Ok(WorkflowRun {
                id,
                address: address.to_owned(),
            }),
            _ => Err(format!(
                "GitHub did not say which run it started, answering {answer}. Look for it on the Actions page."
            )
            .into()),
        }
    }

    // Watched on this terminal, so that the administrator sees each job and step as it goes, and
    // then asked how it ended rather than taking the watch's own status for it: a watch that stops
    // because the connection dropped ends in failure too, while the run goes on.
    async fn follow(&self, run: &WorkflowRun) -> RunEnd {
        let id = run.id.to_string();
        support::run_attached(
            "gh",
            &[
                "run".to_owned(),
                "watch".to_owned(),
                id.clone(),
                "--repo".to_owned(),
                REPOSITORY.to_owned(),
                "--exit-status".to_owned(),
            ],
        );
        match gh(&[
            "run",
            "view",
            &id,
            "--repo",
            REPOSITORY,
            "--json",
            "status,conclusion",
            "--jq",
            ".status + \" \" + .conclusion",
        ]) {
            Ok(ended) if ended == "completed success" => RunEnd::Success,
            // Said, since a run cancelled because a newer deploy took its place is not one whose
            // log says what went wrong.
            Ok(ended) if ended.starts_with("completed") => {
                eprintln!(
                    "The run ended as {}.",
                    ended.trim_start_matches("completed").trim()
                );
                RunEnd::Failure
            }
            Ok(ended) => {
                eprintln!("The run had not ended when it stopped being followed: {ended}");
                RunEnd::NotFollowed
            }
            Err(failure) => {
                eprintln!("How the run ended could not be asked: {failure}");
                RunEnd::NotFollowed
            }
        }
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    let exit = support::runtime().block_on(run_deploy(&support::arguments(), &Computer));
    support::exit_code(exit)
}
