//! Which scenarios a run failed: said once the run's summary has been, and kept in
//! `web-failed.txt` among the reports (`web.feature`). A run of every feature is long enough that
//! what it printed of a failure as it happened has gone from the terminal by the end, and the
//! summary cucumber-rs prints says how many failed and not which.
//!
//! A writer about the one the run already had, which hands it every event as it was and only
//! listens: a scenario is taken to have failed where a step, a step of its background or a hook
//! of it failed, which is what cucumber-rs counts as failed. It sits within `fail_on_skipped`, so
//! a step no definition matched has been made a failure by the time it is heard here.
use std::path::PathBuf;

use cucumber::event::{Cucumber, Feature, Hook, RetryableScenario, Rule, Scenario, Step};
use cucumber::{Event, World, Writer, gherkin, parser, writer};

use super::site::root;

/// A scenario that failed, as it is said and kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Failed {
    /// Its feature file, from the root of the repository where it is under it.
    feature: String,
    /// The line it is on, or for an example of an outline the line of that example.
    line: usize,
    /// Its name.
    name: String,
}

impl Failed {
    /// As it is kept and said: where it is, and then its name.
    fn said(&self) -> String {
        format!("{}:{}  {}", self.feature, self.line, self.name)
    }

    /// How to run it alone, in `src/`. cucumber-rs reads `--name` as a regular expression, so the
    /// name is escaped and held to the whole of it; the path is a glob to the runner, so glob's
    /// own characters are escaped in it; and both are quoted for a shell.
    fn run_alone(&self) -> String {
        let glob: String = self
            .feature
            .chars()
            .flat_map(|character| {
                let escaped = matches!(character, '*' | '?' | '[' | ']' | '{' | '}' | '\\');
                escaped.then_some('\\').into_iter().chain([character])
            })
            .collect();
        format!(
            "cargo test --locked --test web -- --input {} --name {}",
            quoted(&glob),
            quoted(&format!("^{}$", regex::escape(&self.name)))
        )
    }
}

/// `text` as a shell reads it back whole: in single quotes, an apostrophe in it closed out of
/// them and escaped.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// A feature file's path as it is said: from the root of the repository, with forward slashes,
/// or whole where it is not under the root, as the features some scenarios write are not.
fn said_path(path: Option<&PathBuf>) -> String {
    let Some(path) = path else {
        return "(a feature with no file)".to_owned();
    };
    let root = root();
    // A path the runner was given as `./specs/…` is the same feature as `specs/…`.
    let path = path.strip_prefix(&root).unwrap_or(path);
    path.strip_prefix(".")
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Where the names are kept: among the other reports, wherever the run was told to put them.
fn kept_in() -> PathBuf {
    root()
        .join(std::env::var("CUCUMBER_REPORTS_FOLDER").unwrap_or_else(|_| "reports".to_owned()))
        .join("web-failed.txt")
}

/// Writes the names afresh, a line to each, and none for a run that has none. A file that cannot
/// be written is said and not panicked on: a panic here would leave `main` before it stops the
/// browser and the site, and the run would never end.
fn keep(lines: &[String]) {
    let file = kept_in();
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    let written = file
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&file, text));
    if let Err(failure) = written {
        eprintln!("{} could not be written: {failure}", file.display());
    }
}

/// Whether an event of a scenario says it failed.
fn failed<W>(event: &Scenario<W>) -> bool {
    matches!(
        event,
        Scenario::Step(_, Step::Failed(..))
            | Scenario::Background(_, Step::Failed(..))
            | Scenario::Hook(_, Hook::Failed(..))
    )
}

/// The run's writer, listened to for the scenarios that failed.
#[derive(Debug)]
pub struct Failures<Wr> {
    writer: Wr,
    failed: Vec<Failed>,
    /// What was said of each feature file that could not be read, which fails a run without any
    /// scenario of it failing.
    unread: Vec<String>,
}

