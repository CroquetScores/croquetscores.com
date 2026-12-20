//! Steps defined twice for one world, among the files a runner loads: what `application.feature`
//! and `infrastructure.feature` hold the runners over Postgres to. Every step a runner loads for a
//! world is matched against every feature that world carries out, so two definitions for one world
//! that match the same words make a step said in a feature ambiguous, and the scenarios that say it
//! fail. They are looked for here, before a feature can find them, by reading the files the runner
//! declares rather than by running it.
//!
//! A world is told by the name of its type, as the files say it, so two worlds of one name would
//! be read as one: `worlds_named_twice` names them, so that they can be given names of their own.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::runner::lexically;

/// Every file `file` declares as a module by its `#[path]`, and every file each of those declares
/// in turn, in the order of their names. Each is named lexically, from the root of the repository,
/// so that a file declared twice is counted once.
///
/// # Panics
///
/// Where a file cannot be read.
pub fn loaded_by(file: &Path) -> Vec<PathBuf> {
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
            let declared = lexically(&beside.join(path));
            if loaded.insert(declared.clone()) {
                waiting.push(declared);
            }
        }
    }
    loaded.into_iter().collect()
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
pub fn defined_twice(files: &[PathBuf], from: &Path) -> Vec<String> {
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
pub fn rust_files(folder: &Path) -> Vec<PathBuf> {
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

/// Every world, a type that derives cucumber's `World`, whose name is given to a type in more than
/// one of `files`, as `<world>, in <files>`, the files named from `from`, in the order of their
/// names. Steps defined twice are found by the name of the world each is for, so two worlds of
/// one name would have their steps read as one world's.
///
/// # Panics
///
/// Where a file cannot be read.
pub fn worlds_named_twice(files: &[PathBuf], from: &Path) -> Vec<String> {
    let world = regex::Regex::new(
        r"#\[\s*derive\s*\([^)]*\bWorld\b[^)]*\)\s*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?struct\s+(\w+)",
    )
    .expect("the pattern of a world");
    let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(file).expect("a file the runner loads");
        let name = file
            .strip_prefix(from)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        for found in world.captures_iter(&text) {
            named
                .entry(found[1].to_owned())
                .or_default()
                .push(name.clone());
        }
    }
    named
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(world, files)| format!("{world}, in {}", files.join(" and ")))
        .collect()
}
