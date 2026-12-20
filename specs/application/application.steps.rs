//! The steps of `application.feature`. What the runner is told is seen by running it again, as a
//! process of its own, over the application's own features. What it says of steps whose features
//! fail is seen by handing its parts a stand-in that fails, since no feature of the application's
//! is meant to fail. Which steps files and features it leaves to the other runner, and which steps
//! are defined twice, are seen in a folder of the scenario's own, outside the repository. Its
//! other checks are made of specs/application, and of what the runner over Postgres loads,
//! themselves.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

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
        "Feature: Written by application.feature\n",
    )
    .expect("the feature file");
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

/// Looks at what the runner over Postgres loads, as it declares it, for steps defined twice.
///
/// # Panics
///
/// Where the runner, or a file it loads, cannot be read.
#[when("the support the runner over Postgres loads is looked at for steps defined twice")]
fn what_the_runner_loads_looked_at(world: &mut Runs) {
    let root = root();
    world.named = defined_twice(
        &loaded_by(&root.join("specs/application/over_postgres.rs")),
        &root,
    );
}

/// Every file `file` declares as a module by its `#[path]`, but steps files, and every file each of
/// those declares in turn, in the order of their names. Each is named lexically, from the root of
/// the repository, so that a file declared twice is counted once.
///
/// # Panics
///
/// Where a file cannot be read.
fn loaded_by(file: &Path) -> Vec<PathBuf> {
    let mut loaded = std::collections::BTreeSet::new();
    let mut waiting = vec![file.to_path_buf()];
    while let Some(file) = waiting.pop() {
        let text = std::fs::read_to_string(&file).expect("a file the runner loads");
        let beside = file.parent().expect("the file's folder");
        for line in text.lines() {
            let Some(path) = line
                .trim()
                .strip_prefix("#[path = \"")
                .and_then(|path| path.strip_suffix("\"]"))
            else {
                continue;
            };
            if path.ends_with(".steps.rs") {
                continue;
            }
            let declared = lexically(&beside.join(path));
            if loaded.insert(declared.clone()) {
                waiting.push(declared);
            }
        }
    }
    loaded.into_iter().collect()
}

/// `path` with each `..` taking away the folder before it and each `.` left out.
fn lexically(path: &Path) -> PathBuf {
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

/// How a step is defined: by a cucumber expression, a regular expression, or words matched as they
/// are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Expression,
    Regex,
    Words,
}

/// A step a file defines: under which keyword, by what words or pattern, as it is matched, and for
/// which world, by the name of its type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Defined {
    keyword: &'static str,
    world: String,
    pattern: String,
    kind: Kind,
}

impl Defined {
    /// The regular expression that matches what this matches.
    fn regex(&self) -> String {
        match self.kind {
            Kind::Regex => self.pattern.clone(),
            Kind::Words => format!("^{}$", regex::escape(&self.pattern)),
            Kind::Expression => format!("^{}$", expression_as_regex(&self.pattern)),
        }
    }

    /// Words this matches, to find whether another matches them too: none for a regular
    /// expression, which is not read for what it matches.
    fn samples(&self) -> Vec<String> {
        match self.kind {
            Kind::Regex => Vec::new(),
            Kind::Words => vec![self.pattern.clone()],
            Kind::Expression => expression_samples(&self.pattern),
        }
    }
}

/// Every step defined for one world, under one keyword, so that it matches the same words as
/// another definition among `files`: each written the same in more than one place, as
/// `<Keyword> <pattern>, for <world>, in <files>`, and each two written differently that match the
/// same words, as `<Keyword> <pattern> and <pattern>, for <world>, in <file> and <file>`. The files
/// are named from `from`.
///
/// # Panics
///
/// Where a file cannot be read, or a regular expression one defines a step by is not one.
fn defined_twice(files: &[PathBuf], from: &Path) -> Vec<String> {
    let mut defined: BTreeMap<Defined, Vec<String>> = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).expect("a support file");
        let name = file
            .strip_prefix(from)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        for step in definitions(&text) {
            defined.entry(step).or_default().push(name.clone());
        }
    }
    let mut named: Vec<String> = defined
        .iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(step, files)| {
            format!(
                "{} {}, for {}, in {}",
                step.keyword,
                step.pattern,
                step.world,
                files.join(" and ")
            )
        })
        .collect();
    named.extend(overlapping(&defined));
    named
}

