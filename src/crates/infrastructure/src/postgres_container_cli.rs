//! Making a Postgres container, kept for the long run (`postgres_container_cli.feature`). For
//! whatever wants a Postgres of its own on this computer, and not for any one thing.
//!
//! All it ever asks Docker to do is list what there is, make one container, and ask whether the
//! Postgres in it is ready. It stops, removes and replaces nothing.

use std::collections::BTreeMap;
use std::fmt;

use async_trait::async_trait;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::maintenance::Exit;

/// What Docker answered a command with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockerAnswer {
    /// Its exit code.
    pub exit_code: i32,
    /// What it wrote.
    pub output: String,
}

/// Docker could not be reached at all: not installed, or not running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockerUnavailable;

impl fmt::Display for DockerUnavailable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Docker could not be reached.")
    }
}

impl std::error::Error for DockerUnavailable {}

/// What the script asks of Docker.
#[async_trait]
pub trait Docker: Send + Sync {
    /// The name of every container there is, running or not.
    async fn containers(&self) -> Result<Vec<String>, DockerUnavailable>;

    /// The name of every volume there is, in use or not.
    async fn volumes(&self) -> Result<Vec<String>, DockerUnavailable>;

    /// Runs `docker` with `args`, with `environment` added to its own. Where the arguments name
    /// a variable without a value, as `--env POSTGRES_PASSWORD` does, Docker reads it from there,
    /// which is how a password is given without being on a command line anybody can read.
    async fn run(
        &self,
        args: &[String],
        environment: &BTreeMap<String, String>,
    ) -> Result<DockerAnswer, DockerUnavailable>;

    /// Whether the Postgres of the container takes connections as `username`.
    async fn ready(&self, name: &str, username: &str) -> Result<bool, DockerUnavailable>;
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait CreateContainerWorld: Send + Sync {
    /// Waits that long, so that a scenario need not.
    async fn wait(&self, milliseconds: u64);

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

// The image the site is developed against (compose.yaml), so that what is kept in it is kept by
// the Postgres the site's migrations are written for.
const MAJOR_VERSION: u32 = 18;
// Postgres takes a few seconds to be ready on a computer that has not run it before, and a minute
// is long enough to say something is wrong.
const TRIES: u32 = 30;
const BETWEEN_TRIES: u64 = 2000;

const FLAGS: [&str; 4] = ["--name", "--username", "--password", "--port"];

const USAGE: &str = "Usage: db:create-container --name <name> --username <username> --password <password> --port <port>";

// What Docker takes as a container's name.
fn is_a_container_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || "_.-".contains(each))
}

// A name Postgres takes without quoting it, which is how it is written into the address.
fn is_a_user_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || each == '_')
}

// Written out as digits, and nothing else that a number may be written as.
fn port_of(text: &str) -> Option<u16> {
    if text.is_empty() || !text.bytes().all(|each| each.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|port| *port >= 1)
}

// Each flag given once, with a value. Anything else is refused, so that a flag that does nothing
// is never taken for one that did.
fn flags_of(args: &[String]) -> Option<BTreeMap<&str, &str>> {
    let mut given = BTreeMap::new();
    for pair in args.chunks(2) {
        let flag = pair[0].as_str();
        if !FLAGS.contains(&flag) || given.contains_key(flag) {
            return None;
        }
        given.insert(flag, pair.get(1).map_or("", String::as_str));
    }
    Some(given)
}

// What an address spells out of a password: everything but letters, digits and the marks that
// mean nothing in one, as the TypeScript site writes it.
const SPELT_OUT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

struct Asked<'a> {
    name: &'a str,
    username: &'a str,
    password: &'a str,
    port: u16,
}

fn refuse(world: &dyn CreateContainerWorld, lines: &[&str]) -> Exit {
    for line in lines {
        world.say(line);
    }
    Exit::Failure
}