impl<Wr> Failures<Wr> {
    /// Listens to `writer`, which says everything else.
    pub const fn new(writer: Wr) -> Self {
        Self {
            writer,
            failed: Vec::new(),
            unread: Vec::new(),
        }
    }

    /// Notes a scenario as failed, once however many of its steps fail.
    fn note(&mut self, feature: &gherkin::Feature, scenario: &gherkin::Scenario) {
        let failed = Failed {
            feature: said_path(feature.path.as_ref()),
            line: scenario.position.line,
            name: scenario.name.clone(),
        };
        if !self.failed.contains(&failed) {
            self.failed.push(failed);
        }
    }

    /// What is kept: a line to each scenario that failed, and to each feature that could not be
    /// read.
    fn lines(&self) -> Vec<String> {
        self.failed
            .iter()
            .map(Failed::said)
            .chain(
                self.unread
                    .iter()
                    .map(|said| format!("could not be read: {said}")),
            )
            .collect()
    }

    /// Says, after the summary, which scenarios failed and how to run each again, and which
    /// features could not be read.
    fn say(&self) {
        if !self.unread.is_empty() {
            println!("\nFeature files that could not be read:");
            for said in &self.unread {
                println!("  {said}");
            }
        }
        if self.failed.is_empty() {
            return;
        }
        let count = self.failed.len();
        println!(
            "\n{count} scenario{} failed, kept in {}:",
            if count == 1 { "" } else { "s" },
            said_path(Some(&kept_in()))
        );
        for one in &self.failed {
            println!("  {}", one.said());
        }
        println!("\nTo run one again on its own, in src/:");
        for one in &self.failed {
            println!("  {}", one.run_alone());
        }
    }
}

impl<W, Wr> Writer<W> for Failures<Wr>
where
    W: World,
    Wr: Writer<W>,
{
    type Cli = Wr::Cli;

    async fn handle_event(&mut self, event: parser::Result<Event<Cucumber<W>>>, cli: &Self::Cli) {
        let (mut started, mut finished) = (false, false);
        match &event {
            Err(unread) => self.unread.push(unread.to_string()),
            Ok(happened) => match &happened.value {
                Cucumber::Started => started = true,
                Cucumber::Finished => finished = true,
                // A failure that will be tried again is not yet a failure, and cucumber-rs counts
                // only the last try's.
                Cucumber::Feature(
                    feature,
                    Feature::Scenario(scenario, RetryableScenario { event, retries })
                    | Feature::Rule(
                        _,
                        Rule::Scenario(scenario, RetryableScenario { event, retries }),
                    ),
                ) if failed(event) && retries.is_none_or(|retries| retries.left == 0) => {
                    self.note(feature, scenario);
                }
                _ => {}
            },
        }
        self.writer.handle_event(event, cli).await;
        // Emptied as the run starts, so that a run that stops before its end does not leave the
        // last run's names to be read as its own.
        if started {
            keep(&[]);
        }
        if finished {
            self.say();
            keep(&self.lines());
        }
    }
}

impl<W, Wr> writer::Stats<W> for Failures<Wr>
where
    W: World,
    Wr: writer::Stats<W>,
{
    fn passed_steps(&self) -> usize {
        self.writer.passed_steps()
    }

    fn skipped_steps(&self) -> usize {
        self.writer.skipped_steps()
    }

    fn failed_steps(&self) -> usize {
        self.writer.failed_steps()
    }

    fn retried_steps(&self) -> usize {
        self.writer.retried_steps()
    }

    fn parsing_errors(&self) -> usize {
        self.writer.parsing_errors()
    }

    fn hook_errors(&self) -> usize {
        self.writer.hook_errors()
    }

    fn execution_has_failed(&self) -> bool {
        self.writer.execution_has_failed()
    }
}

// Every event is handed on as it came and in the order it came, so what the writer within is
// told is as normalised as it would have been without this.
impl<Wr: writer::Normalized> writer::Normalized for Failures<Wr> {}
