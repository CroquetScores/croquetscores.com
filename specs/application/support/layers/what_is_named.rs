//! The steps of `layers.feature`, in `application/layers.steps.rs`: what is named.

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};
use std::fs;
use std::path::PathBuf;

use super::reading::tokens;
use super::the_tree::{
    TheWebTiersNames, WebTiersFile, every_file, includes_the_web_tiers_whole,
    reaches_beside_itself_for, the_applications_files, the_applications_runner_files,
    the_applications_runners, the_infrastructures_names, the_web_tiers_files, the_web_tiers_names,
};
use super::what_a_file_says::{
    defines_steps, included, is_the_infrastructures, is_the_web_tiers, says_any_of,
};
use super::{THE_LAYERS_BENEATH_THE_WEB_TIER, specs};

fn names_the_infrastructure(text: &str, names: &[String]) -> bool {
    let read = tokens(text);
    included(&read)
        .iter()
        .any(|(path, _)| is_the_infrastructures(path))
        || says_any_of(&read, names)
}

fn names_the_web_tier(text: &str, names: &TheWebTiersNames) -> bool {
    let read = tokens(text);
    included(&read)
        .iter()
        .any(|(path, _)| is_the_web_tiers(path))
        || includes_the_web_tiers_whole(&read)
        || says_any_of(&read, &names.of_the_crate)
        || reaches_beside_itself_for(&read, &names.beside_a_runner)
}