/// Each two steps defined differently for one world, under one keyword, where words one of them
/// matches are matched by the other too, the two in the order of their patterns.
///
/// # Panics
///
/// Where a regular expression a step is defined by is not one.
fn overlapping(defined: &BTreeMap<Defined, Vec<String>>) -> Vec<String> {
    let mut groups: BTreeMap<(&str, &str), Vec<(&Defined, &str)>> = BTreeMap::new();
    for (step, files) in defined {
        groups
            .entry((step.keyword, step.world.as_str()))
            .or_default()
            .push((step, files[0].as_str()));
    }
    let mut named = std::collections::BTreeSet::new();
    for steps in groups.values() {
        let matching = regex::RegexSet::new(steps.iter().map(|(step, _)| step.regex()))
            .expect("the patterns steps are defined by");
        for (at, (step, file)) in steps.iter().enumerate() {
            for sample in step.samples() {
                for other in matching
                    .matches(&sample)
                    .into_iter()
                    .filter(|other| *other != at)
                {
                    let (other_step, other_file) = steps[other];
                    let mut two = [(&step.pattern, *file), (&other_step.pattern, other_file)];
                    two.sort();
                    named.insert(format!(
                        "{} {} and {}, for {}, in {} and {}",
                        step.keyword, two[0].0, two[1].0, step.world, two[0].1, two[1].1
                    ));
                }
            }
        }
    }
    named.into_iter().collect()
}

