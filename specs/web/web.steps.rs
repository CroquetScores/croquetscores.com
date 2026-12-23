//! The steps of `web.feature`: the runner run over a feature of the scenario's own, written to a
//! folder of the scenario's in `temp/`, outside `specs/web` so that a run of `specs/web` does not
//! run it, and under the root since the runner reads `--input` as a glob from there. The
//! runner is this program, run again as a process of its own and told only that feature and a
//! folder of the scenario's for its reports, so that it neither runs `specs/web` nor writes over
//! the reports of the run it is inside. Each of its scenarios starts a site of its own as every
//! scenario of the runner does, which is most of the time these take.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};

use crate::support::running::site::{random_hex, root};
use crate::support::world::WebWorld;

/// A step that the runner has a definition for, and that passes.
const PASSES: &str = "a step of web.feature's own that passes";
/// A step that the runner has no definition for, which it fails on.
const FAILS: &str = "a step of web.feature's own that no step definition matches";

#[given(expr = "a step of web.feature's own that passes")]
async fn passes(_world: &mut WebWorld) {}

/// The feature the scenario wrote, the folder it is in and the lines its scenarios are on.
struct Written {
    /// From the root of the repository.
    folder: String,
    text: String,
    /// The line each scenario is on, by its name.
    lines: HashMap<String, usize>,
    /// The line of the second example of the outline, where there is one.
    second_example: Option<usize>,
}

impl Written {
    /// The feature file, from the root of the repository.
    fn feature(&self) -> String {
        format!("{}/web_runner.feature", self.folder)
    }

    fn reports(&self) -> PathBuf {
        root().join(&self.folder).join("reports")
    }

    fn kept(&self) -> PathBuf {
        self.reports().join("web-failed.txt")
    }

    /// The line the next line added will be on.
    fn next_line(&self) -> usize {
        self.text.lines().count() + 1
    }

    fn line_of(&self, name: &str) -> usize {
        *self
            .lines
            .get(name)
            .unwrap_or_else(|| panic!("The feature has no scenario {name}."))
    }
}

// The folder goes with the scenario, whatever it ended in.
impl Drop for Written {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(root().join(&self.folder));
    }
}

// Made with a folder of its own the first time a step of the scenario writes.
impl Default for Written {
    fn default() -> Self {
        let folder = format!("temp/web-runner-{}", random_hex(8));
        std::fs::create_dir_all(root().join(&folder)).expect("the scenario's folder");
        Self {
            folder,
            text: String::new(),
            lines: HashMap::new(),
            second_example: None,
        }
    }
}

fn written(world: &mut WebWorld) -> &mut Written {
    world.kept_mut::<Written>()
}

#[given(expr = "a feature named {string}")]
async fn a_feature(world: &mut WebWorld, name: String) {
    written(world).text = format!("Feature: {name}\n\n");
}

fn add_scenario(world: &mut WebWorld, name: &str, step: &str) {
    let written = written(world);
    let line = written.next_line();
    written.lines.insert(name.to_owned(), line);
    write!(written.text, "  Scenario: {name}\n    Given {step}\n\n").expect("a String takes it");
}

#[given(expr = "in it a scenario {string} that passes")]
async fn a_scenario_that_passes(world: &mut WebWorld, name: String) {
    add_scenario(world, &name, PASSES);
}

#[given(expr = "in it a scenario {string} that fails")]
async fn a_scenario_that_fails(world: &mut WebWorld, name: String) {
    add_scenario(world, &name, FAILS);
}

#[given(expr = "in it a scenario outline {string} whose second example fails")]
async fn an_outline(world: &mut WebWorld, name: String) {
    let written = written(world);
    let line = written.next_line();
    written.lines.insert(name.clone(), line);
    write!(
        written.text,
        "  Scenario Outline: {name}\n    Given <step>\n\n    Examples:\n      | step |\n      | {PASSES} |\n"
    )
    .expect("a String takes it");
    written.second_example = Some(written.next_line());
    write!(written.text, "      | {FAILS} |\n\n").expect("a String takes it");
}

#[given(expr = "web-failed.txt names a scenario of an earlier run")]
async fn named_before(world: &mut WebWorld) {
    let written = written(world);
    std::fs::create_dir_all(written.reports()).expect("the scenario's reports");
    std::fs::write(written.kept(), "specs/web/earlier.feature:3  Earlier\n")
        .expect("the names of an earlier run");
}

