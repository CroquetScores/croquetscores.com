//! The steps of `postgres_container_cli.feature`: the script that makes the Postgres container, run
//! as its own function against a Docker that is the scenario's own, which it can read, take the
//! container's name from, and make unavailable or slow to be ready. No Docker of the computer is
//! asked anything. Not a harness of cargo's: cucumber reads the feature and calls them, and there
//! are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::collections::BTreeMap;
use std::sync::Mutex;

use async_trait::async_trait;
use croquetscores_infrastructure::maintenance::Exit;
use croquetscores_infrastructure::postgres_container_cli::{
    CreateContainerWorld, Docker, DockerAnswer, DockerUnavailable, run_create_container,
};
use cucumber::{World, given, then, when};

/// What Docker was asked to make a container with.
#[derive(Debug, Clone)]
struct Made {
    args: Vec<String>,
    environment: BTreeMap<String, String>,
}

#[derive(Debug)]
struct ScenarioDocker {
    existing: Vec<String>,
    volumes: Vec<String>,
    unavailable: bool,
    /// What Docker says where it refuses to make the container.
    refusal: Option<String>,
    /// How many tries Postgres takes to be ready, or nothing where it never is.
    ready_on_try: Option<u32>,
    tries: Mutex<u32>,
    made: Mutex<Option<Made>>,
    /// How long each wait was, in milliseconds.
    waits: Mutex<Vec<u64>>,
    said: Mutex<Vec<String>>,
}

impl ScenarioDocker {
    fn reached(&self) -> Result<(), DockerUnavailable> {
        if self.unavailable {
            Err(DockerUnavailable)
        } else {
            Ok(())
        }
    }
}

#[async_trait]
impl Docker for ScenarioDocker {
    async fn containers(&self) -> Result<Vec<String>, DockerUnavailable> {
        self.reached().map(|()| self.existing.clone())
    }

    async fn volumes(&self) -> Result<Vec<String>, DockerUnavailable> {
        self.reached().map(|()| self.volumes.clone())
    }

    /// Runs `docker` with `args`, with `environment` added to its own: here, writes down what the
    /// container would be made with, or answers with the refusal the scenario gave.
    ///
    /// # Panics
    ///
    /// Where a lock on what was made has been poisoned by a panic while it was held.
    async fn run(
        &self,
        args: &[String],
        environment: &BTreeMap<String, String>,
    ) -> Result<DockerAnswer, DockerUnavailable> {
        if let Some(refusal) = &self.refusal {
            return Ok(DockerAnswer {
                exit_code: 125,
                output: refusal.clone(),
            });
        }
        *self.made.lock().expect("what was made") = Some(Made {
            args: args.to_vec(),
            environment: environment.clone(),
        });
        Ok(DockerAnswer {
            exit_code: 0,
            output: String::new(),
        })
    }

    /// Whether the Postgres of the container takes connections, which it does from the try the
    /// scenario said.
    ///
    /// # Panics
    ///
    /// Where a lock on the tries has been poisoned by a panic while it was held.
    async fn ready(&self, _name: &str, _username: &str) -> Result<bool, DockerUnavailable> {
        let mut tries = self.tries.lock().expect("the tries");
        *tries += 1;
        Ok(self.ready_on_try.is_some_and(|on| *tries >= on))
    }
}

#[async_trait]
impl CreateContainerWorld for ScenarioDocker {
    /// Waits that long, which here is only written down, so that a scenario need not wait.
    ///
    /// # Panics
    ///
    /// Where a lock on the waits has been poisoned by a panic while it was held.
    async fn wait(&self, milliseconds: u64) {
        self.waits.lock().expect("the waits").push(milliseconds);
    }

    /// Says `line`, which here is written down for the scenario to read.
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

#[derive(Debug, World)]
struct Containers {
    docker: ScenarioDocker,
    exit: Option<Exit>,
}

impl Default for Containers {
    fn default() -> Self {
        Self {
            docker: ScenarioDocker {
                existing: Vec::new(),
                volumes: Vec::new(),
                unavailable: false,
                refusal: None,
                ready_on_try: Some(1),
                tries: Mutex::new(0),
                made: Mutex::new(None),
                waits: Mutex::new(Vec::new()),
                said: Mutex::new(Vec::new()),
            },
            exit: None,
        }
    }
}

impl Containers {
    /// Everything the script said, a line to each thing.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn said(&self) -> String {
        self.docker.said.lock().expect("what was said").join("\n")
    }

