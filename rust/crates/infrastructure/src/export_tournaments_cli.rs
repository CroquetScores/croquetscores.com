//! The script that exports the tournaments of croquet and of gateball to a folder of files, which
//! is a Git repository of its own (export_tournaments_cli.feature).
//!
//! So far it checks what it is told and the folder it is given, and writes a file for each public
//! tournament of the two websites, at its address, saying what the tournament is. Who played and
//! what was played, publishing the files, emailing the administrator of a failure, and `--test`
//! and `--all` come with the rules of the feature that ask for them.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::tournaments_in_year::TournamentsInYear;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    FilterChosen, TournamentOfWebsite,
};

use crate::maintenance::Exit;

/// The websites whose tournaments are exported, and no other: a try website is left out because
/// everything entered on it may be removed at any time.
pub const WEBSITES_EXPORTED: [&str; 2] = ["croquetscores.com", "gateballscores.com"];

/// Which layout of a file this is. A reader of the files is told by it that the layout has
/// changed, and so does not have to notice.
pub const LAYOUT: u32 = 2;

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

    /// The application, which is asked what the public pages ask, so that a file says what a
    /// reader of those pages can see and no more.
    fn mediator(&self) -> &Mediator;

    /// Writes `text` to `path`, which is a name of the file's own.
    ///
    /// # Errors
    ///
    /// Where it cannot.
    async fn write(&self, path: &Path, text: &str) -> std::io::Result<()>;

    fn say(&self, line: &str);
}

// What a file says, in the order it says it: a file is laid out the same way each run, with the
// same things in the same order, so that it changes only where what it says has changed. Written
// out here, since the JSON the rest of the site makes puts the names of an object in the order of
// the alphabet.
enum Said {
    Nothing,
    Flag(bool),
    Number(u32),
    Text(String),
    Thing(Vec<(&'static str, Said)>),
}

impl Said {
    fn text(text: &str) -> Self {
        Self::Text(text.to_owned())
    }

    // Two spaces for each step in, and a line to each thing, as the TypeScript site writes it, so
    // that a folder either has written is the same folder.
    fn written(&self, depth: usize, into: &mut String) {
        match self {
            Self::Nothing => into.push_str("null"),
            Self::Flag(flag) => into.push_str(if *flag { "true" } else { "false" }),
            Self::Number(number) => into.push_str(&number.to_string()),
            Self::Text(text) => into.push_str(&serde_json::Value::from(text.as_str()).to_string()),
            Self::Thing(said) if said.is_empty() => into.push_str("{}"),
            Self::Thing(said) => {
                into.push('{');
                for (at, (name, each)) in said.iter().enumerate() {
                    into.push_str(if at == 0 { "\n" } else { ",\n" });
                    into.push_str(&"  ".repeat(depth + 1));
                    into.push_str(&format!("\"{name}\": "));
                    each.written(depth + 1, into);
                }
                into.push('\n');
                into.push_str(&"  ".repeat(depth));
                into.push('}');
            }
        }
    }
}

// What the file of the tournament `listed` says.
fn file_of(listed: &TournamentOfWebsite) -> String {
    let said = Said::Thing(vec![
        ("layout", Said::Number(LAYOUT)),
        ("tournamentId", Said::text(&listed.id)),
        ("name", Said::text(&listed.name)),
        ("sport", Said::text(&listed.sport)),
        ("firstDay", Said::text(&listed.starts)),
        ("lastDay", Said::text(&listed.finishes)),
        ("country", Said::text(&listed.country)),
        (
            "region",
            listed.region.as_deref().map_or(Said::Nothing, Said::text),
        ),
        ("national", Said::Flag(listed.national)),
        ("international", Said::Flag(listed.international)),
    ]);
    let mut text = String::new();
    said.written(0, &mut text);
    text.push('\n');
    text
}

// Every public tournament of the websites exported, each with the name of its file from the
// folder, which is its address, so that the file is found by whoever knows the page.
async fn files_wanted(world: &dyn ExportWorld) -> Result<Vec<(String, String)>, Failure> {
    let mut wanted = Vec::new();
    for website in WEBSITES_EXPORTED {
        let years = TournamentYears {
            website: website.to_owned(),
            sport: None,
        };
        for year in world.mediator().query(years).await? {
            let in_year = TournamentsInYear {
                website: website.to_owned(),
                year: f64::from(year),
                chose: FilterChosen::default(),
                month: None,
            };
            for listed in world.mediator().query(in_year).await? {
                wanted.push((format!("{}.json", listed.address), file_of(&listed)));
            }
        }
    }
    Ok(wanted)
}

// A name of its own until it is whole, so that the folder never holds half a file under the name
// of a whole one.
async fn write_whole(world: &dyn ExportWorld, path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let written = match world.write(&partial, text).await {
        Ok(()) => std::fs::rename(&partial, path),
        Err(failure) => Err(failure),
    };
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written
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
/// is told is there, is a Git repository and has a remote, and says where it is not; then writes
/// each public tournament of the websites exported to a file of the folder.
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

    // Read before anything is written, so that a tournament that cannot be read fails the run with
    // nothing changed.
    let wanted = match files_wanted(world).await {
        Ok(wanted) => wanted,
        Err(failure) => {
            return failed(world, "reading the tournaments", Some(&failure.to_string()));
        }
    };
    for (name, text) in &wanted {
        if let Err(failure) = write_whole(world, &folder.join(name), text).await {
            return failed(world, "writing a file", Some(&failure.to_string()));
        }
    }
    Exit::Success
}
