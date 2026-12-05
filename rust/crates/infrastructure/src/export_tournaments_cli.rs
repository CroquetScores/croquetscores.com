//! The script that exports the tournaments of croquet and of gateball to a folder of files, which
//! is a Git repository of its own (export_tournaments_cli.feature).
//!
//! So far it checks what it is told and the folder it is given: that the folder is there, is a
//! repository and has a remote to push to, and says where it is not. Reading the tournaments,
//! writing their files, publishing them, emailing the administrator of a failure, and `--test`
//! and `--all` come with the rules of the feature that ask for them.

use std::path::{Path, PathBuf};

use async_trait::async_trait;

use crate::maintenance::Exit;

/// What the script is told, as its settings give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportSettings {
    /// Where `--folder` is read from where it is not a whole path.
    pub working_folder: PathBuf,
}

/// How a run of Git ended, and what it said as it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitEnded {
    pub code: i32,
    /// What it wrote as its answer, which is what is read.
    pub said: String,
    /// What it wrote as its complaint, which is only for saying why it failed.
    pub complaint: String,
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait ExportWorld: Send + Sync {
    /// Runs Git in `folder` with `args`, giving it `input` to read where there is some. Git
    /// running and failing is a [`GitEnded`].
    ///
    /// # Errors
    ///
    /// Where Git could not be run at all.
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded>;

    fn say(&self, line: &str);
}

const USAGE: &str = "Usage: export:tournaments --folder <folder>";

// What the command line said: the folder, or what was wrong with what it said.
enum Told<'a> {
    Folder(&'a str),
    NoFolder,
    Mistake(String),
}

fn told_by(args: &[String]) -> Told<'_> {
    let mut folder = None;
    let mut at = 0;
    while let Some(arg) = args.get(at) {
        if arg != "--folder" {
            return Told::Mistake(format!("{arg} is not known."));
        }
        match args.get(at + 1) {
            Some(value) if !value.starts_with("--") => folder = Some(value.as_str()),
            _ => return Told::NoFolder,
        }
        at += 2;
    }
    folder.map_or(Told::NoFolder, Told::Folder)
}

// Says that the run failed, at which step and why. The administrator is not emailed yet: that
// comes with the rule of the feature that asks for it.
fn failed(world: &dyn ExportWorld, step: &str, why: Option<&str>) -> Exit {
    world.say("The export failed.");
    world.say(&format!("The failure was {step}."));
    if let Some(why) = why {
        world.say(&format!("Why: {why}"));
    }
    Exit::Failure
}

/// The script's work, with the arguments as the command line gives them: checks that the folder it
/// is told is there, is a Git repository and has a remote, and says where it is not.
pub async fn run_export_tournaments(
    args: &[String],
    settings: &ExportSettings,
    world: &dyn ExportWorld,
) -> Exit {
    let folder = match told_by(args) {
        Told::Mistake(mistake) => {
            world.say(&mistake);
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::NoFolder => {
            world.say("The folder is needed: --folder says where the files are written.");
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::Folder(folder) => settings.working_folder.join(folder),
    };

    // Not made where it is not there: files written to a folder made for a mistyped name would be
    // a second place they were quietly kept.
    if !folder.is_dir() {
        return failed(world, "that the folder is not there", None);
    }
    if !folder.join(".git").exists() {
        return failed(world, "that the folder is not a Git repository", None);
    }
    let remotes = match world.git(&folder, &["remote"], None).await {
        Ok(remotes) => remotes,
        Err(failure) => {
            return failed(
                world,
                "asking the folder for its remote",
                Some(&failure.to_string()),
            );
        }
    };
    let has_a_remote = remotes.said.lines().any(|line| !line.trim().is_empty());
    if remotes.code != 0 || !has_a_remote {
        return failed(world, "that the folder has no remote", None);
    }
    Exit::Success
}
