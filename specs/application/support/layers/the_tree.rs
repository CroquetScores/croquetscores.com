//! The steps of `layers.feature`, in `application/layers.steps.rs`: the tree.

use std::fs;
use std::path::{Path, PathBuf};

use super::reading::{Token, a_path_goes_on, is_mark, is_name, tokens};
use super::what_a_file_says::{
    included, is_the_infrastructures, is_the_web_tiers, names_for_the_crate,
};
use super::{
    THE_INFRASTRUCTURES_CRATES, THE_LAYERS_BENEATH_THE_WEB_TIER, THE_WEB_TIERS_CRATE, specs,
};

/// The names, without `.rs`, of the Rust files in `folder`.
///
/// # Panics
///
/// Where `folder`, or an entry in it, cannot be read.
fn stems(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .expect("a folder of steps")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| {
            path.file_stem()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

/// The names of the Rust files in `folder` and in the folders beneath it, which is where support
/// keeps its files, each area's in a folder of its own and a part of an area in a folder of its
/// own again. The parts a file is split into are not among them: they are found by the folders the
/// files beneath `folder` include them from (`parts_folders`).
///
/// # Panics
///
/// Where `folder`, a folder in it, an entry in either, or a file in them cannot be read.
fn support_stems(folder: &Path) -> Vec<String> {
    let parts = parts_folders(folder);
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        found.extend(stems(&next));
        for entry in fs::read_dir(&next).expect("a folder of steps") {
            let path = entry.expect("an entry").path();
            if path.is_dir() && !parts.contains(&path) {
                folders.push(path);
            }
        }
    }
    found
}

/// Every folder under `folder` that a file there includes its parts from, by the `#[path]` it
/// gives each: a file is loaded by its path, so the paths it gives are from its own folder.
///
/// # Panics
///
/// Where `folder`, a folder in it, an entry in either, or a file in them cannot be read.
fn parts_folders(folder: &Path) -> Vec<PathBuf> {
    let mut parts = Vec::new();
    for file in every_file(folder, ".rs") {
        let text = fs::read_to_string(&file).expect("a support file");
        let beside = file.parent().expect("a folder");
        // Only a path down into a folder of its own: one up and out, or to a file beside it, is
        // not a part.
        for given in text.split("#[path = \"").skip(1) {
            if let Some((path, _)) = given.split_once('"')
                && path.contains('/')
                && !path.starts_with("..")
                && let Some(part) = beside.join(path).parent()
            {
                parts.push(part.to_path_buf());
            }
        }
    }
    // A steps file beside the support folder includes its own parts from a folder in it named for
    // the steps file, `support/layers/` for `layers.steps.rs`. What else it, or a runner beside
    // it, includes from there is support.
    if let Some(above) = folder.parent()
        && let Ok(entries) = fs::read_dir(above)
    {
        for file in entries.filter_map(Result::ok).map(|entry| entry.path()) {
            let name = file
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for given in text.split("#[path = \"").skip(1) {
                if let Some((path, _)) = given.split_once('"')
                    && is_a_part_of(name.as_deref(), path)
                    && let Some(part) = above.join(path).parent()
                {
                    parts.push(part.to_path_buf());
                }
            }
        }
    }
    parts
}

/// The names the application's steps have files of, which a file of the infrastructure's must not
/// be included under.
///
/// # Panics
///
/// Where the folder of the application's steps cannot be read.
pub(super) fn the_applications_files() -> Vec<String> {
    support_stems(&specs().join("application/support"))
}

/// Every file under `folder`, and under the folders in it, whose name ends in `ending`.
///
/// # Panics
///
/// Where `folder`, a folder in it, or an entry in either cannot be read.
pub(super) fn every_file(folder: &Path, ending: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("a folder of specs") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(every_file(&path, ending));
        } else if path.to_string_lossy().ends_with(ending) {
            found.push(path);
        }
    }
    found
}

/// What every runner of the application's steps holds.
///
/// # Panics
///
/// Where the application's specs, a folder in them, or a runner cannot be read.
pub(super) fn the_applications_runners() -> Vec<String> {
    the_applications_runner_files()
        .iter()
        .map(|path| fs::read_to_string(path).expect("a runner"))
        .collect()
}

