//! `npm run deploy`, `npm run deploy -- my-branch` and `npm run deploy -- origin/my-branch`, each of
//! which may be given `--skip-database-update`: has the server put up a commit, from the
//! administrator's own computer (`deploy_cli.feature`), as `scripts/deploy.mjs` does for the
//! TypeScript site. The server's own script does the work and is given the commit only
//! (deploying.md section 8); this chooses which, and checks the server will be able to get it. Not
//! to be confused with `scripts/deploy.sh`, which is that script, and is why this is not called
//! `croquetscores-deploy`, the name it is installed under on the server.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::{Command, ExitCode};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_infrastructure::deploy_cli::{DeployOptions, DeployWorld, run_deploy};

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

struct Computer;

#[async_trait]
impl DeployWorld for Computer {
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
    // as the TypeScript script stops where git throws, rather than telling the administrator to
    // push a commit GitHub may already have. The script's world can answer only yes or no, so the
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

    // The administrator's own key, as they sign in to the server by hand (server-setup.md), so the
    // server's script is named in full: the key the workflow uses runs it without being asked, and
    // this one does not.
    async fn deploy(&self, host: &str, commit: &str, options: DeployOptions) -> i32 {
        let mut args = vec![
            "-o".to_owned(),
            "ServerAliveInterval=30".to_owned(),
            format!("deploy@{host}"),
            "/usr/local/bin/croquetscores-deploy".to_owned(),
            commit.to_owned(),
        ];
        if options.skip_database_update {
            args.push("--skip-database-update".to_owned());
        }
        support::run_attached("ssh", &args)
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    let host = support::setting("DEPLOY_SSH_HOST");
    let exit = support::runtime().block_on(run_deploy(
        &support::arguments(),
        host.as_deref(),
        &Computer,
    ));
    support::exit_code(exit)
}
