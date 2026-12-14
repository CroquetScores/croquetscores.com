//! `npm run db:create-container -- --name my-postgres --username sam --password ... --port 5433`:
//! makes a Postgres container, kept for the long run (`postgres_container_cli.feature`), as
//! `scripts/create-postgres-container.mjs` does for the TypeScript site.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::collections::BTreeMap;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_infrastructure::postgres_container_cli::{
    CreateContainerWorld, Docker, DockerAnswer, DockerUnavailable, run_create_container,
};

#[path = "support/mod.rs"]
mod support;

struct DockerOfTheComputer;

impl DockerOfTheComputer {
    // Runs docker and answers how it ended and what it said. A docker that is not installed is a
    // Docker that cannot be reached, which is said as that and not as a failure of what was asked
    // of it.
    fn docker(
        args: &[String],
        environment: &BTreeMap<String, String>,
    ) -> Result<DockerAnswer, DockerUnavailable> {
        let output = Command::new("docker")
            .args(args)
            .envs(environment)
            .stdin(Stdio::null())
            .output()
            .map_err(|_| DockerUnavailable)?;
        let mut said = String::from_utf8_lossy(&output.stdout).into_owned();
        said.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok(DockerAnswer {
            exit_code: output.status.code().unwrap_or(1),
            output: said,
        })
    }

    // The names a listing gives, one to a line. A daemon that is not running answers with
    // failure, which is a Docker that cannot be reached.
    fn names(args: &[&str]) -> Result<Vec<String>, DockerUnavailable> {
        let args: Vec<String> = args.iter().map(|&arg| arg.to_owned()).collect();
        let answer = Self::docker(&args, &BTreeMap::new())?;
        if answer.exit_code != 0 {
            return Err(DockerUnavailable);
        }
        Ok(answer
            .output
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect())
    }
}

#[async_trait]
impl Docker for DockerOfTheComputer {
    async fn containers(&self) -> Result<Vec<String>, DockerUnavailable> {
        Self::names(&["ps", "--all", "--format", "{{.Names}}"])
    }

    async fn volumes(&self) -> Result<Vec<String>, DockerUnavailable> {
        Self::names(&["volume", "ls", "--format", "{{.Name}}"])
    }

    async fn run(
        &self,
        args: &[String],
        environment: &BTreeMap<String, String>,
    ) -> Result<DockerAnswer, DockerUnavailable> {
        Self::docker(args, environment)
    }

    async fn ready(&self, name: &str, username: &str) -> Result<bool, DockerUnavailable> {
        let args = ["exec", name, "pg_isready", "--username", username].map(str::to_owned);
        Ok(Self::docker(&args, &BTreeMap::new())?.exit_code == 0)
    }
}

struct Computer;

#[async_trait]
impl CreateContainerWorld for Computer {
    async fn wait(&self, milliseconds: u64) {
        tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    }

    fn say(&self, line: &str) {
        support::say(line);
    }
}

fn main() -> ExitCode {
    let exit = support::runtime().block_on(run_create_container(
        &support::arguments(),
        &DockerOfTheComputer,
        &Computer,
    ));
    support::exit_code(exit)
}
