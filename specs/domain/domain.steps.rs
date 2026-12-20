//! The steps of `domain.feature`. What the runner is told is seen by running it again, as a
//! process of its own, over the domain's own features, since a feature written for the scenario
//! would be carried out by no world. What it says of steps whose features fail is seen by handing
//! its parts stand-ins that pass or fail as the scenario says, since no feature of the domain's is
//! meant to fail. Which steps files it does not carry out is seen in a folder of the scenario's
//! own, outside the repository.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

use crate::runner::{
    Carried, Chosen, Ran, carry_out, features_not_carried_out, not_carried_out, root,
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
            "croquetscores-domain-runner-{}-{made}",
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
    /// The steps files it named as not carried out.
    named: Vec<String>,
    /// What the run was told, word by word.
    told: Vec<String>,
    stand_ins: Vec<StandIn>,
    /// Whether the run passed, once it has been run.
    passed: Option<bool>,
    /// What the runner said, run as a process of its own.
    said: String,
    /// What the runner's parts did with the stand-ins.
    ran: Option<Ran>,
}

impl Runs {
    fn folder(&self) -> &PathBuf {
        &self.folder.as_ref().expect("a folder of steps files").0
    }

    fn ran(&self) -> &Ran {
        self.ran.as_ref().expect("the stand-ins carried out")
    }

    /// The stand-ins, as the runner's parts are handed steps files.
    ///
    /// # Panics
    ///
    /// Where a stand-in was not said to pass or fail.
    fn stand_ins(&self) -> Vec<(&str, Carried)> {
        self.stand_ins
            .iter()
            .map(|stand_in| {
                let passes = stand_in.passes.expect("whether the features pass");
                (
                    stand_in.steps.as_str(),
                    Carried::stand_in(&stand_in.features, passes),
                )
            })
            .collect()
    }

    fn failed(&self, steps: &str) -> Option<&crate::runner::Failed> {
        self.ran()
            .failed
            .iter()
            .find(|failed| failed.steps == steps)
    }
}

#[given("a folder of steps files")]
fn a_folder(world: &mut Runs) {
    world.folder = Some(Folder::default());
}

/// Writes the steps file `name`, from the scenario's folder, with any folder within it.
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
    let file = world.folder().join(&name);
    if let Some(within) = file.parent() {
        std::fs::create_dir_all(within).expect("the folder within");
    }
    std::fs::write(&file, "").expect("the steps file");
}

#[given(expr = "the runner carries out {string}")]
fn carries_out(world: &mut Runs, name: String) {
    world.carried.push(name);
}

#[when("the runner looks in that folder for steps it does not carry out")]
fn looks_in_the_folder(world: &mut Runs) {
    let carried: Vec<&str> = world.carried.iter().map(String::as_str).collect();
    world.named = not_carried_out(world.folder(), &carried);
}

#[when("the runner looks in specs/domain for steps it does not carry out")]
fn looks_in_specs_domain(world: &mut Runs) {
    let every = crate::every();
    let carried: Vec<&str> = every.iter().map(|(steps, _)| *steps).collect();
    world.named = not_carried_out(&root().join("specs/domain"), &carried);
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

/// Whether the runner said what it says as it starts the scenario named `name`, or the example of
/// an outline carried out by that name, with whatever mark it gives it before its keyword.
fn carried_out_scenario(world: &Runs, name: &str) -> bool {
    world.said.lines().any(|line| {
        let line = line.trim();
        line.ends_with(&format!("Scenario: {name}"))
            || line.ends_with(&format!("Scenario Outline: {name}"))
    })
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run carries out the scenario {string}")]
fn carries_out_the_scenario(world: &mut Runs, name: String) {
    assert!(
        carried_out_scenario(world, &name),
        "It said:\n{}",
        world.said
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run does not carry out the scenario {string}")]
fn does_not_carry_out_the_scenario(world: &mut Runs, name: String) {
    assert!(
        !carried_out_scenario(world, &name),
        "It said:\n{}",
        world.said
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run says it does not take {string}")]
fn does_not_take(world: &mut Runs, option: String) {
    assert!(
        world.said.contains(&format!("and not: {option}")),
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

#[given(regex = r#"^steps "([^"]+)" for (?:the folder )?"([^"]+)"$"#)]
fn steps_for(world: &mut Runs, steps: String, features: String) {
    world.stand_ins.push(StandIn {
        steps,
        features,
        passes: None,
    });
}

/// Stands in for steps whose features are `features` in the scenario's folder, whether they are
/// there or not. Whether they pass is not asked of them.
#[given(regex = r#"^steps "([^"]+)" for "([^"]+)" in that folder$"#)]
fn steps_in_the_folder(world: &mut Runs, steps: String, features: String) {
    let features = world.folder().join(features).to_string_lossy().into_owned();
    world.stand_ins.push(StandIn {
        steps,
        features,
        passes: Some(true),
    });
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
        "Feature: Written by domain.feature\n",
    )
    .expect("the feature file");
}

#[when("the runner looks in that folder for features nobody carries out")]
fn features_in_the_folder(world: &mut Runs) {
    let every = world.stand_ins();
    world.named = features_not_carried_out(world.folder(), &every, &[]);
}

#[when("the runner looks in specs/domain for features nobody carries out")]
fn features_in_specs_domain(world: &mut Runs) {
    world.named = features_not_carried_out(&root().join("specs/domain"), &crate::every(), &[]);
}

#[when("the runner looks for steps whose features are not there")]
fn steps_without_features(world: &mut Runs) {
    let every = world.stand_ins();
    world.named = without_features(&every)
        .into_iter()
        .map(str::to_owned)
        .collect();
}

#[when("the runner looks in specs/domain for steps whose features are not there")]
fn steps_of_specs_domain_without_features(world: &mut Runs) {
    world.named = without_features(&crate::every())
        .into_iter()
        .map(str::to_owned)
        .collect();
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run says it is told {string} once")]
fn says_told_once(world: &mut Runs, option: String) {
    assert!(
        world
            .said
            .contains(&format!("The runner is told {option} once.")),
        "It said:\n{}",
        world.said
    );
}

#[then("the run says nothing matched")]
fn says_nothing_matched(world: &mut Runs) {
    assert!(
        world
            .said
            .contains("Nothing matched what the run was told:"),
        "It said:\n{}",
        world.said
    );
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

/// Carries out the stand-ins with the runner's own parts, told what the scenario said.
///
/// # Panics
///
/// Where what it was told is refused, or a stand-in was not said to pass or fail.
#[when("the runner carries them out")]
fn carries_them_out(world: &mut Runs) {
    let chosen = Chosen::told(world.told.clone()).expect("what the run was told");
    let ran = carry_out("domain", &world.stand_ins(), &chosen);
    world.passed = Some(ran.passed());
    world.said = ran.said();
    world.ran = Some(ran);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run names {string} as failed")]
fn names_as_failed(world: &mut Runs, steps: String) {
    assert!(world.failed(&steps).is_some(), "It said:\n{}", world.said);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the run does not name {string} as failed")]
fn does_not_name_as_failed(world: &mut Runs, steps: String) {
    assert!(world.failed(&steps).is_none(), "It said:\n{}", world.said);
}

/// Checks the command the run says carries out `steps`' features again, and that it said it.
///
/// # Panics
///
/// Where the step has no doc string.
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

/// What the runner carries out of these steps: `domain.feature`.
pub fn carried_out() -> Carried {
    Carried::of::<Runs>("specs/domain/domain.feature")
}
