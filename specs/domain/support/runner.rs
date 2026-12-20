//! What the runner of specs/domain (`domain.rs`) is made of: which features and scenarios a run
//! was told to carry out, what each steps file carries out, the steps files nobody carries out,
//! and carrying them all out one after another (`domain.feature`).
//!
//! Each steps file is a world of its own, run by cucumber-rs on its own features, and not one
//! world for all of them as specs/web has: a steps file of the domain defines its steps for its
//! own world, and two of them may say the same words and mean different things by them.
//!
//! cucumber-rs is not let read the command line itself. Told `--input`, it would read the same
//! features for every world in place of each one's own, and told `--name`, it would drop the
//! filter that keeps an aggregate's world to its own features. The runner reads both instead,
//! and hands each world a filter that holds them and its own features together.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cucumber::gherkin::{Feature, GherkinEnv};
use cucumber::writer::Stats as _;
use globset::{GlobBuilder, GlobMatcher};
use regex::Regex;

/// The root of the repository, which every path the runner is told or says is from.
///
/// # Panics
///
/// Where the root cannot be found from the crate's folder, which Cargo fixes when it builds.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the root of the repository")
}

/// `path` as it is said and matched against `--input`: from the root of the repository, with
/// forward slashes, or whole where it is not under the root.
fn said(path: &Path) -> String {
    let root = root();
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    path.strip_prefix(&root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// `text` as a shell reads it back whole: in single quotes, an apostrophe in it closed out of
/// them and escaped.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// Which features and which scenarios a run was told to carry out. Told neither, it carries out
/// every one.
#[derive(Clone, Debug, Default)]
pub struct Chosen {
    /// `--input`: a glob of feature files, from the root of the repository.
    input: Option<GlobMatcher>,
    /// `--name`: what a scenario's name is to match.
    name: Option<Regex>,
    /// What it was told, as it is said back where it matched nothing.
    told: Vec<String>,
}

impl Chosen {
    /// What the run was told, as `--input` and `--name`, each followed by its value or joined to
    /// it by `=`.
    ///
    /// # Errors
    ///
    /// What is said of anything else it was told, of an option with no value, and of a glob or a
    /// regular expression that cannot be read.
    pub fn told(told: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut chosen = Self::default();
        let mut told = told.into_iter();
        while let Some(word) = told.next() {
            let (option, value) = match word.split_once('=') {
                Some((option, value)) => (option.to_owned(), Some(value.to_owned())),
                None => (word, None),
            };
            if option != "--input" && option != "--name" {
                return Err(format!(
                    "The runner of specs/domain takes --input and --name, and not: {option}"
                ));
            }
            let Some(value) = value.or_else(|| told.next()) else {
                return Err(format!("{option} is followed by what it chooses."));
            };
            chosen.told.push(format!("{option} {}", quoted(&value)));
            let again = if option == "--input" {
                chosen.input.is_some()
            } else {
                chosen.name.is_some()
            };
            if again {
                // A second would otherwise take the place of the first, and the run would quietly
                // carry out something other than it was asked.
                return Err(format!("The runner is told {option} once."));
            }
            if option == "--input" {
                // As a glob of feature files is read elsewhere: `*` does not reach into a folder
                // within, and `**` does.
                let glob = GlobBuilder::new(&value)
                    .literal_separator(true)
                    .build()
                    .map_err(|failure| format!("--input {value} is not a glob: {failure}"))?;
                chosen.input = Some(glob.compile_matcher());
            } else {
                let name = Regex::new(&value).map_err(|failure| {
                    format!("--name {value} is not a regular expression: {failure}")
                })?;
                chosen.name = Some(name);
            }
        }
        Ok(chosen)
    }

    /// Whether the feature file at `path` was chosen.
    fn feature(&self, path: &Path) -> bool {
        self.input
            .as_ref()
            .is_none_or(|input| input.is_match(said(path)))
    }

    /// Whether a scenario named `name` was chosen.
    fn scenario(&self, name: &str) -> bool {
        self.name
            .as_ref()
            .is_none_or(|chosen| chosen.is_match(name))
    }

    /// Whether the feature file at `path` has a scenario that was chosen. One that cannot be read
    /// is taken to have one, so that cucumber-rs reads it and fails the run for it.
    ///
    /// An example of an outline is matched by its name as cucumber-rs carries it out, with what
    /// its row of the examples says in place of each `<placeholder>`, since that is the name
    /// cucumber-rs matches `--name` against, and so the name a run is told to choose it by.
    fn has_a_scenario(&self, path: &Path) -> bool {
        if self.name.is_none() {
            return true;
        }
        let Ok(feature) = Feature::parse_path(path, GherkinEnv::default()) else {
            return true;
        };
        feature
            .scenarios
            .iter()
            .chain(feature.rules.iter().flat_map(|rule| &rule.scenarios))
            .flat_map(carried_out_as)
            .any(|name| self.scenario(&name))
    }
}

/// The names `scenario` is carried out by: its own, or for an outline the name of each example,
/// with what the example's row says in place of each placeholder of its column.
fn carried_out_as(scenario: &cucumber::gherkin::Scenario) -> Vec<String> {
    if scenario.examples.is_empty() {
        return vec![scenario.name.clone()];
    }
    let mut names = Vec::new();
    for table in scenario
        .examples
        .iter()
        .filter_map(|examples| examples.table.as_ref())
    {
        let Some((columns, rows)) = table.rows.split_first() else {
            continue;
        };
        for row in rows {
            let name = columns
                .iter()
                .zip(row)
                .fold(scenario.name.clone(), |name, (column, value)| {
                    name.replace(&format!("<{column}>"), value)
                });
            names.push(name);
        }
    }
    names
}

/// Which feature files under a steps file's features are its own.
type Owns = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

/// What a steps file carries out: its features, and the world that carries them out.
pub struct Carried {
    /// A feature file, or a folder of them, from the root of the repository.
    features: String,
    owns: Owns,
    /// Carries out the chosen features and scenarios, and says whether they passed.
    run: Box<dyn Fn(&Chosen) -> bool>,
}

impl std::fmt::Debug for Carried {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Carried")
            .field("features", &self.features)
            .finish_non_exhaustive()
    }
}

impl Carried {
    /// The feature file, or every feature file in the folder and beneath it, at `features`, from
    /// the root of the repository, carried out by the world `W`.
    pub fn of<W>(features: &str) -> Self
    where
        W: cucumber::World + cucumber::codegen::WorldInventory + std::fmt::Debug,
    {
        Self::by::<W>(features, Arc::new(|_| true))
    }

    /// The feature files in the folder `features` and beneath it that `owns` says are the
    /// aggregate's, carried out by the world `W`.
    pub fn aggregate<W>(
        features: &str,
        owns: impl Fn(&Path) -> bool + Send + Sync + 'static,
    ) -> Self
    where
        W: cucumber::World + cucumber::codegen::WorldInventory + std::fmt::Debug,
    {
        Self::by::<W>(features, Arc::new(owns))
    }

    /// Carried out by cucumber-rs, with no step left without a definition, since a scenario that
    /// quietly did nothing would read as one that passed.
    fn by<W>(features: &str, owns: Owns) -> Self
    where
        W: cucumber::World + cucumber::codegen::WorldInventory + std::fmt::Debug,
    {
        let path = root().join(features);
        let owned = Arc::clone(&owns);
        Self {
            features: features.to_owned(),
            owns,
            run: Box::new(move |chosen| {
                let (chosen, owns) = (chosen.clone(), Arc::clone(&owned));
                let writer = futures::executor::block_on(
                    W::cucumber()
                        .with_default_cli()
                        .fail_on_skipped()
                        .filter_run(path.clone(), move |feature, _, scenario| {
                            feature
                                .path
                                .as_deref()
                                .is_some_and(|path| owns(path) && chosen.feature(path))
                                && chosen.scenario(&scenario.name)
                        }),
                );
                !writer.execution_has_failed()
            }),
        }
    }

    /// Stands in for a steps file whose features, at `features` from the root of the
    /// repository, all pass or all fail, without carrying out any of them.
    pub fn stand_in(features: &str, passes: bool) -> Self {
        Self {
            features: features.to_owned(),
            owns: Arc::new(|_| true),
            run: Box::new(move |_| passes),
        }
    }

    /// Its own feature files, whatever the run chose.
    fn own(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        feature_files(&root().join(&self.features), &mut found);
        found.retain(|path| (self.owns)(path));
        found
    }

    /// The feature files of its own that the run chose.
    fn chosen(&self, chosen: &Chosen) -> Vec<PathBuf> {
        let mut found = self.own();
        found.retain(|path| chosen.feature(path) && chosen.has_a_scenario(path));
        found
    }

    /// The command that carries out its features again on their own, in src/: the feature file,
    /// or every feature file in its folder and beneath it, those of steps beside them included.
    fn again(&self) -> String {
        let input = if root().join(&self.features).is_dir() {
            format!("{}/**/*.feature", self.features)
        } else {
            self.features.clone()
        };
        format!(
            "cargo test --locked --test domain -- --input {}",
            quoted(&input)
        )
    }
}

/// Adds the feature files at `path` to `found`: the file itself, or every one in the folder and
/// beneath it.
fn feature_files(path: &Path, found: &mut Vec<PathBuf>) {
    if path.is_file() {
        if path
            .extension()
            .is_some_and(|extension| extension == "feature")
        {
            found.push(path.to_path_buf());
        }
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        feature_files(&entry.path(), found);
    }
}

/// The steps files in `folder` and beneath it, from `folder` with forward slashes, that are not
/// among `carried`, in the order of their names.
pub fn not_carried_out(folder: &Path, carried: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    steps_files(folder, folder, &mut found);
    found.retain(|file| !carried.contains(&file.as_str()));
    found.sort();
    found
}

/// Adds the steps files in `path` and beneath it to `found`, from `folder`.
fn steps_files(folder: &Path, path: &Path, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            steps_files(folder, &path, found);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".steps.rs"))
            && let Ok(within) = path.strip_prefix(folder)
        {
            found.push(within.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The feature files in `folder` and beneath it, from `folder` with forward slashes, that none of
/// `every` carries out, in the order of their names.
pub fn features_not_carried_out(folder: &Path, every: &[(&str, Carried)]) -> Vec<String> {
    let carried: Vec<PathBuf> = every
        .iter()
        .flat_map(|(_, carried)| carried.own())
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    let mut found = Vec::new();
    feature_files(folder, &mut found);
    let mut named: Vec<String> = found
        .iter()
        .filter(|path| {
            path.canonicalize()
                .map_or(true, |path| !carried.contains(&path))
        })
        .filter_map(|path| path.strip_prefix(folder).ok())
        .map(|within| within.to_string_lossy().replace('\\', "/"))
        .collect();
    named.sort();
    named
}

/// The steps files among `every` that have no feature of their own to carry out: their features
/// are not where they say, or every one of them is another's.
pub fn without_features<'a>(every: &[(&'a str, Carried)]) -> Vec<&'a str> {
    every
        .iter()
        .filter(|(_, carried)| carried.own().is_empty())
        .map(|(steps, _)| *steps)
        .collect()
}

