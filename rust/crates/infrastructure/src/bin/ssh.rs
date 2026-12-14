//! `npm run ssh`: signs the administrator in to the server from their own computer, at the address
//! the deploy script uses (`ssh_cli.feature`), as `scripts/ssh.mjs` does for the TypeScript site.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;

use async_trait::async_trait;
use croquetscores_infrastructure::ssh_cli::{SshWorld, run_ssh};

#[path = "support/mod.rs"]
mod support;

struct Computer;

#[async_trait]
impl SshWorld for Computer {
    // The administrator's own key, as they sign in by hand. The stay-alive is the deploy script's
    // too, so that a long quiet session is not dropped.
    async fn sign_in(&self, account: &str, host: &str) -> i32 {
        support::run_attached(
            "ssh",
            &[
                "-o".to_owned(),
                "ServerAliveInterval=30".to_owned(),
                format!("{account}@{host}"),
            ],
        )
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    let host = support::setting("DEPLOY_SSH_HOST");
    let status = support::runtime().block_on(run_ssh(host.as_deref(), &Computer));
    support::exit_code_of_status(status)
}
