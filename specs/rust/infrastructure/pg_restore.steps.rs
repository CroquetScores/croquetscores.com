// The steps of pg_restore.feature: pg_restore asked to put a file's tables into a database, over a
// program runner that is the scenario's own, so that what is asked of it and what is made of its
// answer are read and no pg_restore is run. Not a harness of cargo's: cucumber reads the feature
// and calls them, and there are no tests besides (AI.md section 1).
#[path = "../infrastructure/support/programs.rs"]
mod programs;

use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::pg_dump::Program;
use croquetscores_infrastructure::pg_restore::{
    PgRestoreRequest, pg_restore_program_for, run_pg_restore,
};
use cucumber::{World, given, then, when};
use programs::{ScenarioPrograms, argument_after};

#[derive(World)]
struct Restoring {
    address: String,
    // Where the settings say pg_dump is, where they say.
    pg_dump: Option<String>,
    programs: ScenarioPrograms,
    // How asking ended, once pg_restore has been asked.
    ended: Option<Result<(), Refused>>,
}

impl Default for Restoring {
    fn default() -> Self {
        Self {
            address: "postgres://postgres:secret-word@localhost:5432/restored".to_owned(),
            pg_dump: None,
            programs: ScenarioPrograms::default(),
            ended: None,
        }
    }
}

impl std::fmt::Debug for Restoring {
    // Not the address, which holds a password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Restoring")
    }
}

impl Restoring {
    /// The one program that was asked for.
    ///
    /// # Panics
    ///
    /// As `ScenarioPrograms::asked` does: where no program was asked for, or the lock on what was
    /// asked has been poisoned by a panic while it was held.
    fn asked(&self) -> Program {
        self.programs.asked()
    }

    /// What the program was given after `flag`, if it was given `flag`.
    ///
    /// # Panics
    ///
    /// As `ScenarioPrograms::asked` does: where no program was asked for, or the lock on what was
    /// asked has been poisoned by a panic while it was held.
    fn after(&self, flag: &str) -> Option<String> {
        argument_after(&self.asked(), flag)
    }

    /// How the restore ended.
    ///
    /// # Panics
    ///
    /// Where `pg_restore` was never asked to restore.
    fn ended(&self) -> &Result<(), Refused> {
        self.ended
            .as_ref()
            .expect("pg_restore was never asked to restore.")
    }

    /// What the restore was refused with.
    ///
    /// # Panics
    ///
    /// Where `pg_restore` was never asked to restore, or nothing was refused.
    fn refusal(&self) -> &Refused {
        self.ended().as_ref().expect_err("Nothing was refused.")
    }
}

#[given(expr = "the restored database is at {string}")]
fn the_restored_database_is_at(world: &mut Restoring, address: String) {
    world.address = address;
}

// What is between the quotation marks is taken as it is written, backslashes included.
#[given(regex = r#"^pg_dump is named "(.*)"$"#)]
fn pg_dump_is_named(world: &mut Restoring, name: String) {
    world.pg_dump = Some(name);
}

#[given(expr = "pg_restore ends in success")]
fn ends_in_success(world: &mut Restoring) {
    world.programs.ends_in_success();
}

#[given(expr = "pg_restore ends in failure saying {string}")]
fn ends_in_failure(world: &mut Restoring, said: String) {
    world.programs.ends_in_failure(&said);
}

#[given(expr = "there is no pg_restore on the computer")]
fn there_is_no_pg_restore(world: &mut Restoring) {
    world.programs.is_not_there();
}

#[when(regex = r#"^pg_restore is asked to restore "(.*)"$"#)]
async fn asked_to_restore(world: &mut Restoring, file: String) {
    let request = PgRestoreRequest {
        address: world.address.clone(),
        file,
        program: pg_restore_program_for(world.pg_dump.as_deref()),
    };
    world.ended = Some(run_pg_restore(&request, &world.programs).await);
}

#[then(expr = "pg_restore is asked for the data only")]
fn asked_for_the_data_only(world: &mut Restoring) {
    assert!(world.asked().args.contains(&"--data-only".to_owned()));
}

#[then(expr = "pg_restore is asked for no owners")]
fn asked_for_no_owners(world: &mut Restoring) {
    assert!(world.asked().args.contains(&"--no-owner".to_owned()));
}

#[then(expr = "pg_restore is asked to stop at the first error")]
fn asked_to_stop_at_the_first_error(world: &mut Restoring) {
    assert!(world.asked().args.contains(&"--exit-on-error".to_owned()));
}

#[then(expr = "pg_restore is asked never to prompt for a password")]
fn asked_never_to_prompt(world: &mut Restoring) {
    assert!(world.asked().args.contains(&"--no-password".to_owned()));
}

#[then(regex = r#"^the last argument to pg_restore is "(.*)"$"#)]
fn the_last_argument_is(world: &mut Restoring, file: String) {
    assert_eq!(world.asked().args.last(), Some(&file));
}

#[then(expr = "pg_restore is asked for the database {string}")]
fn asked_for_the_database(world: &mut Restoring, database: String) {
    assert_eq!(world.after("--dbname"), Some(database));
}

#[then(expr = "pg_restore is asked for the host {string}")]
fn asked_for_the_host(world: &mut Restoring, host: String) {
    assert_eq!(world.after("--host"), Some(host));
}

#[then(expr = "pg_restore is asked for the port {string}")]
fn asked_for_the_port(world: &mut Restoring, port: String) {
    assert_eq!(world.after("--port"), Some(port));
}

#[then(expr = "pg_restore is asked for the user {string}")]
fn asked_for_the_user(world: &mut Restoring, user: String) {
    assert_eq!(world.after("--username"), Some(user));
}

#[then(expr = "pg_restore's environment has the password {string}")]
fn the_environment_has_the_password(world: &mut Restoring, password: String) {
    assert_eq!(world.asked().env.get("PGPASSWORD"), Some(&password));
}

#[then(expr = "none of pg_restore's arguments has the text {string}")]
fn none_of_the_arguments_has(world: &mut Restoring, text: String) {
    for each in world.asked().args {
        assert!(!each.contains(&text), "The argument {each} has it.");
    }
}

#[then(regex = r#"^pg_restore was run as "(.*)"$"#)]
fn was_run_as(world: &mut Restoring, program: String) {
    assert_eq!(world.asked().command, program);
}

#[then(expr = "pg_restore was not run")]
fn was_not_run(world: &mut Restoring) {
    // Made sure of first, that it was asked at all.
    let _ = world.ended();
    assert!(
        world
            .programs
            .asked
            .lock()
            .expect("what was asked")
            .is_empty(),
        "pg_restore was run."
    );
}

#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Restoring, code: String) {
    assert_eq!(world.refusal().code(), code);
}

#[then(expr = "the refusal of pg_restore says {string}")]
fn the_refusal_says(world: &mut Restoring, words: String) {
    let said = world.refusal().message();
    assert!(said.contains(&words), "It says: {said}");
}

#[then(expr = "the refusal of pg_restore does not say {string}")]
fn the_refusal_does_not_say(world: &mut Restoring, words: String) {
    let said = world.refusal().message();
    assert!(!said.contains(&words), "It says: {said}");
}

#[then(expr = "pg_restore was not refused")]
fn was_not_refused(world: &mut Restoring) {
    if let Err(refused) = world.ended() {
        panic!("It was refused with {}.", refused.code());
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Restoring::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/infrastructure/pg_restore.feature"
            )),
    );
}
