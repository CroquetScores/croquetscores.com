//! The steps of `build_version.feature`, carried out against the working out, the writing down and
//! the reading of a build's version. The history is a real one, made with git in a folder of the
//! scenario's own, because what is asked is what git says of it: a stand-in that agreed with the
//! code about how to count would agree with it wherever it was wrong. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use croquetscores_infrastructure::build_version::{
    read_built_version, version_of_history, write_built_version,
};
use cucumber::{World, given, then, when};

/// What a scenario of a build's version knows: the folders it made, the history, and what was
/// worked out, written down and read.
#[derive(Debug, Default, World)]
struct Version {
    /// The folders made for the scenario, all removed after it.
    made: Vec<PathBuf>,
    /// The folder the history is in.
    history: Option<PathBuf>,
    /// What was worked out of it.
    worked: Found,
    /// Where the build wrote down its version.
    recorded: Option<PathBuf>,
    /// What the site read of it.
    read: Found,
}

/// What working out or reading a version came to, once it has been done.
#[derive(Debug, Default, Clone, Copy)]
enum Found {
    /// It has not been done yet.
    #[default]
    NotYet,
    /// It was done, and found no version.
    Nothing,
    /// It was done, and found this version.
    Version(u64),
}

impl Found {
    /// What was found, from the version, if any, that doing it answered.
    fn of(version: Option<u64>) -> Self {
        version.map_or(Self::Nothing, Self::Version)
    }

    /// The version found, if any.
    ///
    /// # Panics
    ///
    /// Where it has not been done yet, saying `not_yet`.
    fn version(self, not_yet: &str) -> Option<u64> {
        match self {
            Self::NotYet => panic!("{not_yet}"),
            Self::Nothing => None,
            Self::Version(version) => Some(version),
        }
    }
}

impl Version {
    /// A folder of the scenario's own, in the system's temporary folder, removed after it.
    ///
    /// # Panics
    ///
    /// Where the folder cannot be made in the system's temporary folder.
    fn folder(&mut self) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("build-version-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).expect("a folder");
        self.made.push(folder.clone());
        folder
    }

    /// The folder the history is in.
    ///
    /// # Panics
    ///
    /// Where the scenario has made no history.
    fn history(&self) -> &Path {
        self.history
            .as_deref()
            .expect("The scenario has no history.")
    }

    /// What was worked out of the history.
    ///
    /// # Panics
    ///
    /// Where the version has not been worked out yet.
    fn worked(&self) -> Option<u64> {
        self.worked.version("The version has not been worked out.")
    }

    /// What the site read of the version written down.
    ///
    /// # Panics
    ///
    /// Where the site has not read its version yet.
    fn read(&self) -> Option<u64> {
        self.read.version("The site has not read its version.")
    }

    /// Where a version would be written down, in a folder of the build's own that is not there
    /// until something is written.
    ///
    /// # Panics
    ///
    /// As `folder` does: where the folder cannot be made.
    fn record(&mut self) -> PathBuf {
        let recorded = self.folder().join("dist").join("version.json");
        self.recorded = Some(recorded.clone());
        recorded
    }
}

/// Git, told who is committing and to leave the repository as it is afterwards: there is nothing
/// to tidy in a history of empty commits. Nothing is read from standard input, so that a question
/// git asks is answered by its end rather than waited on.
///
/// # Panics
///
/// Where git cannot be started, or ends in failure.
fn git(folder: &Path, args: &[&str]) {
    let ran = Command::new("git")
        .args([
            "-c",
            "user.name=Spec",
            "-c",
            "user.email=spec@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::null())
        .output()
        .expect("git");
    assert!(
        ran.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&ran.stderr)
    );
}

/// Makes `count` empty commits in the history in `folder`.
///
/// # Panics
///
/// As `git` does: where git cannot be started, or ends in failure.
fn commit(folder: &Path, count: usize) {
    for _ in 0..count {
        git(folder, &["commit", "--allow-empty", "-m", "A commit"]);
    }
}

// The history ---------------------------------------------------------------

/// Makes a history of `count` commits on main, in a folder of the scenario's own.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made, or where git cannot be started or ends in
/// failure.
#[given(expr = "a history of {int} commits on main")]
fn a_history_of_commits(world: &mut Version, count: usize) {
    let folder = world.folder();
    git(&folder, &["init", "--quiet", "--initial-branch", "main"]);
    commit(&folder, count);
    world.history = Some(folder);
}

/// Merges `count` commits of a branch into main, with a merge commit.
///
/// # Panics
///
/// Where the scenario has made no history, or where git cannot be started or ends in failure.
#[given(expr = "a merge that brought in {int} commits of a branch")]
fn a_merge_that_brought_in(world: &mut Version, count: usize) {
    let folder = world.history();
    git(folder, &["switch", "--quiet", "--create", "merged"]);
    commit(folder, count);
    git(folder, &["switch", "--quiet", "main"]);
    git(
        folder,
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message",
            "A merge",
            "merged",
        ],
    );
}

