//! The steps of `asset_names.feature`, carried out against `rust/crates/web/src/assets.rs`. The
//! files are real ones, in a folder of the scenario's own, because what is asked is what the
//! machine says of a file: its size and the time it was last changed. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use croquetscores_web::assets::read_assets;
use cucumber::{World, given, then, when};

/// The scenario's folder of files, and the names they were given each time they were read.
#[derive(Debug, Default, World)]
struct Names {
    /// The folder the scenario's files are in, removed after it.
    folder: Option<PathBuf>,
    /// The files the scenario has written, which are the ones asked for.
    asked: BTreeSet<String>,
    /// The names the files were given each time they were read, in order.
    reads: Vec<HashMap<String, String>>,
}

/// How many folders this run has made, so that each scenario's has a name of its own: they are
/// run side by side, and what one writes must not be what another reads.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

impl Names {
    /// Where the file `name` is in the scenario's folder.
    ///
    /// # Panics
    ///
    /// Where no folder of files has been made.
    fn path(&self, name: &str) -> PathBuf {
        self.folder
            .as_deref()
            .expect("There is no folder of files.")
            .join(name)
    }

    /// Writes `contents` to the file `name`, and asks for it by that name from then on.
    ///
    /// # Panics
    ///
    /// Where no folder of files has been made, or the file, or the folder it is named in, cannot be
    /// written.
    fn write(&mut self, name: &str, contents: &str) -> PathBuf {
        let path = self.path(name);
        // A file may be named inside a folder, which is then made for it.
        std::fs::create_dir_all(path.parent().expect("the folder the file is in"))
            .expect("a folder");
        std::fs::write(&path, contents).expect("a file written");
        self.asked.insert(name.to_owned());
        path
    }

    /// Every file the scenario has written is asked for by its name, as a page asks for the
    /// stylesheet, so that what is read is what the site would give a page.
    ///
    /// # Panics
    ///
    /// Where no folder of files has been made, or the files cannot be read, or a file written is
    /// not among those read, as `Assets::url` says.
    fn read(&mut self) {
        let folder = self
            .folder
            .as_deref()
            .expect("There is no folder of files.");
        let assets = read_assets(folder).expect("the files read");
        self.reads.push(
            self.asked
                .iter()
                .map(|name| (name.clone(), assets.url(name)))
                .collect(),
        );
    }

    /// The name `file` was given the first time the files were read.
    ///
    /// # Panics
    ///
    /// As `name_in` does: where the files have not been read, or `file` was not given a name.
    fn first_name_of(&self, file: &str) -> &str {
        name_in(self.reads.first(), file)
    }

    /// The name `file` was given the last time the files were read.
    ///
    /// # Panics
    ///
    /// As `name_in` does: where the files have not been read, or `file` was not given a name.
    fn last_name_of(&self, file: &str) -> &str {
        name_in(self.reads.last(), file)
    }

    /// The code in the name `file` was given the last time the files were read.
    ///
    /// # Panics
    ///
    /// Where the name has no code in it, or the files have not been read, or `file` was not given a
    /// name.
    fn code_of(&self, file: &str) -> &str {
        code_in(self.last_name_of(file))
            .unwrap_or_else(|| panic!("{file} has no code in its name."))
    }
}

/// The name `file` was given in `read`.
///
/// # Panics
///
/// Where there was no read, or `file` was not given a name in it.
fn name_in<'read>(read: Option<&'read HashMap<String, String>>, file: &str) -> &'read str {
    read.and_then(|names| names.get(file))
        .unwrap_or_else(|| panic!("There is no name for {file}."))
}

/// The code in a name: eight characters of hexadecimal between two dots, before an extension
/// that ends the name.
fn code_in(name: &str) -> Option<&str> {
    let (rest, extension) = name.rsplit_once('.')?;
    let (_, code) = rest.rsplit_once('.')?;
    let is_code = code.len() == 8
        && code
            .chars()
            .all(|character| matches!(character, '0'..='9' | 'a'..='f'));
    (is_code && !extension.is_empty()).then_some(code)
}

// The files -----------------------------------------------------------------

