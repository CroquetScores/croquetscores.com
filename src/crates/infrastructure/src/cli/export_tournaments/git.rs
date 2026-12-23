//! The export of the tournaments to a repository of their own, in `cli/export_tournaments.rs`: the
//! repository pulled, what changed committed and pushed, and the remote's address kept out of what
//! is said.

use std::path::Path;

use url::Url;

use crate::maintenance::Exit;

use super::{ExportWorld, Failing, GitEnded};

// Why Git failed, for whoever reads the failure to act on: Git puts its reasons in its complaint,
// but some commands give them as their answer instead.
fn why_of(ended: &GitEnded) -> String {
    let complaint = ended.complaint.trim();
    if complaint.is_empty() {
        ended.said.trim().to_owned()
    } else {
        complaint.to_owned()
    }
}

// The branch the folder is on, and the commit the remote's branch of that name is at, or nothing
// where the remote does not have it yet: what is pushed to, and whether there is anything to push.
pub(super) struct Pulled {
    branch: String,
    remote_head: String,
}

// Brings the folder's branch up to the remote's, where the remote has the branch: a remote that
// has nothing yet, as one does before the first push, has nothing to pull. Answers why where it
// could not.
pub(super) async fn pull(
    world: &dyn ExportWorld,
    folder: &Path,
    remote: &str,
) -> Result<Pulled, String> {
    let git = |args: &'static [&'static str]| world.git(folder, args, None);
    let branch = git(&["symbolic-ref", "--short", "HEAD"])
        .await
        .map_err(|failure| failure.to_string())?;
    if branch.code != 0 {
        return Err("The folder is not on a branch.".to_owned());
    }
    let on = branch.said.trim();
    let heads = format!("refs/heads/{on}");
    let there = world
        .git(folder, &["ls-remote", "--heads", remote, &heads], None)
        .await
        .map_err(|failure| failure.to_string())?;
    if there.code != 0 {
        return Err(why_of(&there));
    }
    let remote_head = there
        .said
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned();
    let pulled = Pulled {
        branch: on.to_owned(),
        remote_head,
    };
    if pulled.remote_head.is_empty() {
        return Ok(pulled);
    }
    let ended = world
        .git(folder, &["pull", "--ff-only", remote, on], None)
        .await
        .map_err(|failure| failure.to_string())?;
    if ended.code != 0 {
        let why = why_of(&ended);
        return Err(if why.is_empty() {
            "The folder and its remote have each gone their own way.".to_owned()
        } else {
            why
        });
    }
    Ok(pulled)
}

// Whether `name` is where a tournament's file would be: a year of four digits, a sport, and a
// name of JSON.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the script writes `.json` in lower case, and takes only what it wrote"
)]
fn is_a_tournaments_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    matches!(parts.as_slice(), [year, sport, file]
        if year.len() == 4
            && year.bytes().all(|byte| byte.is_ascii_digit())
            && !sport.is_empty()
            && file.len() > ".json".len()
            && file.ends_with(".json"))
}

// The files the run is to commit, by their names from the folder, each once: what it wrote and
// removed, and what an earlier run wrote or removed and was stopped before committing, since both
// are the run's. Nothing else in the folder is, so somebody else's change is left as it was.
pub(super) struct ToCommit {
    staged: Vec<String>,
    pub(super) removed: Vec<String>,
}

