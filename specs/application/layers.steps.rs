//! The steps of `layers.feature`, which reads the specs beneath the web tier as Rust reads them, a
//! word at a time, with what comments and messages say set aside: what it holds to is what they
//! say, not what they do, so there is nothing to run but the reading. In the application's crate,
//! since it needs nothing of any other. Not a harness of cargo's: cucumber reads the feature and
//! calls these, and there are no tests besides (`AI.md` section 1).
use std::fs;
use std::path::{Path, PathBuf};

use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

/// The infrastructure's crate, and those it keeps things, reaches other services and keeps secrets
/// with.
const THE_INFRASTRUCTURES_CRATES: [&str; 8] = [
    "croquetscores_infrastructure",
    "sqlx",
    "reqwest",
    "argon2",
    "aes_gcm",
    "hmac",
    "sha1",
    "sha2",
];

/// The web tier's crate, which nothing beneath the web tier names.
const THE_WEB_TIERS_CRATE: &str = "croquetscores_web";

/// The layers beneath the web tier, as their specs' folders are named.
const THE_LAYERS_BENEATH_THE_WEB_TIER: [&str; 3] = ["domain", "application", "infrastructure"];

/// The specs of every layer, each in a folder of its own.
fn specs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../specs")
}

// Reading ---------------------------------------------------------------------------------------

/// A word of Rust, as far as the checks need: a name, a mark, or the words of a message, which are
/// kept whole and looked into only where a file is included by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Name(String),
    Mark(char),
    Words(String),
}

/// Reads `source` a word at a time, leaving out comments, of a line or of several, and numbers.
fn tokens(source: &str) -> Vec<Token> {
    let characters: Vec<char> = source.chars().collect();
    let mut read = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        let next = characters.get(at + 1).copied();
        if character.is_whitespace() {
            at += 1;
        } else if character == '/' && next == Some('/') {
            while at < characters.len() && characters[at] != '\n' {
                at += 1;
            }
        } else if character == '/' && next == Some('*') {
            at = past_a_block_comment(&characters, at);
        } else if character == '"' {
            let (words, after) = words_from(&characters, at + 1, 0);
            read.push(Token::Words(words));
            at = after;
        } else if let Some((hashes, opening)) = a_raw_string_at(&characters, at) {
            let (words, after) = words_from(&characters, opening + 1, hashes);
            read.push(Token::Words(words));
            at = after;
        } else if character == '\'' {
            at = past_a_character_or_lifetime(&characters, at, &mut read);
        } else if character.is_alphabetic() || character == '_' {
            let start = at;
            while at < characters.len()
                && (characters[at].is_alphanumeric() || characters[at] == '_')
            {
                at += 1;
            }
            read.push(Token::Name(characters[start..at].iter().collect()));
        } else if character.is_ascii_digit() {
            while at < characters.len() && characters[at].is_alphanumeric() {
                at += 1;
            }
        } else {
            read.push(Token::Mark(character));
            at += 1;
        }
    }
    read
}

/// Where a comment begun at `at` ends, one inside it ending first, as Rust nests them.
fn past_a_block_comment(characters: &[char], mut at: usize) -> usize {
    let mut depth = 0;
    while at < characters.len() {
        if characters[at] == '/' && characters.get(at + 1) == Some(&'*') {
            depth += 1;
            at += 2;
        } else if characters[at] == '*' && characters.get(at + 1) == Some(&'/') {
            depth -= 1;
            at += 2;
            if depth == 0 {
                break;
            }
        } else {
            at += 1;
        }
    }
    at
}

/// The number of hashes, and where the quote opening it is, of a raw string beginning at `at`:
/// `r"`, `r#"`, `br"` and the like.
///
/// # Panics
///
/// Where `at` is more than one past the last of `characters`, which the reading never asks of it.
fn a_raw_string_at(characters: &[char], at: usize) -> Option<(usize, usize)> {
    // Not the end of a longer name, such as `bar`.
    if at > 0 && (characters[at - 1].is_alphanumeric() || characters[at - 1] == '_') {
        return None;
    }
    let mut after = at;
    if characters.get(after) == Some(&'b') {
        after += 1;
    }
    if characters.get(after) != Some(&'r') {
        return None;
    }
    after += 1;
    let mut hashes = 0;
    while characters.get(after) == Some(&'#') {
        hashes += 1;
        after += 1;
    }
    (characters.get(after) == Some(&'"')).then_some((hashes, after))
}

/// The words of a message beginning at `from`, and where the message ends: at a quote followed by
/// `hashes` hashes, with an escaped quote not ending it unless the message is raw.
fn words_from(characters: &[char], from: usize, hashes: usize) -> (String, usize) {
    let mut at = from;
    let mut words = String::new();
    while at < characters.len() {
        let character = characters[at];
        if hashes == 0 && character == '\\' {
            words.extend(characters.get(at..at + 2).unwrap_or_default());
            at += 2;
            continue;
        }
        if character == '"' && (1..=hashes).all(|ahead| characters.get(at + ahead) == Some(&'#')) {
            return (words, at + 1 + hashes);
        }
        words.push(character);
        at += 1;
    }
    (words, at)
}