/// Every file that runs the application's steps: the runner over Postgres, which puts the
/// infrastructure behind them, and every steps file, each of which once did that for its own
/// feature.
///
/// # Panics
///
/// Where the application's specs, or a folder in them, cannot be read.
pub(super) fn the_applications_runner_files() -> Vec<PathBuf> {
    let mut files = every_file(&specs().join("application"), ".steps.rs");
    files.push(specs().join("application/over_postgres.rs"));
    files
}

/// Everything a file of the application's steps could know the infrastructure by: its crates; the
/// names of the infrastructure's files of steps, other than those the application's steps have
/// files of too, which mean the application's wherever the application's steps say them; and the
/// names `runners` include the infrastructure's files, and give its crate, under.
///
/// # Panics
///
/// Where the folder of the application's steps or of the infrastructure's cannot be read.
pub(super) fn the_infrastructures_names(runners: &[String]) -> Vec<String> {
    let own = the_applications_files();
    let mut names: Vec<String> = THE_INFRASTRUCTURES_CRATES
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    names.extend(
        support_stems(&specs().join("infrastructure/support"))
            .into_iter()
            .filter(|name| !own.contains(name)),
    );
    for runner in runners {
        let read = tokens(runner);
        names.extend(
            included(&read)
                .into_iter()
                .filter(|(path, _)| is_the_infrastructures(path))
                .map(|(_, name)| name),
        );
        names.extend(names_for_the_crate(&read, THE_INFRASTRUCTURES_CRATES[0]));
    }
    names
}

/// Every file of the web tier's steps, its runners and what they share: a name for the web tier may
/// be given in any of them.
///
/// # Panics
///
/// Where the web tier's specs, a folder in them, or a file of them cannot be read.
pub(super) fn the_web_tiers_files() -> Vec<WebTiersFile> {
    every_file(&specs().join("web-units"), ".rs")
        .iter()
        .map(|path| WebTiersFile {
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            text: fs::read_to_string(path).expect("a file of the web tier's steps"),
        })
        .collect()
}

/// A file of the web tier's steps: what it says, and what it is called, where that is known, for
/// telling its parts from the files it includes.
#[derive(Debug, Clone)]
pub(super) struct WebTiersFile {
    pub(super) name: Option<String>,
    pub(super) text: String,
}

/// Whether the module a file includes from `path` is one of its own parts: a file split into parts
/// includes each from a folder named for it, `tournaments/` beside `tournaments.rs` or
/// `support/layout/` beside `layout.steps.rs`. A part is reached only through the file that
/// includes it, so a file beneath that says its name says something of its own.
fn is_a_part_of(file: Option<&str>, path: &str) -> bool {
    let Some(file) = file else {
        return false;
    };
    let stem = file
        .strip_suffix(".steps.rs")
        .or_else(|| file.strip_suffix(".rs"))
        .unwrap_or(file);
    path.starts_with(&format!("{stem}/")) || path.starts_with(&format!("support/{stem}/"))
}

/// What a file of the steps beneath the web tier could know the web tier by.
pub(super) struct TheWebTiersNames {
    /// Its crate, by its own name and the names the web tier's files give it.
    pub(super) of_the_crate: Vec<String>,
    /// What the web tier's files have beside them: what they bring in from the crate by name, and
    /// the files of the web tier's steps they include. These mean the web tier only where a file
    /// reaches for them from beside itself, `crate::name` or `super::name`, since a layer beneath
    /// may well have something of its own by the same name, as each has a `config`. What a file
    /// of the web tier's brings in with a `*` is not among them, since only the crate says what
    /// that is.
    pub(super) beside_a_runner: Vec<String>,
}

/// Whether a file a runner of the web tier's includes is one of a layer beneath, which it reaches
/// by going up out of its own folder.
fn is_beneath_the_web_tier(path: &str) -> bool {
    THE_LAYERS_BENEATH_THE_WEB_TIER
        .iter()
        .any(|layer| path.contains(&format!("../{layer}/")))
}