/// Makes a folder of the scenario's own for its files.
///
/// # Panics
///
/// Where the folder cannot be made.
#[given(expr = "a folder of the site's files")]
fn a_folder_of_the_sites_files(world: &mut Names) {
    let folder = std::env::temp_dir().join(format!(
        "asset-names-{}-{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    // An earlier run that was stopped before it tidied up, and was given the same number by the
    // machine, may have left one of this name behind.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    world.folder = Some(folder);
}

/// Writes the file `name` before what the scenario is about.
///
/// # Panics
///
/// As `write` does: where no folder of files has been made, or the file cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the file {string} says {string}")]
fn the_file_says(world: &mut Names, name: String, contents: String) {
    world.write(&name, &contents);
}

/// Writes the file `name` among the files already read.
///
/// # Panics
///
/// As `write` does: where no folder of files has been made, or the file cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the file {string} is added saying {string}")]
fn the_file_is_added_saying(world: &mut Names, name: String, contents: String) {
    world.write(&name, &contents);
}

// The time moves on as well as the contents change, as it does when a file is written a minute
// after it was last: on a machine whose clock counts coarsely, or with two writes close
// together, the time written would be the same and the file would not look changed to anything
// that goes by it.
/// Writes the file `name` again with `contents`, with its time moved on ten seconds.
///
/// # Panics
///
/// Where no folder of files has been made, or the file is not there, or it cannot be written or its
/// time moved on, or moving it on would pass the last time the machine can hold, which never
/// happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the file {string} is changed to say {string}")]
fn the_file_is_changed_to_say(world: &mut Names, name: String, contents: String) {
    let before = std::fs::metadata(world.path(&name))
        .and_then(|metadata| metadata.modified())
        .expect("the time the file was last changed");
    let path = world.write(&name, &contents);
    File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(before + Duration::from_secs(10)))
        .expect("the time moved on");
}

/// Writes the file `name` again with `contents`, putting its time back as it was.
///
/// # Panics
///
/// Where the new contents are not the length of the old, or the time cannot be put back, or
/// no folder of files has been made, or the file is not there or cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the file {string} is changed to say {string} without its size or time moving")]
fn the_file_is_changed_without_moving(world: &mut Names, name: String, contents: String) {
    let before = std::fs::metadata(world.path(&name)).expect("what the machine says of the file");
    let modified = before.modified().expect("the time it was last changed");
    let path = world.write(&name, &contents);
    File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(modified))
        .expect("the time put back");

    // The scenario is about a file that looks the same, so it has to: a different length would
    // be seen, and so would a different time.
    let after = std::fs::metadata(&path).expect("what the machine says of the file");
    assert_eq!(
        after.len(),
        before.len(),
        "The new contents are not the length of the old."
    );
    assert_eq!(
        after.modified().expect("the time it was last changed"),
        modified,
        "The time the file was last changed was not put back."
    );
}

// The reading ---------------------------------------------------------------

/// Reads the files before what the scenario is about.
///
/// # Panics
///
/// As `read` does: where no folder of files has been made, or the files cannot be read.
#[given(expr = "the files have been read")]
fn the_files_have_been_read(world: &mut Names) {
    world.read();
}

/// Reads the files.
///
/// # Panics
///
/// As `read` does: where no folder of files has been made, or the files cannot be read.
#[when(expr = "the files are read")]
fn the_files_are_read(world: &mut Names) {
    world.read();
}

/// Reads the files once more, after something was done to them.
///
/// # Panics
///
/// As `read` does: where no folder of files has been made, or the files cannot be read.
#[when(expr = "the files are read again")]
fn the_files_are_read_again(world: &mut Names) {
    world.read();
}

// The names -----------------------------------------------------------------

/// Checks that the name `file` was last given has a code in it.
///
/// # Panics
///
/// Where the name has no code in it, or the files have not been read, or `file` was not given a
/// name.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name of {string} has a code in it")]
fn the_name_has_a_code_in_it(world: &mut Names, file: String) {
    world.code_of(&file);
}

/// Checks how the name `file` was last given ends.
///
/// # Panics
///
/// Where the name does not end in `ending`, or the files have not been read, or `file` was not
/// given a name.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name of {string} ends in {string}")]
fn the_name_ends_in(world: &mut Names, file: String, ending: String) {
    let name = world.last_name_of(&file);
    assert!(name.ends_with(&ending), "{name} does not end in {ending}.");
}

/// Checks that two files were last given names with different codes.
///
/// # Panics
///
/// Where the codes are the same, or either name has no code, or the files have not been read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} and {string} have different codes")]
fn they_have_different_codes(world: &mut Names, first: String, second: String) {
    assert_ne!(world.code_of(&first), world.code_of(&second));
}

/// Checks that two files were last given names with the same code.
///
/// # Panics
///
/// Where the codes differ, or either name has no code, or the files have not been read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} and {string} have the same code")]
fn they_have_the_same_code(world: &mut Names, first: String, second: String) {
    assert_eq!(world.code_of(&first), world.code_of(&second));
}

/// Checks that `file` was given the same name the last time the files were read as the first.
///
/// # Panics
///
/// Where the names differ, or the files have not been read, or `file` was not given a name.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} has the same name as it had")]
fn it_has_the_same_name_as_it_had(world: &mut Names, file: String) {
    assert_eq!(world.last_name_of(&file), world.first_name_of(&file));
}

/// Checks that `file` was given a different name the last time the files were read from the first.
///
/// # Panics
///
/// Where the names are the same, or the files have not been read, or `file` was not given a name.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} has a different name from the one it had")]
fn it_has_a_different_name(world: &mut Names, file: String) {
    assert_ne!(world.last_name_of(&file), world.first_name_of(&file));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A scenario's folder is
    // taken away once it is over, whether it passed or not.
    futures::executor::block_on(
        Names::cucumber()
            .fail_on_skipped()
            .after(|_, _, _, _, world| {
                Box::pin(async move {
                    if let Some(folder) = world.and_then(|world| world.folder.take()) {
                        let _ = std::fs::remove_dir_all(folder);
                    }
                })
            })
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/asset_names.feature"
            )),
    );
}
