//! The export of the tournaments to a repository of their own, in `cli/export_tournaments.rs`: the
//! files the folder is to hold, written where they changed, and those it is not to hold taken
//! away.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprints;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYear;
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::FilterChosen;

use super::recorded::Recorded;
use super::written::file_of;
use super::{ExportWorld, WEBSITES_EXPORTED};

// Each file is named from the folder by its tournament's address, so that it is found by whoever
// knows the page; and is nothing where the record says it is as it should be, and so was not read
// again.
pub(super) struct Reading {
    pub(super) wanted: Vec<(String, Option<String>)>,
    pub(super) to_record: BTreeMap<String, Recorded>,
    pub(super) read: usize,
}

// Every public tournament of the websites exported, each read unless the record says it is as it
// was.
pub(super) async fn files_wanted(
    world: &dyn ExportWorld,
    folder: &Path,
    recorded: &HashMap<String, Recorded>,
) -> Result<Reading, Failure> {
    // What marks each tournament is read before anything of the tournaments is, so that whatever
    // is kept while they are read is newer than the mark and shows as a change the next time. Read
    // after, the mark could be of a change the file was made without, and that change would be
    // missed.
    let mut marks = HashMap::new();
    for website in WEBSITES_EXPORTED {
        let asked = TournamentFingerprints {
            website: website.to_owned(),
        };
        for each in world.mediator().query(asked).await? {
            marks.insert(each.id, each.fingerprint);
        }
    }
    let mut listings = Vec::new();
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
                listings.push((website, listed));
            }
        }
    }

    // Read unless the record says it is as it was: the same mark and the same address, and a file
    // there. Anything that cannot be shown to be unchanged is read, so that a doubt is never
    // settled by leaving it.
    let mut to_record = BTreeMap::new();
    let mut to_read = Vec::new();
    for (website, listed) in &listings {
        let mark = marks.get(&listed.id);
        let unchanged = mark.is_some_and(|mark| {
            recorded.get(&listed.id).is_some_and(|before| {
                before.fingerprint == *mark
                    && before.address == listed.address
                    && folder.join(format!("{}.json", listed.address)).exists()
            })
        });
        if let Some(mark) = mark {
            to_record.insert(
                listed.id.clone(),
                Recorded {
                    address: listed.address.clone(),
                    fingerprint: mark.clone(),
                },
            );
        }
        to_read.push((!unchanged).then_some((*website, listed)));
    }
    let to_read_count = to_read.iter().flatten().count();
    let public = if listings.len() == 1 {
        "1 tournament is".to_owned()
    } else {
        format!("{} tournaments are", listings.len())
    };
    world.say(&format!("{public} public, and {to_read_count} to read."));

    let mut wanted = Vec::new();
    let mut read = 0;
    for ((_, listed), to_read_here) in listings.iter().zip(&to_read) {
        let name = format!("{}.json", listed.address);
        let Some((website, listed)) = to_read_here else {
            wanted.push((name, None));
            continue;
        };
        wanted.push((name, Some(file_of(world, website, listed).await?)));
        read += 1;
        // Said as it goes, so that a long read is seen to be going.
        if read % 25 == 0 || read == to_read_count {
            world.say(&format!("Read {read} of {to_read_count}."));
        }
    }
    Ok(Reading {
        wanted,
        to_record,
        read,
    })
}

// Written only where it would say something other than it does, so that a file whose tournament
// has not changed is left as it is, and a commit is of what changed. A name of its own until it is
// whole, so that the folder never holds half a file under the name of a whole one; what was begun
// is taken away where it could not be finished. Answers whether it was written, for the run to say
// how many were.
pub(super) fn write_file(
    world: &dyn ExportWorld,
    path: &Path,
    text: &str,
) -> std::io::Result<bool> {
    if std::fs::read_to_string(path).is_ok_and(|before| before == text) {
        return Ok(false);
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let written = world
        .write(&partial, text)
        .and_then(|()| std::fs::rename(&partial, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written.map(|()| true)
}

// The files the folder could hold of a tournament, by their names from the folder: under a year
// of four digits, then a sport, as a tournament's address is, since only there is a file the
// script wrote. Whether it did is asked of each file before it is taken away.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the script writes `.json` in lower case, and takes only what it wrote"
)]
fn tournament_files_in(folder: &Path) -> std::io::Result<Vec<String>> {
    fn folders_in(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                found.push((name, entry.path()));
            }
        }
        Ok(found)
    }
    let mut found = Vec::new();
    for (year, year_folder) in folders_in(folder)? {
        if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        for (sport, sport_folder) in folders_in(&year_folder)? {
            for entry in std::fs::read_dir(sport_folder)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                // Anything but a folder, so that a link to a file is taken away as the file would
                // be.
                if !entry.file_type()?.is_dir() && name.ends_with(".json") {
                    found.push(format!("{year}/{sport}/{name}"));
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

// Only a file that says it is of a tournament's layout is a tournament's to remove: one somebody
// else put under a year is theirs.
fn is_ours(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|said| said.get("layout").is_some_and(serde_json::Value::is_number))
}

// Takes away the file of each tournament no longer public, and the sport's and the year's folders
// it leaves empty, which would otherwise be left behind as folders of nothing. Answers how many
// were taken away, for the run to say.
pub(super) fn remove_files_not_wanted(
    folder: &Path,
    wanted: &[(String, Option<String>)],
) -> std::io::Result<usize> {
    let mut removed = 0;
    for name in tournament_files_in(folder)? {
        let path = folder.join(&name);
        if wanted.iter().any(|(each, _)| *each == name) || !is_ours(&path) {
            continue;
        }
        std::fs::remove_file(&path)?;
        removed += 1;
        for empty in path.ancestors().skip(1).take(2) {
            if std::fs::read_dir(empty)?.next().is_none() {
                std::fs::remove_dir(empty)?;
            }
        }
    }
    Ok(removed)
}