/// Past a character, `'x'` or `'\n'`, which says nothing; or past the mark of a lifetime, whose
/// name is read as any other.
fn past_a_character_or_lifetime(characters: &[char], at: usize, read: &mut Vec<Token>) -> usize {
    if characters.get(at + 1) == Some(&'\\') {
        let mut after = at + 2;
        while after < characters.len() && characters[after] != '\'' {
            after += 1;
        }
        return after + 1;
    }
    if characters.get(at + 2) == Some(&'\'') {
        return at + 3;
    }
    read.push(Token::Mark('\''));
    at + 1
}

fn is_name(token: Option<&Token>, name: &str) -> bool {
    matches!(token, Some(Token::Name(said)) if said == name)
}

fn is_mark(token: Option<&Token>, mark: char) -> bool {
    matches!(token, Some(Token::Mark(said)) if *said == mark)
}

/// Whether `::` follows the token at `at`.
fn a_path_goes_on(read: &[Token], at: usize) -> bool {
    is_mark(read.get(at + 1), ':') && is_mark(read.get(at + 2), ':')
}

// What a file says ------------------------------------------------------------------------------

/// The files a file includes by their path, and the name each is included under.
fn included(read: &[Token]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for at in 0..read.len() {
        let Some(Token::Words(path)) = read.get(at + 4) else {
            continue;
        };
        if !(is_mark(read.get(at), '#')
            && is_mark(read.get(at + 1), '[')
            && is_name(read.get(at + 2), "path")
            && is_mark(read.get(at + 3), '=')
            && is_mark(read.get(at + 5), ']'))
        {
            continue;
        }
        // Past any other attribute of the same module, to its name.
        let mut after = at + 6;
        while is_mark(read.get(after), '#') && is_mark(read.get(after + 1), '[') {
            while after < read.len() && !is_mark(read.get(after), ']') {
                after += 1;
            }
            after += 1;
        }
        if is_name(read.get(after), "mod")
            && let Some(Token::Name(name)) = read.get(after + 1)
        {
            found.push((path.clone(), name.clone()));
        }
    }
    found
}

fn is_the_infrastructures(path: &str) -> bool {
    path.contains("infrastructure/")
}

fn is_the_web_tiers(path: &str) -> bool {
    path.contains("web-units/")
}

/// The names a file gives `the_crate`, as `extern crate … as infra;` or `use … as infra;` give it
/// one.
fn names_for_the_crate(read: &[Token], the_crate: &str) -> Vec<String> {
    let mut found = Vec::new();
    for at in 0..read.len() {
        if is_name(read.get(at), the_crate)
            && is_name(read.get(at + 1), "as")
            && let Some(Token::Name(name)) = read.get(at + 2)
        {
            found.push(name.clone());
        }
    }
    found
}

/// The crates of the layers beneath the infrastructure. A module of either may share its name with
/// a file of the infrastructure's steps, as `world_ranking_players` does, and a name reached
/// through one of them is that crate's.
const THE_CRATES_BENEATH: [&str; 2] = ["croquetscores_application", "croquetscores_domain"];

/// Where the path the name at `at` is in begins: followed back a step at a time, through the braces
/// a `use` gathers names in, so that `croquetscores_application::{opaque, database}` begins at
/// `croquetscores_application` for `database` as much as for `opaque`.
fn the_start_of_its_path(read: &[Token], at: usize) -> usize {
    let a_step_before = |at: usize| {
        at >= 3
            && is_mark(read.get(at - 1), ':')
            && is_mark(read.get(at - 2), ':')
            && matches!(read.get(at - 3), Some(Token::Name(_)))
    };
    let mut start = at;
    loop {
        if a_step_before(start) {
            start -= 3;
            continue;
        }
        if start >= 1
            && (is_mark(read.get(start - 1), '{') || is_mark(read.get(start - 1), ','))
            && let Some(brace) = the_brace_opening(read, start - 1)
            && a_step_before(brace)
        {
            start = brace - 3;
            continue;
        }
        return start;
    }
}

/// The brace that opens the group the mark at `from` is in: the mark itself where it is one, or the
/// nearest before it that is not closed again first.
fn the_brace_opening(read: &[Token], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for at in (0..=from).rev() {
        if is_mark(read.get(at), '}') {
            depth += 1;
        } else if is_mark(read.get(at), '{') {
            if depth == 0 {
                return Some(at);
            }
            depth -= 1;
        }
    }
    None
}

