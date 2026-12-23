//! The steps of `application.feature`. What the runner is told is seen by running it again, as a
//! process of its own, over the application's own features. What it says of steps whose features
//! fail is seen by handing its parts a stand-in that fails, since no feature of the application's
//! is meant to fail. Which steps files and features it leaves to the other runner, and which steps
//! are defined twice, are seen in a folder of the scenario's own, outside the repository. Its
//! other checks are made of specs/application, and of what the runner over Postgres loads,
//! themselves.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

use crate::defined_twice::{defined_twice, loaded_by, rust_files};
use crate::runner::{
    Carried, Chosen, Failed, Ran, carry_out, features_not_carried_out, not_carried_out, root,
    steps_of, without_features,
};

/// A folder of the scenario's own, gone with it.
#[derive(Debug)]
struct Folder(PathBuf);

impl Default for Folder {
    fn default() -> Self {
        // A count as well as the process, since scenarios of one run make their folders at once.
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!(
            "croquetscores-application-runner-{}-{made}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the scenario's folder");
        Self(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A stand-in for a steps file: its name, its features, and whether they pass.
#[derive(Debug)]
struct StandIn {
    steps: String,
    features: String,
    passes: Option<bool>,
}

#[derive(Debug, Default, World)]
pub struct Runs {
    folder: Option<Folder>,
    /// The steps files the runner was said to carry out.
    carried: Vec<String>,
    /// The steps files the other runner was said to carry out.
    others: Vec<String>,
    /// What the runner named, as not carried out or without features.
    named: Vec<String>,
    /// What the run was told, word by word.
    told: Vec<String>,
    stand_ins: Vec<StandIn>,
    /// Whether the run passed, once it has been run.
    passed: Option<bool>,
    /// What the runner said.
    said: String,
    /// What the runner's parts did with the stand-ins.
    ran: Option<Ran>,
}

impl Runs {
    fn folder(&self) -> &PathBuf {
        &self.folder.as_ref().expect("a folder of steps files").0
    }

    /// The steps files in the scenario's folder that the other runner carries out, as the runner
    /// reads them from the modules the other declares, written in a folder beside them.
    ///
    /// # Panics
    ///
    /// Where the other runner cannot be written.
    fn elsewhere(&self) -> Vec<String> {
        let other = self.folder().join("other/runner.rs");
        let modules: Vec<String> = self
            .others
            .iter()
            .enumerate()
            .map(|(made, steps)| format!("#[path = \"../{steps}\"]\nmod steps_{made};"))
            .collect();
        std::fs::create_dir_all(other.parent().expect("the runner's folder"))
            .expect("the runner's folder");
        std::fs::write(&other, modules.join("\n")).expect("the other runner");
        steps_of(&other, self.folder())
    }

    fn failed(&self, steps: &str) -> Option<&Failed> {
        self.ran
            .as_ref()
            .expect("the stand-ins carried out")
            .failed
            .iter()
            .find(|failed| failed.steps == steps)
    }
}

#[given("a folder of steps files")]
fn a_folder(world: &mut Runs) {
    world.folder = Some(Folder::default());
}

/// Writes the steps file `name` in the scenario's folder. What is in it is not read.
///
/// # Panics
///
/// Where it cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "in it the steps file {string}")]
fn a_steps_file(world: &mut Runs, name: String) {
    std::fs::write(world.folder().join(&name), "").expect("the steps file");
}

/// Writes the feature file `name` in the scenario's folder, in a folder of its own where `name`
/// names one. What is in it is not read.
///
/// # Panics
///
/// Where it cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "in it the feature {string}")]
fn a_feature(world: &mut Runs, name: String) {
    let path = world.folder().join(&name);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("the feature's folder");
    }
    std::fs::write(path, "Feature: Written by application.feature\n").expect("the feature file");
}

#[given(expr = "the runner carries out {string}")]
fn carries_out(world: &mut Runs, name: String) {
    world.carried.push(name);
}

#[given(expr = "the other runner carries out {string}")]
fn the_other_carries_out(world: &mut Runs, name: String) {
    world.others.push(name);
}

/// Checks the scenario's folder as the runner checks specs/application before a run: the steps
/// files carried out are its own and those of the other crate.
#[when("the runner looks in that folder for steps it does not carry out")]
fn looks_in_the_folder(world: &mut Runs) {
    let elsewhere = world.elsewhere();
    let carried: Vec<&str> = world
        .carried
        .iter()
        .chain(&elsewhere)
        .map(String::as_str)
        .collect();
    world.named = not_carried_out(world.folder(), &carried);
}

#[when("the runner looks in that folder for features nobody carries out")]
fn features_in_the_folder(world: &mut Runs) {
    let elsewhere = world.elsewhere();
    world.named = features_not_carried_out(world.folder(), &[], &elsewhere);
}

#[when("the runner looks in specs/application for steps it does not carry out")]
fn looks_for_steps(world: &mut Runs) {
    let every = crate::every();
    let elsewhere = crate::elsewhere();
    let carried: Vec<&str> = every
        .iter()
        .map(|(steps, _)| *steps)
        .chain(elsewhere.iter().map(String::as_str))
        .collect();
    world.named = not_carried_out(&root().join("specs/application"), &carried);
}

#[when("the runner looks in specs/application for features nobody carries out")]
fn looks_for_features(world: &mut Runs) {
    world.named = features_not_carried_out(
        &root().join("specs/application"),
        &crate::every(),
        &crate::elsewhere(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it names {string}")]
fn names(world: &mut Runs, name: String) {
    assert!(
        world.named.contains(&name),
        "{name} was not named, but {:?} were.",
        world.named
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it does not name {string}")]
fn does_not_name(world: &mut Runs, name: String) {
    assert!(!world.named.contains(&name), "{name} was named.");
}

#[when("the runner looks in specs/application for steps whose features are not there")]
fn looks_for_steps_without_features(world: &mut Runs) {
    world.named = without_features(&crate::every())
        .into_iter()
        .map(str::to_owned)
        .collect();
}

#[then("it names none")]
fn names_none(world: &mut Runs) {
    assert!(world.named.is_empty(), "{:?} were named.", world.named);
}

#[given(expr = "the run is told {word} {string}")]
fn told(world: &mut Runs, option: String, value: String) {
    world.told.push(option);
    world.told.push(value);
}

/// Runs the runner, this program, as a process of its own, told what the scenario said.
///
/// # Panics
///
/// Where it cannot be started.
#[when("the runner is run")]
fn is_run(world: &mut Runs) {
    let run = std::process::Command::new(std::env::current_exe().expect("the runner"))
        .args(&world.told)
        .output()
        .expect("the runner run");
    world.passed = Some(run.status.success());
    world.said = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run says {string}")]
fn says(world: &mut Runs, said: String) {
    assert!(world.said.contains(&said), "It said:\n{}", world.said);
}

#[then("the run passes")]
fn passes(world: &mut Runs) {
    assert_eq!(world.passed, Some(true), "It said:\n{}", world.said);
}

#[then("the run fails")]
fn fails(world: &mut Runs) {
    assert_eq!(world.passed, Some(false), "It said:\n{}", world.said);
}

/// Whether the runner said what it says as it starts the feature named `name`.
fn carried_out_feature(world: &Runs, name: &str) -> bool {
    world
        .said
        .lines()
        .any(|line| line.trim() == format!("Feature: {name}"))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run carries out the feature {string}")]
fn carries_out_the_feature(world: &mut Runs, name: String) {
    assert!(
        carried_out_feature(world, &name),
        "It said:\n{}",
        world.said
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run does not carry out the feature {string}")]
fn does_not_carry_out_the_feature(world: &mut Runs, name: String) {
    assert!(
        !carried_out_feature(world, &name),
        "It said:\n{}",
        world.said
    );
}

/// Checks what the runner says once its run is over: of how many steps files it carried out the
/// features.
#[then(regex = r"^the run says it carried out the features of (\d+) steps files?$")]
fn says_how_many(world: &mut Runs, count: usize) {
    let plural = if count == 1 { "" } else { "s" };
    let said = format!("The features of {count} steps file{plural} carried out:");
    assert!(world.said.contains(&said), "It said:\n{}", world.said);
}

#[given(regex = r#"^steps "([^"]+)" for "([^"]+)"$"#)]
fn steps_for(world: &mut Runs, steps: String, features: String) {
    world.stand_ins.push(StandIn {
        steps,
        features,
        passes: None,
    });
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = "^their features (pass|fail)$")]
fn their_features(world: &mut Runs, outcome: String) {
    let last = world.stand_ins.last_mut().expect("steps given before");
    last.passes = Some(outcome == "pass");
}

/// Carries out the stand-ins with the runner's own parts, as the application's runner.
///
/// # Panics
///
/// Where what the run was told is refused, or a stand-in was not said to pass or fail.
#[when("the runner carries them out")]
fn carries_them_out(world: &mut Runs) {
    let chosen = Chosen::told(world.told.clone()).expect("what the run was told");
    let every: Vec<(&str, Carried)> = world
        .stand_ins
        .iter()
        .map(|stand_in| {
            let passes = stand_in.passes.expect("whether the features pass");
            (
                stand_in.steps.as_str(),
                Carried::stand_in(&stand_in.features, passes),
            )
        })
        .collect();
    let ran = carry_out("application", &every, &chosen);
    world.passed = Some(ran.passed());
    world.said = ran.said();
    world.ran = Some(ran);
}

/// Checks the command the run says carries out `steps`' features again, and that it said it.
///
/// # Panics
///
/// Where the step has no doc string, or `steps` was not named as failed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run says to run {string} again with:")]
fn says_to_run_again(world: &mut Runs, steps: String, step: &Step) {
    let command = step.docstring.as_deref().expect("the command").trim();
    let failed = world.failed(&steps).expect("the steps named as failed");
    assert_eq!(failed.again, command);
    assert!(world.said.contains(command), "It said:\n{}", world.said);
}

/// What the runner carries out of these steps: `application.feature`.
pub fn carried_out() -> Carried {
    Carried::of::<Runs>("specs/application/application.feature")
}

#[given("a folder of support files")]
fn a_folder_of_support(world: &mut Runs) {
    world.folder = Some(Folder::default());
}

/// Writes the support file `name` in the scenario's folder, holding what the step says.
///
/// # Panics
///
/// Where the step has no doc string, or the file cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "in it the support file {string} holding")]
fn a_support_file(world: &mut Runs, name: String, step: &Step) {
    let held = step.docstring.as_deref().expect("what the file holds");
    std::fs::write(world.folder().join(&name), held).expect("the support file");
}

#[when("the support files are looked at for steps defined twice")]
fn support_looked_at(world: &mut Runs) {
    world.named = defined_twice(&rust_files(world.folder()), world.folder());
}

/// Looks at what the runner over Postgres loads, as it declares it, for steps defined twice: its
/// support, and not its steps files, each of which defines its steps in support files of its own.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("the support the runner over Postgres loads is looked at for steps defined twice")]
fn what_the_runner_loads_looked_at(world: &mut Runs) {
    let root = root();
    let mut loaded = loaded_by(&root.join("specs/application/over_postgres.rs"));
    loaded.retain(|file| !file.to_string_lossy().ends_with(".steps.rs"));
    world.named = defined_twice(&loaded, &root);
}