pub(super) async fn to_commit(
    world: &dyn ExportWorld,
    folder: &Path,
    wanted: &[(String, Option<String>)],
    written: &[String],
) -> Result<ToCommit, String> {
    // Without renames, so that each entry is one name: a rename is two, the second with no code
    // before it, and a file removed and another written that look alike would be read as one.
    let status = world
        .git(
            folder,
            &[
                "status",
                "--porcelain",
                "-z",
                "--untracked-files=all",
                "--no-renames",
            ],
            None,
        )
        .await
        .map_err(|failure| failure.to_string())?;
    if status.code != 0 {
        return Err(why_of(&status));
    }
    let is_wanted = |name: &str| wanted.iter().any(|(each, _)| each == name);
    // Each written by name as well, so that one Git will not stage, as one it is told to ignore
    // is, fails the run rather than being left out unsaid.
    let mut to_commit = ToCommit {
        staged: written.to_vec(),
        removed: Vec::new(),
    };
    for entry in status.said.split('\0') {
        let (Some(code), Some(name)) = (entry.get(..2), entry.get(3..)) else {
            continue;
        };
        let into = if is_wanted(name) {
            &mut to_commit.staged
        } else if code.contains('D') && is_a_tournaments_name(name) {
            &mut to_commit.removed
        } else {
            continue;
        };
        // A name can be in the status twice, removed and staged and then written again.
        if !into.iter().any(|each| each == name) {
            into.push(name.to_owned());
        }
    }
    Ok(to_commit)
}

// Ended by a nought, since a name may hold any other character, a new line among them.
pub(super) fn listed(names: &[String]) -> String {
    names.iter().fold(String::new(), |mut listed, name| {
        listed.push_str(name);
        listed.push('\0');
        listed
    })
}

// The paths from the input, read literally, so that a name holding a character Git would read as
// a pattern is never taken for others.
const FROM_INPUT: [&str; 3] = [
    "--literal-pathspecs",
    "--pathspec-from-file=-",
    "--pathspec-file-nul",
];

// Stages what the run is to commit, and commits only that, so that what somebody else had staged
// is not swept in. Answers how many files the commit was of, or nothing where there were none.
pub(super) async fn commit(
    world: &dyn ExportWorld,
    folder: &Path,
    to_commit: &ToCommit,
    message: &str,
) -> Result<usize, String> {
    let ToCommit { staged, removed } = to_commit;
    let ran = |ended: std::io::Result<GitEnded>| -> Result<(), String> {
        let ended = ended.map_err(|failure| failure.to_string())?;
        if ended.code == 0 {
            Ok(())
        } else {
            Err(why_of(&ended))
        }
    };
    if !staged.is_empty() {
        let [literal, from, nul] = FROM_INPUT;
        let args = [literal, "add", from, nul];
        ran(world.git(folder, &args, Some(&listed(staged))).await)?;
    }
    if !removed.is_empty() {
        let [literal, from, nul] = FROM_INPUT;
        let args = [
            literal,
            "rm",
            "--cached",
            "--ignore-unmatch",
            "-q",
            from,
            nul,
        ];
        ran(world.git(folder, &args, Some(&listed(removed))).await)?;
    }
    let every: Vec<String> = staged.iter().chain(removed).cloned().collect();
    if every.is_empty() {
        return Ok(0);
    }
    let [literal, from, nul] = FROM_INPUT;
    let args = [literal, "commit", "--only", "-m", message, from, nul];
    ran(world.git(folder, &args, Some(&listed(&every))).await)?;
    Ok(every.len())
}

// What stands in for an address Git said in a failure, whether it was the remote's or not.
const THE_REMOTE: &str = "(the remote)";

