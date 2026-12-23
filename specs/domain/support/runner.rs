//! What a runner of a layer's specs is made of, that of specs/domain (`domain.rs`) and that of
//! specs/application (`application.rs`): which features and scenarios a run was told to carry out,
//! what each steps file carries out, the steps files and features nobody carries out, and carrying
//! them all out one after another (`domain.feature`, `application.feature`).
//!
//! Each steps file is carried out by its own world, run by cucumber-rs on its own features, and
//! not by one world for all of them as specs/web has: a steps file of the domain defines its steps
//! for its own world, and two of them may say the same words and mean different things by them.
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
    /// `--shard`: which share of the steps files, counted from 1, and how many shares there are.
    shard: Option<(usize, usize)>,
    /// What it was told, as it is said back where it matched nothing.
    told: Vec<String>,
}

impl Chosen {
    /// What the run was told, as `--input`, `--name` and `--shard`, each followed by its value or
    /// joined to it by `=`.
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
            if option != "--input" && option != "--name" && option != "--shard" {
                return Err(format!(
                    "The runner takes --input, --name and --shard, and not: {option}"
                ));
            }
            let Some(value) = value.or_else(|| told.next()) else {
                return Err(format!("{option} is followed by what it chooses."));
            };
            let again = match option.as_str() {
                "--input" => chosen.input.is_some(),
                "--name" => chosen.name.is_some(),
                _ => chosen.shard.is_some(),
            };
            if again {
                // A second would otherwise take the place of the first, and the run would quietly
                // carry out something other than it was asked.
                return Err(format!("The runner is told {option} once."));
            }
            if option == "--shard" {
                chosen.shard = Some(share(&value).ok_or_else(|| {
                    format!(
                        "--shard {value} is not a share: it is written as the share and how many \
                         there are, as 2/8."
                    )
                })?);
                continue;
            }
            // Only what chooses features and scenarios, as it is said back where it chose none.
            chosen.told.push(format!("{option} {}", quoted(&value)));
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

    /// Whether the steps file at `place` in the runner's list, counted from 0, is in the run's
    /// share: every one, where it was told none.
    fn in_share(&self, place: usize) -> bool {
        self.shard
            .is_none_or(|(share, shares)| place % shares == share - 1)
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

/// The share `written` says, as `2/8`: which, counted from 1, and how many there are. None where it
/// says no such share.
fn share(written: &str) -> Option<(usize, usize)> {
    let (share, shares) = written.split_once('/')?;
    let (share, shares) = (share.parse().ok()?, shares.parse().ok()?);
    (1..=shares).contains(&share).then_some((share, shares))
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

/// Which scenarios of which features a world is to carry out, as cucumber-rs's `filter_run` is
/// handed it.
pub type Filter = Box<
    dyn Fn(
        &cucumber::gherkin::Feature,
        Option<&cucumber::gherkin::Rule>,
        &cucumber::gherkin::Scenario,
    ) -> bool,
>;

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
        Self::with_owns(features, owns, |features, filter| {
            let writer = futures::executor::block_on(
                W::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter),
            );
            !writer.execution_has_failed()
        })
    }

    /// The feature file, or every feature file in the folder and beneath it, at `features`, from
    /// the root of the repository, carried out by `run`, for a world that is run otherwise than
    /// `of` runs one: on a runtime of its own, with hooks, or a scenario at a time. `run` is handed
    /// the features and the filter to hand cucumber-rs's `filter_run`, without letting cucumber-rs
    /// read the command line, and says whether they passed.
    pub fn with(features: &str, run: impl Fn(PathBuf, Filter) -> bool + 'static) -> Self {
        Self::with_owns(features, Arc::new(|_| true), run)
    }

