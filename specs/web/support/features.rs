//! How the runner reads the features: as cucumber-rs's own parser does, with one difference. The
//! Gherkin parser cucumber-rs stands on (the `gherkin` crate) takes a line of a feature's or a
//! rule's description that begins with the word `Scenarios` or `Examples` for the keyword, though
//! no colon follows it, and refuses the feature. Cucumber's own parser, which `specs/web` is read
//! with, takes a keyword only with its colon, and five features open a sentence of their
//! description with "Scenarios here read pages…". The features are copies of `specs/web`'s and are
//! not changed to suit a parser, so such a line has a zero-width space put before it as it is read:
//! it is still the same words to whoever reads the run's report, and no longer a keyword.
//!
//! The crate also ends a doc string at three double quotes anywhere on a line, where Cucumber ends
//! it only at a line that begins with them, and `players.feature` has a line of a list that ends
//! with a value's own quotes and the quote that closes it. So within a doc string three double
//! quotes are escaped as Gherkin escapes them, and the step is handed them back as they are
//! written, as Cucumber hands them over. Nothing else in a feature is touched, and no line is
//! added or taken away, so every line is reported at the number it has in the file.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use cucumber::feature::Ext as _;
use cucumber::gherkin::{self, GherkinEnv};
use futures::stream;

/// What the runner is told on its command line about which features to read: a glob, as
/// cucumber-rs's own `--input` is, from the root of the repository.
#[derive(Clone, Debug, Default, clap::Args)]
#[group(skip)]
pub struct Cli {
    /// A glob of the feature files to run, from the root of the repository. Told none, every
    /// feature under the path the runner is given is run.
    #[arg(
        id = "input",
        long = "input",
        short = 'i',
        value_name = "glob",
        global = true
    )]
    pub features: Option<String>,

    /// One share of the features, as `2/16` for the second of sixteen, shared out by how long
    /// each took when last timed ([`shares`]). So that several runners, each on a machine of its
    /// own, run every feature between them and none twice, and finish at much the same time, as
    /// CI's shards do.
    #[arg(long = "shard", value_name = "share", value_parser = share, global = true)]
    pub shard: Option<Share>,
}

/// One share of the features: the `index`th of `count`, counted from one.
#[derive(Clone, Copy, Debug)]
pub struct Share {
    index: usize,
    count: usize,
}

/// A share as `--shard` is told it: two whole numbers with a slash between, the first from one
/// to the second.
fn share(told: &str) -> Result<Share, String> {
    let refused = || format!("{told} is not a share such as 2/16");
    let (index, count) = told.split_once('/').ok_or_else(refused)?;
    let index: usize = index.parse().map_err(|_| refused())?;
    let count: usize = count.parse().map_err(|_| refused())?;
    if index == 0 || index > count {
        return Err(refused());
    }
    Ok(Share { index, count })
}

/// The parser the runner reads its features with.
#[derive(Clone, Copy, Debug, Default)]
pub struct Features;

/// Whether `line` would be taken by the `gherkin` crate for a keyword it is not: a word that
/// opens one of the keywords that end with a colon, with no colon after it.
fn taken_for_a_keyword(line: &str) -> bool {
    let words = line.trim_start();
    ["Scenarios", "Examples"].iter().any(|keyword| {
        words
            .strip_prefix(keyword)
            .is_some_and(|rest| !rest.trim_start().starts_with(':'))
    })
}

const TRIPLE_QUOTE: &str = "\"\"\"";
const ESCAPED_TRIPLE_QUOTE: &str = "\\\"\\\"\\\"";

/// Gives back the three double quotes [`readable`] escaped in a doc string, and those the feature
/// escaped itself, as Cucumber gives them back.
fn unescape_doc_strings(feature: &mut gherkin::Feature) {
    let unescape = |steps: &mut [gherkin::Step]| {
        for text in steps.iter_mut().filter_map(|step| step.docstring.as_mut()) {
            *text = text.replace(ESCAPED_TRIPLE_QUOTE, TRIPLE_QUOTE);
        }
    };
    if let Some(background) = feature.background.as_mut() {
        unescape(&mut background.steps);
    }
    for scenario in &mut feature.scenarios {
        unescape(&mut scenario.steps);
    }
    for rule in &mut feature.rules {
        if let Some(background) = rule.background.as_mut() {
            unescape(&mut background.steps);
        }
        for scenario in &mut rule.scenarios {
            unescape(&mut scenario.steps);
        }
    }
}

/// The text of a feature as the `gherkin` crate is to read it.
fn readable(text: &str) -> String {
    let mut lines = Vec::new();
    let mut in_doc_string = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let delimits = trimmed.starts_with(TRIPLE_QUOTE) || trimmed.starts_with("```");
        if delimits {
            in_doc_string = !in_doc_string;
        }
        if in_doc_string && !delimits {
            lines.push(line.replace(TRIPLE_QUOTE, ESCAPED_TRIPLE_QUOTE));
        } else if !in_doc_string && taken_for_a_keyword(line) {
            let indent = line.len() - trimmed.len();
            lines.push(format!("{}\u{200B}{trimmed}", &line[..indent]));
        } else {
            lines.push(line.to_owned());
        }
    }
    lines.concat()
}

