// The steps of pg_dump.feature: pg_dump asked for a dump, over a program runner that is the
// scenario's own, so that what is asked of it and what is made of its answer are read and no
// pg_dump is run. Not a harness of cargo's: cucumber reads the feature and calls them, and there
// are no tests besides (AI.md section 1).
#[path = "../infrastructure/support/programs.rs"]
mod programs;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::pg_dump::{
    PgDumpRequest, Program, ProgramOfTheComputer, RunProgram, run_pg_dump,
};
use cucumber::{World, given, then, when};
use programs::{ScenarioPrograms, argument_after};

const FILE: &str = "C:\\backups\\one.dump.partial";

static FOLDERS: AtomicU32 = AtomicU32::new(0);

#[cfg(unix)]
const PROGRAM_NAME: &str = "stands-in-for-pg_dump";
// Windows runs a file as a batch file by its extension, and has no other way to be told.
#[cfg(not(unix))]
const PROGRAM_NAME: &str = "stands-in-for-pg_dump.cmd";

#[cfg(unix)]
fn program_text(lines: &[&str], code: u8) -> String {
    let said: String = lines
        .iter()
        .map(|line| {
            format!(
                "echo \"{}\" >&2\n",
                line.replace("PGPASSWORD", "$PGPASSWORD")
            )
        })
        .collect();
    format!("#!/bin/sh\n{said}exit {code}\n")
}

#[cfg(not(unix))]
fn program_text(lines: &[&str], code: u8) -> String {
    let said: String = lines
        .iter()
        .map(|line| {
            format!(
                "echo {} 1>&2\r\n",
                line.replace("PGPASSWORD", "%PGPASSWORD%")
            )
        })
        .collect();
    format!("@echo off\r\n{said}exit /b {code}\r\n")
}

#[derive(World)]
struct Dumping {
    address: String,
    tables: Vec<String>,
    program: Option<String>,
    programs: ScenarioPrograms,
    // How asking ended, once pg_dump has been asked.
    ended: Option<Result<(), Refused>>,
    // The folder a program of the scenario's own was written to, where one was.
    folder: Option<PathBuf>,
}

impl Default for Dumping {
    fn default() -> Self {
        Self {
            address: "postgres://backup:secret-word@website.example:5433/croquetscores".to_owned(),
            tables: Vec::new(),
            program: None,
            programs: ScenarioPrograms::default(),
            ended: None,
            folder: None,
        }
    }
}

impl std::fmt::Debug for Dumping {
    // Not the address, which holds a password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Dumping")
    }
}

impl Dumping {
    /// The program `pg_dump` was run as.
    ///
    /// # Panics
    ///
    /// Where no program was asked for, or a lock on what was asked has been poisoned by a panic
    /// while it was held, as `ScenarioPrograms::asked` says.
    fn asked(&self) -> Program {
        self.programs.asked()
    }

    /// What the program was given after `flag`, if it was given `flag`.
    ///
    /// # Panics
    ///
    /// As `Dumping::asked` does: where no program was asked for, or a lock on what was asked has
    /// been poisoned by a panic while it was held, as `ScenarioPrograms::asked` says.
    fn after(&self, flag: &str) -> Option<String> {
        argument_after(&self.asked(), flag)
    }

    /// What the program was given for the environment variable `variable`, if anything.
    ///
    /// # Panics
    ///
    /// As `Dumping::asked` does: where no program was asked for, or a lock on what was asked has
    /// been poisoned by a panic while it was held, as `ScenarioPrograms::asked` says.
    fn environment(&self, variable: &str) -> Option<String> {
        self.asked().env.get(variable).cloned()
    }

    async fn ask(&mut self, file: &str, run: &dyn RunProgram) {
        let request = PgDumpRequest {
            address: self.address.clone(),
            file: file.to_owned(),
            tables: self.tables.clone(),
            program: self.program.clone(),
        };
        self.ended = Some(run_pg_dump(&request, run).await);
    }