    fn with_owns(
        features: &str,
        owns: Owns,
        run: impl Fn(PathBuf, Filter) -> bool + 'static,
    ) -> Self {
        let path = root().join(features);
        let owned = Arc::clone(&owns);
        Self {
            features: features.to_owned(),
            owns,
            run: Box::new(move |chosen| {
                let (chosen, owns) = (chosen.clone(), Arc::clone(&owned));
                run(
                    path.clone(),
                    Box::new(move |feature, _, scenario| {
                        feature
                            .path
                            .as_deref()
                            .is_some_and(|path| owns(path) && chosen.feature(path))
                            && chosen.scenario(&scenario.name)
                    }),
                )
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

    /// The command that carries out its features again on their own, in src/, with the runner
    /// that is the test target `target`: the feature file, or every feature file in its folder and
    /// beneath it, those of steps beside them included.
    fn again(&self, target: &str) -> String {
        let input = if root().join(&self.features).is_dir() {
            format!("{}/**/*.feature", self.features)
        } else {
            self.features.clone()
        };
        format!(
            "cargo test --locked --test {target} -- --input {}",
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
/// `every` carries out, in the order of their names. A feature beside one of `elsewhere`, steps
/// files from `folder` that another runner carries out, is carried out by it, as each of those
/// carries out the feature beside it named as it is, and every feature in a folder named as it is,
/// which is what a feature split along its rules becomes. A feature beside steps of Cucumber.js's,
/// a `.steps.ts` file named as it is, is the repository's own tooling's, which Cucumber.js carries
/// out and no runner of cargo's (`infrastructure.feature`).
pub fn features_not_carried_out(
    folder: &Path,
    every: &[(&str, Carried)],
    elsewhere: &[String],
) -> Vec<String> {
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
        .filter(|within| {
            let beside = within
                .strip_suffix(".feature")
                .map(|stem| format!("{stem}.steps.rs"));
            !beside.is_some_and(|beside| elsewhere.contains(&beside))
        })
        .filter(|within| {
            let folder_of = Path::new(within)
                .parent()
                .filter(|of| !of.as_os_str().is_empty());
            !folder_of.is_some_and(|of| {
                of.file_name().is_some_and(|name| {
                    let steps = of.join(format!("{}.steps.rs", name.to_string_lossy()));
                    elsewhere.contains(&steps.to_string_lossy().replace('\\', "/"))
                })
            })
        })
        .filter(|within| {
            within
                .strip_suffix(".feature")
                .is_none_or(|stem| !folder.join(format!("{stem}.steps.ts")).is_file())
        })
        .collect();
    named.sort();
    named
}

/// The steps files in `folder`, from it with forward slashes, that the runner `runner` carries
/// out, as the `#[path]` of each of its modules names them, whether or not they are there.
///
/// # Panics
///
/// Where the runner cannot be read.
pub fn steps_of(runner: &Path, folder: &Path) -> Vec<String> {
    let written = std::fs::read_to_string(runner).expect("the runner");
    let beside = runner.parent().expect("the runner's folder");
    let folder = lexically(folder);
    written
        .lines()
        .filter_map(|line| line.trim().strip_prefix("#[path = \"")?.strip_suffix("\"]"))
        .filter(|path| path.ends_with(".steps.rs"))
        .filter_map(|path| {
            lexically(&beside.join(path))
                .strip_prefix(&folder)
                .ok()
                .map(|within| within.to_string_lossy().replace('\\', "/"))
        })
        .collect()
}

/// `path` with each `..` taking away the folder before it and each `.` left out, without asking
/// the file system, which would need the path to be there.
pub fn lexically(path: &Path) -> PathBuf {
    let mut made = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                made.pop();
            }
            _ => made.push(part),
        }
    }
    made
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

/// Carries out the chosen features of each steps file, one after another, each by its own world,
/// for the runner that is the test target `target`.
/// A steps file none of whose features were chosen is not carried out, so that a run told one
/// feature says nothing of the others.
pub fn carry_out(target: &str, every: &[(&str, Carried)], chosen: &Chosen) -> Ran {
    let mut ran = Ran::default();
    for (place, (steps, carried)) in every.iter().enumerate() {
        if !chosen.in_share(place) || carried.chosen(chosen).is_empty() {
            continue;
        }
        ran.carried += 1;
        if !(carried.run)(chosen) {
            ran.failed.push(Failed {
                steps: (*steps).to_owned(),
                again: carried.again(target),
            });
        }
    }
    // A run told features or scenarios that chose none fails, since a path or a name mistyped
    // would otherwise carry out nothing and read as passing. A share is asked whether any share
    // would have chosen some, since what it was told may be another's.
    let chose_some = if chosen.shard.is_some() {
        every
            .iter()
            .any(|(_, carried)| !carried.chosen(chosen).is_empty())
    } else {
        ran.carried > 0
    };
    if !chose_some && !chosen.told.is_empty() {
        ran.matched_nothing = Some(chosen.told.join(" "));
    }
    ran
}

/// Runs a runner: reads what it was told from the command line, checks before anything is run
/// that every steps file in `folder`, from the root of the repository, is among `every` or
/// `elsewhere`, the steps files there that another runner carries out, that every
/// feature there is carried out by one of them and that each of `every` has features of its own,
/// and then carries out the chosen features of each of `every`, as the test target `target`. Says
/// what it found and did, and whether the run passed.
pub fn run(target: &str, folder: &str, every: &[(&str, Carried)], elsewhere: &[String]) -> bool {
    let chosen = match Chosen::told(std::env::args().skip(1)) {
        Ok(chosen) => chosen,
        Err(said) => {
            eprintln!("{said}");
            return false;
        }
    };
    let steps: Vec<&str> = every
        .iter()
        .map(|(steps, _)| *steps)
        .chain(elsewhere.iter().map(String::as_str))
        .collect();
    let specs = root().join(folder);
    // Before anything is run, since a feature that nobody carries out would go unrun, and a run
    // that left it out would read as passing (domain.feature).
    let unrun = [
        (
            format!("These steps files of {folder} are not carried out by its runner:"),
            not_carried_out(&specs, &steps),
        ),
        (
            format!("These features of {folder} are carried out by no steps:"),
            features_not_carried_out(&specs, every, elsewhere),
        ),
        (
            "These steps have no features of their own where they say their features are:"
                .to_owned(),
            without_features(every)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        ),
    ];
    let mut any = false;
    for (said, named) in &unrun {
        if named.is_empty() {
            continue;
        }
        any = true;
        eprintln!("{said}");
        for one in named {
            eprintln!("  {one}");
        }
    }
    if any {
        return false;
    }
    let ran = carry_out(target, every, &chosen);
    println!("{}", ran.said());
    ran.passed()
}