    /// Holds that the script said `words`.
    ///
    /// # Panics
    ///
    /// Where it did not, or the lock on what was said has been poisoned by a panic while it was
    /// held.
    fn says(&self, words: &str) {
        let said = self.said();
        assert!(said.contains(words), "It said: {said}");
    }

    /// How the script ended.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet.
    fn exit(&self) -> Exit {
        self.exit.expect("The script was never run.")
    }

    /// What the container was made with.
    ///
    /// # Panics
    ///
    /// Where no container was made, or the lock on what was made, or on what was said, has been
    /// poisoned by a panic while it was held.
    fn made(&self) -> Made {
        self.docker
            .made
            .lock()
            .expect("what was made")
            .clone()
            .unwrap_or_else(|| panic!("No container was made. It said: {}", self.said()))
    }

    /// The values of an option Docker was given, as "--name", twice for "--env".
    ///
    /// # Panics
    ///
    /// As `made` does: where no container was made.
    fn values_of(&self, flag: &str) -> Vec<String> {
        let args = self.made().args;
        args.iter()
            .zip(args.iter().skip(1))
            .filter(|(each, _)| *each == flag)
            .map(|(_, value)| value.clone())
            .collect()
    }

    /// The image the container was made from, the last of what Docker was given.
    ///
    /// # Panics
    ///
    /// As `made` does, where no container was made, or where Docker was given nothing at all.
    fn image(&self) -> String {
        self.made().args.last().cloned().expect("an image")
    }
}

/// Split as a shell would a line with quoted words, so that a scenario writes what it would type.
fn words_of(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let (word, after) = match rest
            .strip_prefix('"')
            .and_then(|quoted| quoted.split_once('"'))
        {
            Some(found) => found,
            None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
        };
        words.push(word.to_owned());
        rest = after.trim_start();
    }
    words
}

#[given(expr = "a container called {string}")]
fn a_container_called(world: &mut Containers, name: String) {
    world.docker.existing.push(name);
}

#[given(expr = "a volume called {string}")]
fn a_volume_called(world: &mut Containers, name: String) {
    world.docker.volumes.push(name);
}

#[given(expr = "Docker cannot be reached")]
fn docker_cannot_be_reached(world: &mut Containers) {
    world.docker.unavailable = true;
}

#[given(expr = "Docker refuses to make the container, saying {string}")]
fn docker_refuses(world: &mut Containers, said: String) {
    world.docker.refusal = Some(said);
}

#[given(expr = "Postgres takes {int} tries to be ready")]
fn postgres_takes_so_many_tries(world: &mut Containers, tries: u32) {
    world.docker.ready_on_try = Some(tries);
}

#[given(expr = "Postgres is never ready")]
fn postgres_is_never_ready(world: &mut Containers) {
    world.docker.ready_on_try = None;
}

// A step is a step whatever keyword it is under, so this is the one, for the scenarios that run
// it and for the Background that does.
/// Runs the container script with `arguments`, split as a shell would split them.
///
/// # Panics
///
/// Where a lock of the scenario's Docker, on what was made, the tries, the waits or what was said,
/// has been poisoned by a panic while it was held.
#[given(expr = "the container script is run with {string}")]
#[when(expr = "the container script is run with {string}")]
async fn the_script_is_run_with(world: &mut Containers, arguments: String) {
    let args = words_of(&arguments);
    world.exit = Some(run_create_container(&args, &world.docker, &world.docker).await);
}

// What came of it

/// Checks the container script ended in failure.
///
/// # Panics
///
/// Where it ended in success or was never run, or where a lock on what was said has been poisoned
/// by a panic while it was held.
#[then(expr = "the container script exits with failure")]
fn exits_with_failure(world: &mut Containers) {
    assert_eq!(world.exit(), Exit::Failure, "It said: {}", world.said());
}

/// Checks the container script ended in success.
///
/// # Panics
///
/// Where it ended in failure or was never run, or where a lock on what was said has been poisoned
/// by a panic while it was held.
#[then(expr = "the container script exits with success")]
fn exits_with_success(world: &mut Containers) {
    assert_eq!(world.exit(), Exit::Success, "It said: {}", world.said());
}