/// Makes `count` commits on a branch that is left unmerged, and goes back to main.
///
/// # Panics
///
/// Where the scenario has made no history, or where git cannot be started or ends in failure.
#[given(expr = "{int} commits on a branch that has not been merged")]
fn commits_on_an_unmerged_branch(world: &mut Version, count: usize) {
    let folder = world.history();
    git(folder, &["switch", "--quiet", "--create", "unmerged"]);
    commit(folder, count);
    git(folder, &["switch", "--quiet", "main"]);
}

/// Cloned from the first, as a build in CI has it: the commit it is at and none before it.
///
/// # Panics
///
/// Where the scenario has made no history, where a folder of the scenario's own cannot be made, or
/// where git cannot be started or ends in failure.
#[given(expr = "the history has been cut short")]
fn the_history_has_been_cut_short(world: &mut Version) {
    let whole = format!("file://{}", world.history().display());
    let folder = world.folder();
    git(&folder, &["clone", "--quiet", "--depth", "1", &whole, "."]);
    world.history = Some(folder);
}

/// Takes a folder of the scenario's own, with no history in it, as the history.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made.
#[given(expr = "a folder with no history")]
fn a_folder_with_no_history(world: &mut Version) {
    world.history = Some(world.folder());
}

/// Works out the version of the history.
///
/// # Panics
///
/// Where the scenario has made no history.
#[when(expr = "the version is worked out")]
fn the_version_is_worked_out(world: &mut Version) {
    world.worked = Found::of(version_of_history(world.history()));
}

/// Checks the version worked out is `expected`.
///
/// # Panics
///
/// Where the version has not been worked out, or is not `expected`.
#[then(expr = "the version is {int}")]
fn the_version_is(world: &mut Version, expected: u64) {
    assert_eq!(world.worked(), Some(expected));
}

/// Checks no version was worked out of the history.
///
/// # Panics
///
/// Where the version has not been worked out, or a version was.
#[then(expr = "no version is known")]
fn no_version_is_known(world: &mut Version) {
    assert_eq!(world.worked(), None);
}

// What the build wrote down -------------------------------------------------

/// Writes down version `version`, as a build does.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made, or the version cannot be written down.
#[given(expr = "a build that wrote down version {int}")]
fn a_build_that_wrote_down_version(world: &mut Version, version: u64) {
    write_built_version(&world.record(), Some(version)).expect("written down");
}

/// Writes down that there is no version, as a build does.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made, or what is written cannot be written down.
#[given(expr = "a build that wrote down no version")]
fn a_build_that_wrote_down_no_version(world: &mut Version) {
    write_built_version(&world.record(), None).expect("nothing written down");
}

/// Written to where the build before it wrote, as the next build of the same site is.
///
/// # Panics
///
/// Where the scenario has no build, or what is written cannot be written down.
#[given(expr = "a build after it that wrote down no version")]
fn a_build_after_it_wrote_down_no_version(world: &mut Version) {
    let recorded = world
        .recorded
        .as_deref()
        .expect("The scenario has no build.");
    write_built_version(recorded, None).expect("nothing written down");
}

/// Where a version would be, and nothing there: development, where nothing is built.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made.
#[given(expr = "nothing was built")]
fn nothing_was_built(world: &mut Version) {
    world.record();
}

/// Written by hand and not by the build, which would not write what is not a version.
///
/// # Panics
///
/// Where a folder of the scenario's own cannot be made, or what is written cannot be written down.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a build that wrote down {string} as its version")]
fn a_build_that_wrote_down_something_else(world: &mut Version, written: String) {
    let recorded = world.record();
    std::fs::create_dir_all(recorded.parent().expect("its folder")).expect("a folder");
    std::fs::write(
        recorded,
        serde_json::json!({ "version": written }).to_string(),
    )
    .expect("written down");
}

/// Reads the version the build wrote down, as the site does.
///
/// # Panics
///
/// Where the scenario has no build.
#[when(expr = "the site reads its version")]
fn the_site_reads_its_version(world: &mut Version) {
    let recorded = world
        .recorded
        .as_deref()
        .expect("The scenario has no build.");
    world.read = Found::of(read_built_version(recorded));
}

/// Checks the version the site read is `expected`.
///
/// # Panics
///
/// Where the site has not read its version, or read another.
#[then(expr = "the site's version is {int}")]
fn the_sites_version_is(world: &mut Version, expected: u64) {
    assert_eq!(world.read(), Some(expected));
}

/// Checks the site read no version.
///
/// # Panics
///
/// Where the site has not read its version, or read one.
#[then(expr = "the site has no version")]
fn the_site_has_no_version(world: &mut Version) {
    assert_eq!(world.read(), None);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A scenario's folders are
    // taken away once it is over, whether it passed or not.
    Version::cucumber()
        .fail_on_skipped()
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                for folder in world.map_or_else(Vec::new, |world| std::mem::take(&mut world.made)) {
                    let _ = std::fs::remove_dir_all(folder);
                }
            })
        })
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/build_version.feature"
        ))
        .await;
}