    /// What the dump was refused with.
    ///
    /// # Panics
    ///
    /// Where no dump has been asked for, or the dump was not refused.
    fn refusal(&self) -> &Refused {
        self.ended
            .as_ref()
            .expect("pg_dump was never asked for a dump.")
            .as_ref()
            .expect_err("Nothing was refused.")
    }

    /// A program of the scenario's own, written to a folder of its own, which says `lines` on its
    /// standard error, with `PGPASSWORD` for what it was given as the password, and ends in `code`.
    /// Written in what the computer runs, a shell script or a batch file, so that the scenarios
    /// that run one are run on Windows as well as in CI and under WSL.
    ///
    /// # Panics
    ///
    /// Where the program's folder or the program cannot be written, it cannot be made one that may
    /// be run, or the temporary folder's path is not text.
    fn write_program(&mut self, lines: &[&str], code: u8) {
        let folder = std::env::temp_dir().join(format!(
            "zzz_delete_me_rust_programs_{}_{}",
            std::process::id(),
            FOLDERS.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&folder).expect("a folder for the program");
        let program = folder.join(PROGRAM_NAME);
        std::fs::write(&program, program_text(lines, code)).expect("the program");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))
                .expect("a program that may be run");
        }
        self.program = Some(program.to_str().expect("a path that is text").to_owned());
        self.folder = Some(folder);
    }
}

#[given(expr = "the address {string}")]
fn the_address(world: &mut Dumping, address: String) {
    world.address = address;
}

#[given(expr = "the tables {string} and {string}")]
fn the_tables(world: &mut Dumping, one: String, other: String) {
    world.tables = vec![one, other];
}

// What is between the quotation marks is taken as it is written, backslashes included.
#[given(regex = r#"^the program to run is "(.*)"$"#)]
fn the_program_to_run_is(world: &mut Dumping, program: String) {
    world.program = Some(program);
}

#[given(expr = "the program to run is one that is not on the computer")]
fn a_program_that_is_not_there(world: &mut Dumping) {
    let nowhere = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_programs_{}_{}_not_there",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    world.program = Some(nowhere.to_str().expect("a path that is text").to_owned());
}

#[given(expr = "the program to run is one of the scenario's own that fails")]
fn a_program_that_fails(world: &mut Dumping) {
    world.write_program(
        &[
            "the scenario's program failed",
            "the password was PGPASSWORD",
        ],
        3,
    );
}

#[given(expr = "the program to run is one of the scenario's own that succeeds")]
fn a_program_that_succeeds(world: &mut Dumping) {
    world.write_program(&[], 0);
}

#[given(expr = "pg_dump ends in success")]
fn ends_in_success(world: &mut Dumping) {
    world.programs.ends_in_success();
}

#[given(expr = "pg_dump ends in failure saying {string}")]
fn ends_in_failure(world: &mut Dumping, said: String) {
    world.programs.ends_in_failure(&said);
}

#[given(expr = "there is no pg_dump on the computer")]
fn there_is_no_pg_dump(world: &mut Dumping) {
    world.programs.is_not_there();
}

#[when(regex = r#"^pg_dump is asked for a dump into "(.*)"$"#)]
async fn asked_for_a_dump_into(world: &mut Dumping, file: String) {
    let programs = std::mem::take(&mut world.programs);
    world.ask(&file, &programs).await;
    world.programs = programs;
}

#[when(expr = "pg_dump is asked for a dump")]
async fn asked_for_a_dump(world: &mut Dumping) {
    let programs = std::mem::take(&mut world.programs);
    world.ask(FILE, &programs).await;
    world.programs = programs;
}

#[when(expr = "pg_dump is asked for a dump, and the computer runs it")]
async fn asked_and_the_computer_runs_it(world: &mut Dumping) {
    world.ask(FILE, &ProgramOfTheComputer).await;
}

#[then(expr = "pg_dump is asked for the custom format")]
fn asked_for_the_custom_format(world: &mut Dumping) {
    assert!(world.asked().args.contains(&"--format=custom".to_owned()));
}

#[then(regex = r#"^pg_dump is asked to write "(.*)"$"#)]
fn asked_to_write(world: &mut Dumping, file: String) {
    assert_eq!(world.after("--file"), Some(file));
}