/// Checks the container script was run and made no container.
///
/// # Panics
///
/// Where it was never run, where a container was made, or where a lock on what was made has been
/// poisoned by a panic while it was held.
#[then(expr = "no container was made")]
fn no_container_was_made(world: &mut Containers) {
    let _ = world.exit();
    assert!(world.docker.made.lock().expect("what was made").is_none());
}

/// Checks the container script said `what` is needed.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the container script says the (name|username|password|port) is needed$")]
fn says_it_is_needed(world: &mut Containers, what: String) {
    world.says(&format!("The {what} is needed"));
}

/// Checks the container script said there is a container called `name` already.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container script says there is a container called {string} already")]
fn says_there_is_a_container_already(world: &mut Containers, name: String) {
    world.says(&format!("There is a container called {name} already"));
}

/// Checks one container was made, called `name`.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was given no name,
/// another, or more than one.
#[then(expr = "a container called {string} was made")]
fn a_container_was_made(world: &mut Containers, name: String) {
    assert_eq!(world.values_of("--name"), [name]);
}

/// Checks the container was made from the image `image`.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where Docker was given
/// nothing, or it was made from another image.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container was made from {string}")]
fn was_made_from(world: &mut Containers, image: String) {
    assert_eq!(world.image(), image);
}

/// Checks the container was made from the Postgres image that `compose.yaml` names.
///
/// # Panics
///
/// Where `compose.yaml` cannot be read or names no Postgres image, or where the container was made
/// from another image. Also as `Containers::made` does, where no container was made.
#[then(expr = "the container was made from the image compose.yaml names")]
fn was_made_from_the_image_compose_names(world: &mut Containers) {
    // Read from the file itself, so that the two cannot be bumped apart: the script's image and
    // the one a developer's db:up starts are one Postgres.
    let compose = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../compose.yaml"
    ))
    .expect("compose.yaml");
    let image = compose
        .lines()
        .find_map(|line| line.trim().strip_prefix("image:"))
        .map(str::trim)
        .filter(|image| image.starts_with("postgres:"))
        .expect("compose.yaml names no Postgres image.");
    assert_eq!(world.image(), image);
}

/// Checks the container script said there is a volume called `name` from an earlier Postgres.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the container script says there is a volume called {string} from an earlier Postgres"
)]
fn says_there_is_an_earlier_volume(world: &mut Containers, name: String) {
    world.says(&format!("volume called {name} from an earlier Postgres"));
}

/// Checks the container script said the volume is not used.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says the volume is not used")]
fn says_the_volume_is_not_used(world: &mut Containers) {
    world.says("does not use it");
}

/// Checks the container script was run and said nothing of a volume.
///
/// # Panics
///
/// Where it was never run, where it mentioned a volume, or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the container script does not mention a volume")]
fn does_not_mention_a_volume(world: &mut Containers) {
    let (_, said) = (world.exit(), world.said());
    assert!(!said.contains("volume called"), "It said: {said}");
}

/// Checks the container was made to run in the background.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was not made with
/// `--detach`.
#[then(expr = "the container was made to run in the background")]
fn was_made_to_run_in_the_background(world: &mut Containers) {
    assert!(world.made().args.contains(&"--detach".to_owned()));
}

/// Checks the container keeps its data in the volume `volume`.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was given another
/// volume, or more than one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container keeps its data in the volume {string}")]
fn keeps_its_data_in_the_volume(world: &mut Containers, volume: String) {
    assert_eq!(
        world.values_of("--volume"),
        [format!("{volume}:/var/lib/postgresql")]
    );
}

/// Checks the container was made to start again unless it was stopped.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was given another
/// restart policy, or none.
#[then(expr = "the container was made to start again unless it was stopped")]
fn was_made_to_start_again(world: &mut Containers) {
    assert_eq!(world.values_of("--restart"), ["unless-stopped"]);
}

/// Checks the container is published on `port` of this computer's own address only.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was published
/// otherwise.
#[then(expr = "the container is reached on port {int} of this computer only")]
fn is_reached_on_this_computer_only(world: &mut Containers, port: u16) {
    assert_eq!(
        world.values_of("--publish"),
        [format!("127.0.0.1:{port}:5432")]
    );
}

