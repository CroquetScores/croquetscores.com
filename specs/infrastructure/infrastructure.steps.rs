//! The steps of `infrastructure.feature`. What the runner is told is seen by running it again, as a
//! process of its own, over a feature that needs no database. What it says of steps whose features
//! fail is seen by handing its parts a stand-in that fails, since no feature of the
//! infrastructure's is meant to fail. Which features it leaves to Cucumber.js, which steps are
//! defined twice and which worlds are named twice are seen in a folder of the scenario's own,
//! outside the repository. Its other checks are made of specs/infrastructure, and of what the
//! runner loads, themselves.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

use crate::defined_twice::{defined_twice, loaded_by, rust_files, worlds_named_twice};
use crate::runner::{
    Carried, Chosen, Failed, Ran, carry_out, features_not_carried_out, not_carried_out, root,
    without_features,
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
            "croquetscores-infrastructure-runner-{}-{made}",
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
    /// What the runner in the scenario's folder declares, in the order the scenario said it.
    declared: Vec<String>,
    /// What was named, as not carried out, defined twice or named twice.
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
        &self
            .folder
            .as_ref()
            .expect("a folder of the scenario's own")
            .0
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

// The folder of the scenario's own --------------------------------------------

#[given("a folder of steps files")]
fn a_folder_of_steps(world: &mut Runs) {
    world.folder = Some(Folder::default());
}

#[given("a folder of support files")]
fn a_folder_of_support(world: &mut Runs) {
    world.folder = Some(Folder::default());
}

/// Writes the feature file `name` in the scenario's folder. What is in it is not read.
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
    std::fs::write(
        world.folder().join(&name),
        "Feature: Written by infrastructure.feature\n",
    )
    .expect("the feature file");
}

/// Writes the steps of Cucumber.js's `name` in the scenario's folder. What is in it is not read.
///
/// # Panics
///
/// Where it cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "in it the steps of Cucumber.js's {string}")]
fn steps_of_cucumber_js(world: &mut Runs, name: String) {
    std::fs::write(world.folder().join(&name), "").expect("the steps file");
}

/// Writes the file `name` in the scenario's folder, holding what the step says.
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

#[given(expr = "in it a runner that declares {string}")]
fn a_runner_declaring(world: &mut Runs, name: String) {
    world.declared.push(name);
}

#[given(expr = "the runner in it declares {string}")]
fn the_runner_declares(world: &mut Runs, name: String) {
    world.declared.push(name);
}

// Looking ----------------------------------------------------------------------

#[when("the runner looks in that folder for features nobody carries out")]
fn features_in_the_folder(world: &mut Runs) {
    world.named = features_not_carried_out(world.folder(), &[], &[]);
}

#[when("the runner looks in specs/infrastructure for steps it does not carry out")]
fn looks_for_steps(world: &mut Runs) {
    let every = crate::every();
    let carried: Vec<&str> = every.iter().map(|(steps, _)| *steps).collect();
    world.named = not_carried_out(&root().join("specs/infrastructure"), &carried);
}

#[when("the runner looks in specs/infrastructure for features nobody carries out")]
fn looks_for_features(world: &mut Runs) {
    world.named =
        features_not_carried_out(&root().join("specs/infrastructure"), &crate::every(), &[]);
}

#[when("the runner looks in specs/infrastructure for steps whose features are not there")]
fn looks_for_steps_without_features(world: &mut Runs) {
    world.named = without_features(&crate::every())
        .into_iter()
        .map(str::to_owned)
        .collect();
}

/// Writes a runner in the scenario's folder that declares what the scenario said, and looks at
/// what it loads for steps defined twice.
///
/// # Panics
///
/// Where the runner cannot be written, or a file it loads cannot be read.
#[when("what the runner in it loads is looked at for steps defined twice")]
fn what_the_runner_in_it_loads_looked_at(world: &mut Runs) {
    let runner = world.folder().join("runner.rs");
    let modules: Vec<String> = world
        .declared
        .iter()
        .enumerate()
        .map(|(made, file)| format!("#[path = \"{file}\"]\nmod declared_{made};"))
        .collect();
    std::fs::write(&runner, modules.join("\n")).expect("the runner");
    world.named = defined_twice(&loaded_by(&runner), world.folder());
}

/// Looks at what the infrastructure's runner loads, as it declares it, for steps defined twice.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("what the infrastructure's runner loads is looked at for steps defined twice")]
fn what_the_runner_loads_looked_at(world: &mut Runs) {
    let root = root();
    world.named = defined_twice(
        &loaded_by(&root.join("specs/infrastructure/infrastructure.rs")),
        &root,
    );
}

#[when("the support files are looked at for worlds named twice")]
fn support_looked_at_for_worlds(world: &mut Runs) {
    world.named = worlds_named_twice(&rust_files(world.folder()), world.folder());
}

/// Looks at the worlds of what the infrastructure's runner loads for a name given twice.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("the worlds the infrastructure's runner loads are looked at for names given twice")]
fn worlds_the_runner_loads_looked_at(world: &mut Runs) {
    let root = root();
    world.named = worlds_named_twice(
        &loaded_by(&root.join("specs/infrastructure/infrastructure.rs")),
        &root,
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

#[then("it names none")]
fn names_none(world: &mut Runs) {
    assert!(world.named.is_empty(), "{:?} were named.", world.named);
}

// Running ----------------------------------------------------------------------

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

/// Carries out the stand-ins with the runner's own parts, as the infrastructure's runner.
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
    let ran = carry_out("infrastructure", &every, &chosen);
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

/// What the runner carries out of these steps: `infrastructure.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> Carried {
    Carried::of::<Runs>("specs/infrastructure/infrastructure.feature")
}