/// A steps file whose features failed, and how to carry them out again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed {
    /// The steps file, as the runner names it.
    pub steps: String,
    /// The command that carries out its features again, in src/.
    pub again: String,
}

/// What a run of the steps files did.
#[derive(Debug, Default)]
pub struct Ran {
    /// How many steps files had features the run chose, and carried them out.
    pub carried: usize,
    /// Those whose features failed.
    pub failed: Vec<Failed>,
    /// What the run was told, where it was told features or scenarios and none matched.
    pub matched_nothing: Option<String>,
}

impl Ran {
    /// Whether every feature carried out passed.
    pub const fn passed(&self) -> bool {
        self.failed.is_empty() && self.matched_nothing.is_none()
    }

    /// What is said once the run is over: how many steps files' features were carried out, and
    /// which failed and how to carry each out again, since by then what was said of a failure as
    /// it happened has scrolled out of the terminal.
    pub fn said(&self) -> String {
        let count = self.carried;
        let mut lines = vec![
            String::new(),
            format!(
                "The features of {count} steps file{} carried out: {}",
                if count == 1 { "" } else { "s" },
                if self.passed() { "passed" } else { "FAILED" }
            ),
        ];
        if let Some(told) = &self.matched_nothing {
            lines.push(format!("\nNothing matched what the run was told: {told}"));
        }
        if !self.failed.is_empty() {
            lines.push("\nThe features of these steps failed:".to_owned());
            lines.extend(
                self.failed
                    .iter()
                    .map(|failed| format!("  {}", failed.steps)),
            );
            lines.push("\nTo carry out each one's again on their own, in src/:".to_owned());
            lines.extend(
                self.failed
                    .iter()
                    .map(|failed| format!("  {}", failed.again)),
            );
        }
        lines.join("\n")
    }
}

/// Carries out the chosen features of each steps file, one after another, each by its own world.
/// A steps file none of whose features were chosen is not carried out, so that a run told one
/// feature says nothing of the others.
pub fn carry_out(every: &[(&str, Carried)], chosen: &Chosen) -> Ran {
    let mut ran = Ran::default();
    for (steps, carried) in every {
        if carried.chosen(chosen).is_empty() {
            continue;
        }
        ran.carried += 1;
        if !(carried.run)(chosen) {
            ran.failed.push(Failed {
                steps: (*steps).to_owned(),
                again: carried.again(),
            });
        }
    }
    // A run told features or scenarios that chose none fails, since a path or a name mistyped
    // would otherwise carry out nothing and read as passing.
    if ran.carried == 0 && !chosen.told.is_empty() {
        ran.matched_nothing = Some(chosen.told.join(" "));
    }
    ran
}