fn parse_file(path: &Path) -> Result<gherkin::Feature, cucumber::parser::Error> {
    let text = std::fs::read_to_string(path).map_err(|source| {
        cucumber::parser::Error::from(gherkin::ParseFileError::Reading {
            path: path.to_path_buf(),
            source,
        })
    })?;
    let mut feature =
        gherkin::Feature::parse(readable(&text), GherkinEnv::default()).map_err(|source| {
            cucumber::parser::Error::from(gherkin::ParseFileError::Parsing {
                path: path.to_path_buf(),
                error: None,
                source,
            })
        })?;
    feature.path = Some(path.to_path_buf());
    unescape_doc_strings(&mut feature);
    feature
        .expand_examples()
        .map_err(cucumber::parser::Error::from)
}

/// Where the seconds each feature took are kept: a line to a feature, the seconds and then its
/// path from the root of the repository, and lines beginning with `#` said for whoever reads it.
const DURATIONS: &str = "specs/web/durations.txt";

/// A path as [`DURATIONS`] writes it, with forward slashes whatever the computer's own are.
fn written(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The seconds each feature took when last timed, by its path as [`written`]. Nothing where the
/// file is not there, which shares the features out by their number alone.
fn durations() -> HashMap<String, u64> {
    let Ok(text) = std::fs::read_to_string(DURATIONS) else {
        return HashMap::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (seconds, path) = line.split_once(' ').unwrap_or_else(|| {
                panic!("{DURATIONS} has a line that is not seconds and a path: {line}")
            });
            let seconds = seconds.parse().unwrap_or_else(|_| {
                panic!("{DURATIONS} has a line whose seconds are not a whole number: {line}")
            });
            (path.trim().to_owned(), seconds)
        })
        .collect()
}

/// Which share, counted from nought, each of `files` is run in: the longest first, each to the
/// share with least to do so far, and the first of those where several have the same. A feature
/// not yet timed, being new, is taken to be as long as the average of those that were, so that
/// it neither crowds a share nor is left out of the reckoning.
///
/// Shared out by time rather than by turns, since a few features take minutes and most take
/// seconds, and a share given several of the long ones by the order of their paths took three
/// times as long as another. Every runner works the same answer out from the same files, so
/// between them they run each feature once.
fn shares(files: &[PathBuf], count: usize, durations: &HashMap<String, u64>) -> Vec<usize> {
    let average = if durations.is_empty() {
        1
    } else {
        (durations.values().sum::<u64>() / durations.len() as u64).max(1)
    };
    let seconds: Vec<u64> = files
        .iter()
        .map(|file| durations.get(&written(file)).copied().unwrap_or(average))
        .collect();
    let mut longest_first: Vec<usize> = (0..files.len()).collect();
    longest_first.sort_by(|&a, &b| seconds[b].cmp(&seconds[a]).then(files[a].cmp(&files[b])));
    let mut loads = vec![0_u64; count];
    let mut given = vec![0; files.len()];
    for at in longest_first {
        let least = (0..count)
            .min_by_key(|&share| (loads[share], share))
            .expect("at least one share");
        loads[least] += seconds[at];
        given[at] = least;
    }
    given
}

/// Every feature file `walker` finds, in the order of their paths, as cucumber-rs reads them.
fn walked(walker: globwalk::GlobWalker) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = walker
        .filter_map(Result::ok)
        .map(|file| file.path().to_path_buf())
        .collect();
    found.sort();
    found
}

impl<I: AsRef<Path>> cucumber::Parser<I> for Features {
    type Cli = Cli;
    type Output = stream::Iter<std::vec::IntoIter<cucumber::parser::Result<gherkin::Feature>>>;

    fn parse(self, input: I, cli: Self::Cli) -> Self::Output {
        let files = if let Some(glob) = cli.features {
            walked(
                globwalk::glob(&glob)
                    .unwrap_or_else(|failure| panic!("{glob} is not a glob: {failure}")),
            )
        } else {
            walked(
                globwalk::GlobWalkerBuilder::new(input.as_ref(), "*.feature")
                    .build()
                    .expect("a walk of the features"),
            )
        };
        let files = match cli.shard {
            Some(share) => {
                let shared = shares(&files, share.count, &durations());
                files
                    .into_iter()
                    .zip(shared)
                    .filter(|(_, given)| *given == share.index - 1)
                    .map(|(file, _)| file)
                    .collect()
            }
            None => files,
        };
        stream::iter(
            files
                .iter()
                .map(|path| parse_file(path))
                .collect::<Vec<_>>(),
        )
    }
}