#[then(expr = "pg_dump is asked never to prompt for a password")]
fn asked_never_to_prompt(world: &mut Dumping) {
    assert!(world.asked().args.contains(&"--no-password".to_owned()));
}

#[then(expr = "pg_dump is asked for the table {string}")]
fn asked_for_the_table(world: &mut Dumping, table: String) {
    assert!(world.asked().args.contains(&format!("--table={table}")));
}

#[then(expr = "pg_dump is asked for {int} tables")]
fn asked_for_so_many_tables(world: &mut Dumping, count: usize) {
    assert_eq!(
        world
            .asked()
            .args
            .iter()
            .filter(|each| each.starts_with("--table="))
            .count(),
        count
    );
}

#[then(regex = r#"^the program run is "(.*)"$"#)]
fn the_program_run_is(world: &mut Dumping, program: String) {
    assert_eq!(world.asked().command, program);
}

#[then(expr = "pg_dump is asked for the host {string}")]
fn asked_for_the_host(world: &mut Dumping, host: String) {
    assert_eq!(world.after("--host"), Some(host));
}

#[then(expr = "pg_dump is asked for the port {string}")]
fn asked_for_the_port(world: &mut Dumping, port: String) {
    assert_eq!(world.after("--port"), Some(port));
}

#[then(expr = "pg_dump is asked for the user {string}")]
fn asked_for_the_user(world: &mut Dumping, user: String) {
    assert_eq!(world.after("--username"), Some(user));
}

#[then(expr = "pg_dump is asked for the database {string}")]
fn asked_for_the_database(world: &mut Dumping, database: String) {
    assert_eq!(world.after("--dbname"), Some(database));
}

#[then(expr = "pg_dump's environment has the password {string}")]
fn the_environment_has_the_password(world: &mut Dumping, password: String) {
    assert_eq!(world.environment("PGPASSWORD"), Some(password));
}

#[then(expr = "pg_dump's environment has no password")]
fn the_environment_has_no_password(world: &mut Dumping) {
    assert_eq!(world.environment("PGPASSWORD"), None);
}

#[then(expr = "none of pg_dump's arguments has the password {string}")]
#[then(expr = "none of pg_dump's arguments has {string}")]
fn none_of_the_arguments_has(world: &mut Dumping, text: String) {
    for each in world.asked().args {
        assert!(!each.contains(&text), "The argument {each} has it.");
    }
}

#[then(expr = "pg_dump's environment has the ssl mode {string}")]
fn the_environment_has_the_ssl_mode(world: &mut Dumping, mode: String) {
    assert_eq!(world.environment("PGSSLMODE"), Some(mode));
}

#[then(expr = "pg_dump's environment has no ssl mode")]
fn the_environment_has_no_ssl_mode(world: &mut Dumping) {
    assert_eq!(world.environment("PGSSLMODE"), None);
}

#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Dumping, code: String) {
    assert_eq!(world.refusal().code(), code);
}

#[then(expr = "the refusal says {string}")]
fn the_refusal_says(world: &mut Dumping, words: String) {
    let said = world.refusal().message();
    assert!(said.contains(&words), "It says: {said}");
}

#[then(expr = "the refusal does not say {string}")]
fn the_refusal_does_not_say(world: &mut Dumping, words: String) {
    let said = world.refusal().message();
    assert!(!said.contains(&words), "It says: {said}");
}

#[then(expr = "nothing is refused")]
fn nothing_is_refused(world: &mut Dumping) {
    if let Err(refused) = world
        .ended
        .as_ref()
        .expect("pg_dump was never asked for a dump.")
    {
        panic!("It was refused with {}.", refused.code());
    }
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A program a scenario wrote
    // is removed once the scenario is over, whether it passed or not. One scenario at a time: a
    // program one has just written cannot be run while another is starting a program of its own,
    // which holds the first's file open for a moment.
    Dumping::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(1)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(folder) = world.and_then(|world| world.folder.take()) {
                    let _ = std::fs::remove_dir_all(folder);
                }
            })
        })
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/pg_dump.feature"
        ))
        .await;
}