/// What a cucumber expression's parameter matches, as a regular expression, and words it matches:
/// for each, words other parameters match too, so that two expressions whose parameters stand in
/// each other's places are found to match the same words.
fn parameter(name: &str) -> (&'static str, &'static [&'static str]) {
    match name {
        "string" => (r#""[^"]*"|'[^']*'"#, &["\"a\""]),
        "int" => (r"-?\d+", &["1"]),
        "float" => (r"-?\d*\.?\d+", &["1.5", "1"]),
        "word" => (r"[^\s]+", &["first", "\"a\"", "1"]),
        _ => (".*", &["a", "\"a\"", "1"]),
    }
}

/// A cucumber expression read into its parts: words matched as they are, a parameter, text that
/// may be left out, and alternatives, each read as an expression of its own.
#[derive(Debug, Clone)]
enum Part {
    Words(String),
    Parameter(String),
    Optional(String),
    Alternatives(Vec<Vec<Part>>),
}

/// The parts of `expression`. A word holding a `/` that is not escaped is alternatives.
fn parts(expression: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    for (at, word) in expression.split(' ').enumerate() {
        if at > 0 {
            parts.push(Part::Words(" ".to_owned()));
        }
        let alternatives = split_unescaped(word, '/');
        if alternatives.len() > 1 {
            parts.push(Part::Alternatives(
                alternatives.iter().map(|one| word_parts(one)).collect(),
            ));
        } else {
            parts.extend(word_parts(word));
        }
    }
    parts
}

/// `word` split at each `by` that is not escaped.
fn split_unescaped(word: &str, by: char) -> Vec<String> {
    let mut split = vec![String::new()];
    let mut characters = word.chars();
    while let Some(character) = characters.next() {
        let last = split.last_mut().expect("a piece");
        if character == '\\' {
            last.push(character);
            last.extend(characters.next());
        } else if character == by {
            split.push(String::new());
        } else {
            last.push(character);
        }
    }
    split
}

/// The parts of one word of an expression, or one alternative: words, parameters and optional
/// text, with escaped characters read as words.
fn word_parts(word: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut characters = word.chars();
    let mut words = String::new();
    while let Some(character) = characters.next() {
        match character {
            '\\' => words.extend(characters.next()),
            '{' | '(' => {
                let closing = if character == '{' { '}' } else { ')' };
                let inside: String = characters.by_ref().take_while(|c| *c != closing).collect();
                if !words.is_empty() {
                    parts.push(Part::Words(std::mem::take(&mut words)));
                }
                parts.push(if character == '{' {
                    Part::Parameter(inside)
                } else {
                    Part::Optional(inside)
                });
            }
            _ => words.push(character),
        }
    }
    if !words.is_empty() {
        parts.push(Part::Words(words));
    }
    parts
}

/// `expression`, a cucumber expression, as a regular expression without its anchors.
fn expression_as_regex(expression: &str) -> String {
    parts_as_regex(&parts(expression))
}

/// What `parts` match, as a regular expression without anchors.
fn parts_as_regex(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|part| match part {
            Part::Words(words) => regex::escape(words),
            Part::Parameter(name) => format!("(?:{})", parameter(name).0),
            Part::Optional(text) => format!("(?:{})?", regex::escape(text)),
            Part::Alternatives(each) => format!(
                "(?:{})",
                each.iter()
                    .map(|one| parts_as_regex(one))
                    .collect::<Vec<_>>()
                    .join("|")
            ),
        })
        .collect()
}

/// Words `expression`, a cucumber expression, matches: one for each way of reading its optional
/// text and its alternatives, and each of the words for each of its parameters.
fn expression_samples(expression: &str) -> Vec<String> {
    parts_samples(&parts(expression))
}

/// Words `parts` match, each way they can be read.
fn parts_samples(parts: &[Part]) -> Vec<String> {
    let mut samples = vec![String::new()];
    for part in parts {
        let ways: Vec<String> = match part {
            Part::Words(words) => vec![words.clone()],
            Part::Parameter(name) => parameter(name)
                .1
                .iter()
                .map(|words| (*words).to_owned())
                .collect(),
            Part::Optional(text) => vec![String::new(), text.clone()],
            Part::Alternatives(each) => each.iter().flat_map(|one| parts_samples(one)).collect(),
        };
        samples = samples
            .iter()
            .flat_map(|sample| ways.iter().map(move |way| format!("{sample}{way}")))
            .collect();
    }
    samples
}

/// Every `.rs` file in `folder` and beneath it, in the order of their names.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("a folder of support files") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(rust_files(&path));
        } else if path.extension().is_some_and(|ending| ending == "rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Every step `text` defines by cucumber's attributes, `#[given(..)]`, `#[when(..)]` and
/// `#[then(..)]`, by their short names or their whole ones, `#[cucumber::given(..)]`, with the
/// world of the function each is on, the type its first parameter refers to.
fn definitions(text: &str) -> Vec<Defined> {
    let attribute = regex::Regex::new(
        r"#\[\s*(?:cucumber\s*::\s*)?(given|when|then)\s*\(\s*(?:(?:expr|regex)\s*=\s*)?",
    )
    .expect("the pattern of an attribute");
    let world = regex::Regex::new(
        r"\bfn\s+\w+\s*(?:<[^>]*>)?\s*\(\s*\w+\s*:\s*&\s*(?:mut\s+)?(?:\w+::)*(\w+)",
    )
    .expect("the pattern of a step's function");
    attribute
        .captures_iter(text)
        .filter_map(|found| {
            let keyword = match &found[1] {
                "given" => "Given",
                "when" => "When",
                _ => "Then",
            };
            let kind = if found[0].contains("expr") {
                Kind::Expression
            } else if found[0].contains("regex") {
                Kind::Regex
            } else {
                Kind::Words
            };
            let after = found.get(0)?.end();
            let (pattern, read) = string_literal(&text[after..])?;
            let world = world.captures(&text[after + read..])?[1].to_owned();
            Some(Defined {
                keyword,
                world,
                pattern,
                kind,
            })
        })
        .collect()
}

/// The string literal `text` starts with, as it says, and how much of `text` it takes: a raw one,
/// `r"..."` or `r#"..."#`, as it is written, and another with its escapes read.
fn string_literal(text: &str) -> Option<(String, usize)> {
    if let Some(raw) = text.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        let opened = raw[hashes..].strip_prefix('"')?;
        let closing = format!("\"{}", "#".repeat(hashes));
        let end = opened.find(&closing)?;
        return Some((
            opened[..end].to_owned(),
            1 + hashes + 1 + end + closing.len(),
        ));
    }
    let opened = text.strip_prefix('"')?;
    let mut said = String::new();
    let mut characters = opened.char_indices();
    while let Some((at, character)) = characters.next() {
        match character {
            '"' => return Some((said, 1 + at + 1)),
            '\\' => said.push(characters.next()?.1),
            _ => said.push(character),
        }
    }
    None
}