/// The names a `use` of any of `crates` leaves beside the file that says it: the last of each path,
/// the name it is given with `as`, or the module a `self` stands for.
fn brought_in_from(read: &[Token], crates: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < read.len() {
        let is_a_use = is_name(read.get(at), "use");
        at += 1;
        if !is_a_use {
            continue;
        }
        // `use ::name` says the crate as `use name` does.
        while is_mark(read.get(at), ':') {
            at += 1;
        }
        if !matches!(read.get(at), Some(Token::Name(name)) if crates.contains(name)) {
            continue;
        }
        // The module each `{` is inside, which a `self` in it stands for.
        let mut modules: Vec<Option<&String>> = Vec::new();
        let mut last_name = None;
        while at < read.len() && !is_mark(read.get(at), ';') {
            let ends = [';', ',', '}']
                .iter()
                .any(|mark| is_mark(read.get(at + 1), *mark));
            match &read[at] {
                Token::Mark('{') => modules.push(last_name),
                Token::Mark('}') => {
                    modules.pop();
                }
                Token::Name(name) if name == "self" && ends => {
                    found.extend(modules.last().copied().flatten().cloned());
                }
                Token::Name(name) => {
                    if ends {
                        found.push(name.clone());
                    }
                    last_name = Some(name);
                }
                _ => {}
            }
            at += 1;
        }
    }
    found
}

/// The modules a file says are in files beside it, with no path given: `mod name;`.
fn modules_beside(read: &[Token]) -> Vec<String> {
    (0..read.len())
        .filter(|at| is_name(read.get(*at), "mod") && is_mark(read.get(at + 2), ';'))
        .filter_map(|at| match read.get(at + 1) {
            Some(Token::Name(name)) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn the_web_tiers_names(files: &[WebTiersFile]) -> TheWebTiersNames {
    let read: Vec<Vec<Token>> = files.iter().map(|file| tokens(&file.text)).collect();
    let mut of_the_crate = vec![THE_WEB_TIERS_CRATE.to_owned()];
    for file in &read {
        of_the_crate.extend(names_for_the_crate(file, THE_WEB_TIERS_CRATE));
    }
    let mut beside_a_runner = Vec::new();
    for (file, given) in read.iter().zip(files) {
        beside_a_runner.extend(brought_in_from(file, &of_the_crate));
        // A module given a path is the file the path says, which is the web tier's or not as that
        // file is, below.
        let given_a_path: Vec<String> = included(file).into_iter().map(|(_, name)| name).collect();
        beside_a_runner.extend(
            modules_beside(file)
                .into_iter()
                .filter(|name| !given_a_path.contains(name)),
        );
        beside_a_runner.extend(
            included(file)
                .into_iter()
                .filter(|(path, _)| {
                    !is_beneath_the_web_tier(path) && !is_a_part_of(given.name.as_deref(), path)
                })
                .map(|(_, name)| name),
        );
    }
    TheWebTiersNames {
        of_the_crate,
        beside_a_runner,
    }
}

/// Whether a file brings a file of the web tier's steps into itself whole, as `include!` does,
/// with the path said in one piece or put together from several.
pub(super) fn includes_the_web_tiers_whole(read: &[Token]) -> bool {
    (0..read.len()).any(|at| {
        if !(is_name(read.get(at), "include") && is_mark(read.get(at + 1), '!')) {
            return false;
        }
        let mut depth = 0;
        for token in &read[at + 2..] {
            match token {
                Token::Mark('(' | '[' | '{') => depth += 1,
                Token::Mark(')' | ']' | '}') => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Token::Words(path) if is_the_web_tiers(path) => return true,
                _ => {}
            }
        }
        false
    })
}

/// Whether a file reaches from beside itself for any of `names`: `crate::name` or `super::name`,
/// a name among several, `crate::{name, …}`, or everything there at once, `super::*`, with a name
/// then said bare.
pub(super) fn reaches_beside_itself_for(read: &[Token], names: &[String]) -> bool {
    let is_one_of =
        |at: usize| matches!(read.get(at), Some(Token::Name(name)) if names.contains(name));
    let mut everything = false;
    for at in 0..read.len() {
        if !((is_name(read.get(at), "crate") || is_name(read.get(at), "super"))
            && a_path_goes_on(read, at))
        {
            continue;
        }
        let after = at + 3;
        if is_one_of(after) {
            return true;
        }
        everything = everything || is_mark(read.get(after), '*');
        if !is_mark(read.get(after), '{') {
            continue;
        }
        // The first name of each path in the group, which is the one beside the file.
        let mut depth = 0;
        for within in after..read.len() {
            if is_mark(read.get(within), '{') {
                depth += 1;
            } else if is_mark(read.get(within), '}') {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            } else if depth == 1 {
                let begins =
                    is_mark(read.get(within - 1), '{') || is_mark(read.get(within - 1), ',');
                if begins && is_one_of(within) {
                    return true;
                }
                everything = everything || (begins && is_mark(read.get(within), '*'));
            }
        }
    }
    everything && (0..read.len()).any(is_one_of)
}