/// What the runner said, and how it ended.
struct Ran {
    status: Option<i32>,
    said: String,
}

#[when(expr = "the web runner is run over that feature")]
async fn run(world: &mut WebWorld) {
    let written = written(world);
    std::fs::write(root().join(written.feature()), &written.text).expect("the scenario's feature");
    let output =
        tokio::process::Command::new(std::env::current_exe().expect("where this runner is"))
            .args(["--color", "never", "--input"])
            .arg(written.feature())
            .env("CUCUMBER_REPORTS_FOLDER", written.reports())
            .current_dir(root())
            .output()
            .await
            .expect("the runner, run again");
    world.keep(Ran {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    });
}

fn ran(world: &WebWorld) -> &Ran {
    world.kept::<Ran>().expect("The web runner was not run.")
}

fn the_written(world: &WebWorld) -> &Written {
    world
        .kept::<Written>()
        .expect("The scenario wrote no feature.")
}

/// What the runner said after its summary.
fn ending(world: &WebWorld) -> &str {
    let said = &ran(world).said;
    said.rfind("[Summary]").map_or_else(
        || panic!("The runner said no summary:\n{said}"),
        |at| &said[at..],
    )
}

#[then(expr = "the web runner fails")]
async fn fails(world: &mut WebWorld) {
    let ran = ran(world);
    assert_eq!(ran.status, Some(1), "{}", ran.said);
}

#[then(expr = "the web runner passes")]
async fn runner_passes(world: &mut WebWorld) {
    let ran = ran(world);
    assert_eq!(ran.status, Some(0), "{}", ran.said);
}

#[then(expr = "the web runner ends by naming {string} at the line it is on")]
async fn names_at_its_line(world: &mut WebWorld, name: String) {
    let written = the_written(world);
    let naming = format!("{}:{}  {name}", written.feature(), written.line_of(&name));
    let ending = ending(world);
    assert!(
        ending.contains(&naming),
        "{naming} is not named in:\n{ending}"
    );
}

#[then(expr = "the web runner ends by naming {string} at the line of the second example")]
async fn names_at_the_second_example(world: &mut WebWorld, name: String) {
    let written = the_written(world);
    let line = written.second_example.expect("The feature has no outline.");
    let naming = format!("{}:{line}  {name}", written.feature());
    let ending = ending(world);
    assert!(
        ending.contains(&naming),
        "{naming} is not named in:\n{ending}"
    );
}

#[then(expr = "the web runner does not end by naming {string}")]
async fn does_not_name(world: &mut WebWorld, name: String) {
    let ending = ending(world);
    assert!(
        !ending.contains(&format!("  {name}\n")),
        "{name} is named in:\n{ending}"
    );
}

#[then(expr = "the web runner says how to run {string} on its own, naming it so:")]
async fn says_how(world: &mut WebWorld, step: &Step, name: String) {
    let naming = step
        .docstring
        .as_deref()
        .expect("how the scenario is named, as a doc string")
        .trim();
    let how = format!(
        "cargo test --locked --test web -- --input '{}' {naming}",
        the_written(world).feature()
    );
    let ending = ending(world);
    assert!(
        ending.contains(&how),
        "How to run {name} on its own, {how}, is not said in:\n{ending}"
    );
}

fn kept_names(world: &WebWorld) -> String {
    let kept = the_written(world).kept();
    std::fs::read_to_string(&kept)
        .unwrap_or_else(|failure| panic!("{} was not written: {failure}", kept.display()))
}

#[then(expr = "web-failed.txt names {string} at the line it is on")]
async fn kept_at_its_line(world: &mut WebWorld, name: String) {
    let written = the_written(world);
    let naming = format!("{}:{}  {name}\n", written.feature(), written.line_of(&name));
    let kept = kept_names(world);
    assert!(kept.contains(&naming), "{naming} is not kept in:\n{kept}");
}

#[then(expr = "web-failed.txt does not name {string}")]
async fn not_kept(world: &mut WebWorld, name: String) {
    let kept = kept_names(world);
    assert!(
        !kept.contains(&format!("  {name}\n")),
        "{name} is kept in:\n{kept}"
    );
}

#[then(expr = "web-failed.txt names no scenario")]
async fn none_kept(world: &mut WebWorld) {
    let kept = kept_names(world);
    assert!(kept.is_empty(), "web-failed.txt still names:\n{kept}");
}
