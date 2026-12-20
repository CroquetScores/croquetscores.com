//! The steps of `web_units.feature`. What the runner is told is seen by running it again, as a
//! process of its own, over a feature that needs no database or browser. What it says of steps
//! whose features fail is seen by handing its parts a stand-in that fails, since no feature of the
//! website's is meant to fail. Its other checks are made of specs/web-units, and of what the runner
//! loads, themselves; what its parts do with a folder made to show it is infrastructure.feature's.
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

use crate::defined_twice::{defined_twice, loaded_by, worlds_named_twice};
use crate::runner::{
    Carried, Chosen, Failed, Ran, carry_out, features_not_carried_out, not_carried_out, root,
    without_features,
};

/// A stand-in for a steps file: its name, its features, and whether they pass.
#[derive(Debug)]
struct StandIn {
    steps: String,
    features: String,
    passes: Option<bool>,
}

#[derive(Debug, Default, World)]
pub struct RunsOfTheWebsite {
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

impl RunsOfTheWebsite {
    fn failed(&self, steps: &str) -> Option<&Failed> {
        self.ran
            .as_ref()
            .expect("the stand-ins carried out")
            .failed
            .iter()
            .find(|failed| failed.steps == steps)
    }
}

// Looking ----------------------------------------------------------------------

#[when("the runner looks in specs/web-units for steps it does not carry out")]
fn looks_for_steps(world: &mut RunsOfTheWebsite) {
    let every = crate::every();
    let carried: Vec<&str> = every.iter().map(|(steps, _)| *steps).collect();
    world.named = not_carried_out(&root().join("specs/web-units"), &carried);
}

#[when("the runner looks in specs/web-units for features nobody carries out")]
fn looks_for_features(world: &mut RunsOfTheWebsite) {
    world.named = features_not_carried_out(&root().join("specs/web-units"), &crate::every(), &[]);
}

#[when("the runner looks in specs/web-units for steps whose features are not there")]
fn looks_for_steps_without_features(world: &mut RunsOfTheWebsite) {
    world.named = without_features(&crate::every())
        .into_iter()
        .map(str::to_owned)
        .collect();
}

/// Looks at what the website's runner loads, as it declares it, for steps defined twice.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("what the website's runner loads is looked at for steps defined twice")]
fn what_the_runner_loads_looked_at(world: &mut RunsOfTheWebsite) {
    let root = root();
    world.named = defined_twice(
        &loaded_by(&root.join("specs/web-units/web_units.rs")),
        &root,
    );
}

/// Looks at the worlds of what the website's runner loads for a name given twice.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("the worlds the website's runner loads are looked at for names given twice")]
fn worlds_the_runner_loads_looked_at(world: &mut RunsOfTheWebsite) {
    let root = root();
    world.named = worlds_named_twice(
        &loaded_by(&root.join("specs/web-units/web_units.rs")),
        &root,
    );
}

#[then("it names none")]
fn names_none(world: &mut RunsOfTheWebsite) {
    assert!(world.named.is_empty(), "{:?} were named.", world.named);
}

// Running ----------------------------------------------------------------------

#[given(expr = "the run is told {word} {string}")]
fn told(world: &mut RunsOfTheWebsite, option: String, value: String) {
    world.told.push(option);
    world.told.push(value);
}

/// Runs the runner, this program, as a process of its own, told what the scenario said.
///
/// # Panics
///
/// Where it cannot be started.
#[when("the runner is run")]
fn is_run(world: &mut RunsOfTheWebsite) {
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
fn passes(world: &mut RunsOfTheWebsite) {
    assert_eq!(world.passed, Some(true), "It said:\n{}", world.said);
}

#[then("the run fails")]
fn fails(world: &mut RunsOfTheWebsite) {
    assert_eq!(world.passed, Some(false), "It said:\n{}", world.said);
}

/// Whether the runner said what it says as it starts the feature named `name`.
fn carried_out_feature(world: &RunsOfTheWebsite, name: &str) -> bool {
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
fn carries_out_the_feature(world: &mut RunsOfTheWebsite, name: String) {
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
fn does_not_carry_out_the_feature(world: &mut RunsOfTheWebsite, name: String) {
    assert!(
        !carried_out_feature(world, &name),
        "It said:\n{}",
        world.said
    );
}

/// Checks what the runner says once its run is over: of how many steps files it carried out the
/// features.
#[then(regex = r"^the run says it carried out the features of (\d+) steps files?$")]
fn says_how_many(world: &mut RunsOfTheWebsite, count: usize) {
    let plural = if count == 1 { "" } else { "s" };
    let said = format!("The features of {count} steps file{plural} carried out:");
    assert!(world.said.contains(&said), "It said:\n{}", world.said);
}

#[given(regex = r#"^steps "([^"]+)" for "([^"]+)"$"#)]
fn steps_for(world: &mut RunsOfTheWebsite, steps: String, features: String) {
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
fn their_features(world: &mut RunsOfTheWebsite, outcome: String) {
    let last = world.stand_ins.last_mut().expect("steps given before");
    last.passes = Some(outcome == "pass");
}

/// Carries out the stand-ins with the runner's own parts, as the website's runner.
///
/// # Panics
///
/// Where what the run was told is refused, or a stand-in was not said to pass or fail.
#[when("the runner carries them out")]
fn carries_them_out(world: &mut RunsOfTheWebsite) {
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
    let ran = carry_out("web_units", &every, &chosen);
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
fn says_to_run_again(world: &mut RunsOfTheWebsite, steps: String, step: &Step) {
    let command = step.docstring.as_deref().expect("the command").trim();
    let failed = world.failed(&steps).expect("the steps named as failed");
    assert_eq!(failed.again, command);
    assert!(world.said.contains(command), "It said:\n{}", world.said);
}

/// What the runner carries out of these steps: `web_units.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> Carried {
    Carried::of::<RunsOfTheWebsite>("specs/web-units/web_units.feature")
}