/// Every name a file knows the crates beneath, or something of theirs, by: the crates themselves,
/// what it brings in from them in a `use`, and any name it gives either with `as`. A path that
/// begins with one of these is theirs, however the file goes on to write it. Gathered again until
/// nothing more is found, since a name given in one `use` may begin the path of another.
fn the_names_beneath(read: &[Token]) -> Vec<String> {
    let mut found: Vec<String> = THE_CRATES_BENEATH
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    loop {
        let before = found.len();
        let mut in_a_use = false;
        for (at, token) in read.iter().enumerate() {
            match token {
                Token::Name(name) if name == "use" => in_a_use = true,
                Token::Mark(';') => in_a_use = false,
                Token::Name(name) if in_a_use && !a_path_goes_on(read, at) => {
                    let begins_beneath = matches!(
                        read.get(the_start_of_its_path(read, at)),
                        Some(Token::Name(start)) if found.contains(start)
                    );
                    if !begins_beneath {
                        continue;
                    }
                    let given = match (read.get(at + 1), read.get(at + 2)) {
                        (Some(Token::Name(word)), Some(Token::Name(alias))) if word == "as" => {
                            alias
                        }
                        _ => name,
                    };
                    if !found.contains(given) {
                        found.push(given.clone());
                    }
                }
                _ => {}
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// Whether a file says any of `names` as something of its own: the start of a path, `name::…`; a
/// crate it is given, `extern crate name;`; or anything in a `use`, where a module is brought in
/// among others, `use crate::{name, …};`, or by itself, `use super::name;`. A name on a path that
/// begins with something of the crates beneath is theirs, and not said.
fn says_any_of(read: &[Token], names: &[String]) -> bool {
    let beneath = the_names_beneath(read);
    let theirs = |at: usize| {
        matches!(
            read.get(the_start_of_its_path(read, at)),
            Some(Token::Name(start)) if beneath.contains(start)
        )
    };
    let mut in_a_use = false;
    for (at, token) in read.iter().enumerate() {
        match token {
            Token::Name(name) if name == "use" => in_a_use = true,
            Token::Mark(';') => in_a_use = false,
            Token::Name(name) if names.contains(name) && !theirs(at) => {
                let given = at >= 2
                    && is_name(read.get(at - 1), "crate")
                    && is_name(read.get(at - 2), "extern");
                if in_a_use || given || a_path_goes_on(read, at) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn defines_steps(read: &[Token]) -> bool {
    let a_step = |at: usize| {
        ["given", "when", "then"]
            .iter()
            .any(|step| is_name(read.get(at), step))
            && is_mark(read.get(at + 1), '(')
    };
    (0..read.len()).any(|at| {
        // By cucumber's attribute, by its short name or its whole one.
        let attribute = is_mark(read.get(at), '#') && is_mark(read.get(at + 1), '[');
        let by_attribute = attribute
            && (a_step(at + 2) || (is_name(read.get(at + 2), "cucumber") && a_step(at + 5)));
        // Or by its builder.
        let by_builder = is_mark(read.get(at), '.') && a_step(at + 1);
        by_attribute || by_builder
    })
}

// The tree -------------------------------------------------------------------------------------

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
    parts
}

/// The names the application's steps have files of, which a file of the infrastructure's must not
/// be included under.
///
/// # Panics
///
/// Where the folder of the application's steps cannot be read.
fn the_applications_files() -> Vec<String> {
    support_stems(&specs().join("application/support"))
}

/// Every file under `folder`, and under the folders in it, whose name ends in `ending`.
///
/// # Panics
///
/// Where `folder`, a folder in it, or an entry in either cannot be read.
fn every_file(folder: &Path, ending: &str) -> Vec<PathBuf> {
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
fn the_applications_runners() -> Vec<String> {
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
fn the_applications_runner_files() -> Vec<PathBuf> {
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
fn the_infrastructures_names(runners: &[String]) -> Vec<String> {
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
fn the_web_tiers_files() -> Vec<WebTiersFile> {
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
struct WebTiersFile {
    name: Option<String>,
    text: String,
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
struct TheWebTiersNames {
    /// Its crate, by its own name and the names the web tier's files give it.
    of_the_crate: Vec<String>,
    /// What the web tier's files have beside them: what they bring in from the crate by name, and
    /// the files of the web tier's steps they include. These mean the web tier only where a file
    /// reaches for them from beside itself, `crate::name` or `super::name`, since a layer beneath
    /// may well have something of its own by the same name, as each has a `config`. What a file
    /// of the web tier's brings in with a `*` is not among them, since only the crate says what
    /// that is.
    beside_a_runner: Vec<String>,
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

fn the_web_tiers_names(files: &[WebTiersFile]) -> TheWebTiersNames {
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
fn includes_the_web_tiers_whole(read: &[Token]) -> bool {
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
fn reaches_beside_itself_for(read: &[Token], names: &[String]) -> bool {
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

// What is named ---------------------------------------------------------------------------------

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
enum Kind {
    Steps,
    Runner,
}

#[derive(Debug, Default, World)]
struct Layers {
    // The file a scenario checks, and the runners it said are beside it.
    given: Option<(Kind, String)>,
    runners: Vec<String>,
    /// The files of the web tier's steps a scenario said there are.
    web_tiers_files: Vec<WebTiersFile>,
    named: Option<bool>,
    /// The files that were named, where every file of a kind was checked.
    every_named: Option<Vec<PathBuf>>,
}

impl Layers {
    fn give(&mut self, kind: Kind, text: String) {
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