/// Checks the container was given `user` as its Postgres user.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was not.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container's Postgres user is {string}")]
fn the_postgres_user_is(world: &mut Containers, user: String) {
    assert!(
        world
            .values_of("--env")
            .contains(&format!("POSTGRES_USER={user}"))
    );
}

/// Checks the container was given `database` as its database.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was not.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container's database is {string}")]
fn the_database_is(world: &mut Containers, database: String) {
    assert!(
        world
            .values_of("--env")
            .contains(&format!("POSTGRES_DB={database}"))
    );
}

/// Checks the container was given `password` as its Postgres password, in its environment.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where it was given another,
/// or none.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container's Postgres password is {string}")]
fn the_postgres_password_is(world: &mut Containers, password: String) {
    assert_eq!(
        world.made().environment.get("POSTGRES_PASSWORD"),
        Some(&password)
    );
}

/// Checks no argument Docker was given holds the password, and that the password is named for
/// Docker to read from the environment.
///
/// # Panics
///
/// As `Containers::made` does, where no container was made; otherwise where an argument holds the
/// password, or the password is not named.
#[then(expr = "the password is not on Docker's command line")]
fn the_password_is_not_on_the_command_line(world: &mut Containers) {
    assert!(
        world
            .made()
            .args
            .iter()
            .all(|each| !each.contains("secret"))
    );
    // Named so that Docker reads it from the environment.
    assert!(
        world
            .values_of("--env")
            .contains(&"POSTGRES_PASSWORD".to_owned())
    );
}

/// Checks the container script said Postgres is ready.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says Postgres is ready")]
fn says_postgres_is_ready(world: &mut Containers) {
    world.says("Postgres is ready.");
}

/// Checks the container script said Postgres was not ready.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says Postgres was not ready")]
fn says_postgres_was_not_ready(world: &mut Containers) {
    world.says("Postgres was not ready");
}

/// Checks the container script said to look at the container's logs.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says to look at the container's logs")]
fn says_to_look_at_the_logs(world: &mut Containers) {
    world.says("docker logs my-postgres");
}

/// Checks the container script waited `times` times.
///
/// # Panics
///
/// Where it waited another number of times, or where a lock on the waits has been poisoned by a
/// panic while it was held.
#[then(expr = "the container script waited {int} times")]
fn waited_so_many_times(world: &mut Containers, times: usize) {
    assert_eq!(world.docker.waits.lock().expect("the waits").len(), times);
}

/// Checks the container script waited once, for `milliseconds`.
///
/// # Panics
///
/// Where it waited otherwise, or where a lock on the waits has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script waited {int} milliseconds")]
fn waited_so_long(world: &mut Containers, milliseconds: u64) {
    assert_eq!(
        *world.docker.waits.lock().expect("the waits"),
        [milliseconds]
    );
}

/// Checks the container script said the address is `address`.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container script says the address is {string}")]
fn says_the_address_is(world: &mut Containers, address: String) {
    world.says(&format!("The address is: {address}"));
}

/// Checks the container script said how to migrate the database.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says how to migrate the database")]
fn says_how_to_migrate(world: &mut Containers) {
    world.says("npm run db:migrate");
}

/// Checks the container script said Docker could not be reached.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[then(expr = "the container script says Docker could not be reached")]
fn says_docker_could_not_be_reached(world: &mut Containers) {
    world.says("Docker could not be reached");
}

/// Checks the container script said `words`.
///
/// # Panics
///
/// Where it did not say so, or where a lock on what was said has been poisoned by a panic while it
/// was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the container script says {string}")]
fn says(world: &mut Containers, words: String) {
    world.says(&words);
}

/// Checks the container script was run and did not say the password.
///
/// # Panics
///
/// Where it was never run, where it said the password, or where a lock on what was said has been
/// poisoned by a panic while it was held.
#[then(expr = "the container script does not say the password")]
fn does_not_say_the_password(world: &mut Containers) {
    let (_, said) = (world.exit(), world.said());
    assert!(!said.contains("secret"), "It said: {said}");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Containers::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/infrastructure/postgres_container_cli.feature"
            )),
    );
}