// Makes the container and waits for its Postgres, and answers with how the script ends where it
// ends here, and with nothing where it goes on to say the address.
async fn make(
    asked: &Asked<'_>,
    docker: &dyn Docker,
    world: &dyn CreateContainerWorld,
) -> Result<Option<Exit>, DockerUnavailable> {
    let Asked {
        name,
        username,
        password,
        port,
    } = *asked;
    // What an earlier script named the volume, before it was named for the version. It is not
    // used and not touched, and said, because somebody who made a container before will find this
    // one empty and think what they kept is gone.
    let earlier_volume = format!("{name}-data");

    if docker.containers().await?.iter().any(|each| each == name) {
        return Ok(Some(refuse(
            world,
            &[&format!(
                "There is a container called {name} already. It is left as it is."
            )],
        )));
    }
    let earlier_volume_is_there = docker.volumes().await?.contains(&earlier_volume);

    let args = [
        "run",
        "--detach",
        "--name",
        name,
        "--restart",
        "unless-stopped",
        // This computer only: a database of everything the website knows is not for the network.
        "--publish",
        &format!("127.0.0.1:{port}:5432"),
        // A volume of its own, so that removing the container and making it again does not lose
        // what was kept. At /var/lib/postgresql and not .../data, which was right up to Postgres
        // 17: from 18 the image keeps its data in a folder named for the version beneath it, and
        // a volume at the old place is not where it writes, so it would be an anonymous volume
        // that is lost with the container that kept the data. Named for the version too, so that
        // a volume made for 17 is not mounted for 18, where its files would sit loose and
        // Postgres would start an empty database beside them without a word. It is left as it is.
        "--volume",
        &format!("{name}-{MAJOR_VERSION}-data:/var/lib/postgresql"),
        "--env",
        &format!("POSTGRES_USER={username}"),
        "--env",
        &format!("POSTGRES_DB={username}"),
        "--env",
        "POSTGRES_PASSWORD",
        &format!("postgres:{MAJOR_VERSION}-alpine"),
    ]
    .map(str::to_owned);
    let environment = BTreeMap::from([("POSTGRES_PASSWORD".to_owned(), password.to_owned())]);
    let made = docker.run(&args, &environment).await?;
    if made.exit_code != 0 {
        // Said without the password, wherever it came from: what Docker says of its own failure
        // may name what it was given.
        let why = made.output.trim().replace(password, "(the password)");
        return Ok(Some(refuse(
            world,
            &["Docker could not make the container.", &why],
        )));
    }
    world.say(&format!("Made the container {name}."));

    let mut attempt = 1;
    while !docker.ready(name, username).await? {
        if attempt >= TRIES {
            return Ok(Some(refuse(
                world,
                &[
                    "Postgres was not ready after a minute, and the container is left.",
                    &format!("See why with: docker logs {name}"),
                ],
            )));
        }
        world.wait(BETWEEN_TRIES).await;
        attempt += 1;
    }
    world.say("Postgres is ready.");
    if earlier_volume_is_there {
        world.say(&format!(
            "There is a volume called {earlier_volume} from an earlier Postgres, with its data in it. This container does not use it."
        ));
    }
    Ok(None)
}

/// The script's work, with the arguments as the command line gives them: makes the container,
/// waits for Postgres to take connections, and says the address to reach it by.
pub async fn run_create_container(
    args: &[String],
    docker: &dyn Docker,
    world: &dyn CreateContainerWorld,
) -> Exit {
    let Some(given) = flags_of(args) else {
        return refuse(world, &[USAGE]);
    };
    let value_of = |flag: &str| given.get(flag).copied().unwrap_or_default();

    let mut missing = Vec::new();
    for (flag, what) in [
        ("--name", "The name is needed: --name <name>."),
        (
            "--username",
            "The username is needed: --username <username>.",
        ),
        (
            "--password",
            "The password is needed: --password <password>.",
        ),
        ("--port", "The port is needed: --port <port>."),
    ] {
        if value_of(flag).is_empty() {
            missing.push(what);
        }
    }
    if !missing.is_empty() {
        missing.push(USAGE);
        return refuse(world, &missing);
    }

    let (name, username, password) = (
        value_of("--name"),
        value_of("--username"),
        value_of("--password"),
    );
    if !is_a_container_name(name) {
        return refuse(
            world,
            &[
                "The name is not one Docker takes: letters, digits, underscores, dots and hyphens, beginning with a letter or digit.",
            ],
        );
    }
    if !is_a_user_name(username) {
        return refuse(
            world,
            &[
                "The username is not one to use unquoted: letters, digits and underscores, not beginning with a digit.",
            ],
        );
    }
    let Some(port) = port_of(value_of("--port")) else {
        return refuse(world, &["The port is a whole number from 1 to 65535."]);
    };

    let asked = Asked {
        name,
        username,
        password,
        port,
    };
    match make(&asked, docker, world).await {
        Ok(Some(exit)) => return exit,
        Ok(None) => {}
        Err(DockerUnavailable) => {
            return refuse(
                world,
                &["Docker could not be reached. Is it installed, and running?"],
            );
        }
    }

    world.say(&format!(
        "The address is: postgres://{username}:{}@127.0.0.1:{port}/{username}",
        utf8_percent_encode(password, SPELT_OUT)
    ));
    world.say(
        "It is empty. To give it the site's tables, set DATABASE_URL to the address and run npm run db:migrate.",
    );
    Exit::Success
}