// Each place in `text` where `found` finds what is to be hidden is replaced by what it answers
// with, trying each place in turn as a pattern replaced throughout would. Written out here, and not
// as patterns, since a library of patterns is a dependency this crate does not otherwise need for
// two of them.
fn hidden_where(text: &str, found: impl Fn(&[char]) -> Option<(usize, &'static str)>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut said = String::new();
    let mut at = 0;
    while at < chars.len() {
        if let Some((taken, instead)) = found(&chars[at..]) {
            said.push_str(instead);
            at += taken;
        } else {
            said.push(chars[at]);
            at += 1;
        }
    }
    said
}

// What JavaScript's patterns count as a space, which is not quite what Rust counts as
// whitespace, so that the text hidden is the text hidden before.
fn is_a_space(each: char) -> bool {
    each == '\u{feff}' || (each.is_whitespace() && each != '\u{85}')
}

// How many of `chars`, from the first, are none of `not`, and not a space.
fn none_of(chars: &[char], not: &[char]) -> usize {
    chars
        .iter()
        .take_while(|each| !is_a_space(**each) && !not.contains(each))
        .count()
}

// `text` with the remote's address, and any password in any address, left out: Git says where it
// could not reach, and an address may hold a password. The password and the host, with its port and
// without, are hidden on their own as well as the whole address, the longest first, since a failure
// may say the host without the rest. That is a little more than was hidden before, which left a
// host without its port said. The name before the password is not hidden, since one such as "git"
// is a word Git's own failures say; and so this is not `without_address`, which hides it. What is
// hidden after that is whatever an address said that this was not told of: who is signed in, after
// "//" and before "@", and an address written as "who@host:".
pub(super) fn without_remote(text: &str, address: Option<&str>) -> String {
    let mut said = text.to_owned();
    if let Some(address) = address.filter(|address| !address.is_empty()) {
        let mut hidden = vec![address.to_owned()];
        // Not an address of the kind with parts where it cannot be read as one, and so hidden whole.
        if let Ok(url) = Url::parse(address) {
            let hostname = url.host_str().unwrap_or_default();
            let host = url
                .port()
                .map_or_else(|| hostname.to_owned(), |port| format!("{hostname}:{port}"));
            for part in [url.password().unwrap_or_default(), &host, hostname] {
                // As it was written and as an address spells it, since a failure may say either.
                let decoded = percent_encoding::percent_decode_str(part)
                    .decode_utf8_lossy()
                    .into_owned();
                for each in [decoded, part.to_owned()] {
                    if !each.is_empty() && !hidden.contains(&each) {
                        hidden.push(each);
                    }
                }
            }
        }
        hidden.sort_by_key(|part| std::cmp::Reverse(part.len()));
        for part in &hidden {
            said = said.replace(part.as_str(), THE_REMOTE);
        }
    }
    let said = hidden_where(&said, |rest| {
        let who = none_of(rest.get(2..)?, &['/', '@']);
        (rest.starts_with(&['/', '/']) && rest.get(2 + who) == Some(&'@'))
            .then_some((2 + who + 1, "//(hidden)@"))
    });
    hidden_where(&said, |rest| {
        let who = none_of(rest, &['@', '/', ':', '\'']);
        let host_at = who + 1;
        let host = none_of(rest.get(host_at..)?, &[':', '/', '\'']);
        (who > 0
            && rest.get(who) == Some(&'@')
            && host > 0
            && rest.get(host_at + host) == Some(&':'))
        .then_some((host_at + host + 1, "(hidden):"))
    })
}

pub(super) async fn pushed(
    world: &dyn ExportWorld,
    folder: &Path,
    failing: &Failing<'_>,
    remote: &str,
    pulled: &Pulled,
    committed: usize,
) -> Exit {
    // Pushed where the folder has a commit the remote does not, which is one an earlier run made
    // and could not push as much as this run's own.
    let head = world
        .git(folder, &["rev-parse", "--verify", "-q", "HEAD"], None)
        .await
        .ok()
        .filter(|ended| ended.code == 0)
        .map(|ended| ended.said.trim().to_owned());
    if head.is_none_or(|head| head == pulled.remote_head) {
        if committed == 0 {
            world.say("There was nothing to commit.");
        }
        return Exit::Success;
    }
    match world
        .git(folder, &["push", remote, &pulled.branch], None)
        .await
    {
        Ok(pushed) if pushed.code == 0 => {}
        Ok(pushed) => {
            return failing
                .failed("pushing the folder", Some(&why_of(&pushed)))
                .await;
        }
        Err(failure) => {
            return failing
                .failed("pushing the folder", Some(&failure.to_string()))
                .await;
        }
    }
    world.say("The files were pushed.");
    Exit::Success
}
