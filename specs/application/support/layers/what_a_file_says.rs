//! The steps of `layers.feature`, in `application/layers.steps.rs`: what a file says.

use super::reading::{Token, a_path_goes_on, is_mark, is_name};

/// The files a file includes by their path, and the name each is included under.
pub(super) fn included(read: &[Token]) -> Vec<(String, String)> {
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

pub(super) fn is_the_infrastructures(path: &str) -> bool {
    path.contains("infrastructure/")
}

pub(super) fn is_the_web_tiers(path: &str) -> bool {
    path.contains("web-units/")
}

/// The names a file gives `the_crate`, as `extern crate … as infra;` or `use … as infra;` give it
/// one.
pub(super) fn names_for_the_crate(read: &[Token], the_crate: &str) -> Vec<String> {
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
pub(super) fn says_any_of(read: &[Token], names: &[String]) -> bool {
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

pub(super) fn defines_steps(read: &[Token]) -> bool {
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