/// Whether a runner of the application's names the infrastructure while defining steps, or
/// includes a file of the infrastructure's under the name of one of the application's.
///
/// # Panics
///
/// Where the folder of the application's steps cannot be read.
fn a_runner_is_named(text: &str, names: &[String]) -> bool {
    let read = tokens(text);
    let own = the_applications_files();
    let under_an_applications_name = included(&read)
        .iter()
        .any(|(path, name)| is_the_infrastructures(path) && own.contains(name));
    (names_the_infrastructure(text, names) && defines_steps(&read)) || under_an_applications_name
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Kind {
    Steps,
    Runner,
}

#[derive(Debug, Default, World)]
pub(super) struct Layers {
    // The file a scenario checks, and the runners it said are beside it.
    pub(super) given: Option<(Kind, String)>,
    pub(super) runners: Vec<String>,
    /// The files of the web tier's steps a scenario said there are.
    web_tiers_files: Vec<WebTiersFile>,
    named: Option<bool>,
    /// The files that were named, where every file of a kind was checked.
    every_named: Option<Vec<PathBuf>>,
}

impl Layers {
    pub(super) fn give(&mut self, kind: Kind, text: String) {
        if matches!(kind, Kind::Runner) {
            self.runners.push(text.clone());
        }
        self.given = Some((kind, text));
    }
}

/// The file a step gives as its docstring.
///
/// # Panics
///
/// Where the step gives no docstring.
fn docstring(step: &Step) -> String {
    step.docstring
        .clone()
        .expect("The step gives the file as a docstring.")
}

/// Gives a file of the application's steps to check.
///
/// # Panics
///
/// Where the step gives no docstring.
#[given(expr = "a file of the application's steps holding")]
fn a_file_holding(world: &mut Layers, step: &Step) {
    world.give(Kind::Steps, docstring(step));
}

#[given(expr = "a file of the application's steps saying {string}")]
fn a_file_saying(world: &mut Layers, said: String) {
    world.give(Kind::Steps, said);
}

#[given(expr = "a runner of the web tier's saying {string}")]
fn a_runner_of_the_web_tiers_saying(world: &mut Layers, said: String) {
    world.web_tiers_files.push(WebTiersFile {
        name: None,
        text: said,
    });
}

/// Gives a runner of the web tier's, for what it names the web tier by.
///
/// # Panics
///
/// Where the step gives no docstring.
#[given(expr = "a runner of the web tier's holding")]
fn a_runner_of_the_web_tiers_holding(world: &mut Layers, step: &Step) {
    world.web_tiers_files.push(WebTiersFile {
        name: None,
        text: docstring(step),
    });
}

/// Gives a file of the web tier's steps by its name, for the parts it includes.
///
/// # Panics
///
/// Where the step gives no docstring.
#[given(expr = "a file of the web tier's steps named {string} holding")]
fn a_file_of_the_web_tiers_steps_named(world: &mut Layers, name: String, step: &Step) {
    world.web_tiers_files.push(WebTiersFile {
        name: Some(name),
        text: docstring(step),
    });
}

/// Gives a runner of the application's to check.
///
/// # Panics
///
/// Where the step gives no docstring.
#[given(expr = "a runner of the application's holding")]
fn a_runner_holding(world: &mut Layers, step: &Step) {
    world.give(Kind::Runner, docstring(step));
}

#[given(expr = "a runner of the application's saying {string}")]
fn a_runner_saying(world: &mut Layers, said: String) {
    world.give(Kind::Runner, said);
}

/// Checks whether the file given names the infrastructure.
///
/// # Panics
///
/// Where nothing has been given yet, or the folder of the application's steps or of the
/// infrastructure's cannot be read.
#[when(expr = "it is checked")]
fn it_is_checked(world: &mut Layers) {
    let (kind, text) = world.given.clone().expect("Nothing was given to check.");
    let names = the_infrastructures_names(&world.runners);
    world.named = Some(match kind {
        Kind::Steps => names_the_infrastructure(&text, &names),
        Kind::Runner => a_runner_is_named(&text, &names),
    });
}

/// Checks every file the application's steps share for whether it names the infrastructure.
///
/// # Panics
///
/// Where there are no such files, or the application's specs, the infrastructure's steps, or a
/// file or folder among them cannot be read.
#[when(expr = "every file of the application's steps is checked")]
fn every_file_is_checked(world: &mut Layers) {
    let names = the_infrastructures_names(&the_applications_runners());
    let files = every_file(&specs().join("application/support"), ".rs");
    assert!(!files.is_empty(), "There was nothing to check.");
    world.every_named = Some(
        files
            .into_iter()
            .filter(|path| {
                names_the_infrastructure(&fs::read_to_string(path).expect("a file"), &names)
            })
            .collect(),
    );
}

/// Checks the runner of the application's own features, in the application's crate, for whether
/// it names the infrastructure, as a file of the application's steps is checked.
///
/// # Panics
///
/// Where the runner, the application's specs, the infrastructure's steps, or a file or folder
/// among them cannot be read.
#[when(expr = "the runner of the application's own features is checked")]
fn the_applications_runner_is_checked(world: &mut Layers) {
    let names = the_infrastructures_names(&the_applications_runners());
    let runner =
        fs::read_to_string(specs().join("application/application.rs")).expect("the runner");
    world.named = Some(names_the_infrastructure(&runner, &names));
}

/// Checks every runner of the application's for whether it names the infrastructure.
///
/// # Panics
///
/// Where there are no runners, or the application's specs, the infrastructure's steps, or a file
/// or folder among them cannot be read.
#[when(expr = "every runner of the application's is checked")]
fn every_runner_is_checked(world: &mut Layers) {
    let names = the_infrastructures_names(&the_applications_runners());
    let runners = the_applications_runner_files();
    assert!(!runners.is_empty(), "There was nothing to check.");
    world.every_named = Some(
        runners
            .into_iter()
            .filter(|path| a_runner_is_named(&fs::read_to_string(path).expect("a runner"), &names))
            .collect(),
    );
}

/// Checks whether the file given names the web tier.
///
/// # Panics
///
/// Where nothing has been given yet.
#[when(expr = "it is checked for the web tier")]
fn it_is_checked_for_the_web_tier(world: &mut Layers) {
    let (_, text) = world.given.clone().expect("Nothing was given to check.");
    let names = the_web_tiers_names(&world.web_tiers_files);
    world.named = Some(names_the_web_tier(&text, &names));
}

/// Checks every file of a layer's steps for whether it names the web tier.
///
/// # Panics
///
/// Where `layers` is not a layer beneath the web tier, that layer has no files, or its specs, the
/// web tier's, or a file or folder among them cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "every file of the {word} steps is checked for the web tier")]
fn every_file_of_a_layer_is_checked_for_the_web_tier(world: &mut Layers, layers: String) {
    let layer = layers.trim_end_matches("'s");
    assert!(
        THE_LAYERS_BENEATH_THE_WEB_TIER.contains(&layer),
        "{layer} is not a layer beneath the web tier."
    );
    let names = the_web_tiers_names(&the_web_tiers_files());
    let files = every_file(&specs().join(layer), ".rs");
    assert!(!files.is_empty(), "There was nothing to check.");
    world.every_named = Some(
        files
            .into_iter()
            .filter(|path| names_the_web_tier(&fs::read_to_string(path).expect("a file"), &names))
            .collect(),
    );
}

/// Checks the file was found to name the other layer.
///
/// # Panics
///
/// Where it was not, or nothing has been checked yet.
#[then(expr = "it is named")]
fn it_is_named(world: &mut Layers) {
    assert_eq!(world.named, Some(true), "It was not named.");
}

/// Checks the file was found not to name the other layer.
///
/// # Panics
///
/// Where it was, or nothing has been checked yet.
#[then(expr = "it is not named")]
fn it_is_not_named(world: &mut Layers) {
    assert_eq!(world.named, Some(false), "It was named.");
}

/// Checks none of the files checked names the other layer.
///
/// # Panics
///
/// Where any of them does, or every file of a kind has not been checked yet.
#[then(expr = "none of them is named")]
fn none_is_named(world: &mut Layers) {
    let named = world.every_named.as_ref().expect("Nothing was checked.");
    assert!(named.is_empty(), "These are named: {named:?}");
}

/// What the runner carries out of these steps: `layers.feature`.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::of::<Layers>("specs/application/layers.feature")
}
