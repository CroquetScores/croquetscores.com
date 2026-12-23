//! The export of the tournaments to a repository of their own, in `cli/export_tournaments.rs`: the
//! record kept in the folder of what each tournament was when it was last exported.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use super::LAYOUT;

// What was exported of a tournament, as the last run left it: where its file is, and the mark it
// had when it was read.
pub(super) struct Recorded {
    pub(super) address: String,
    pub(super) fingerprint: String,
}

// Kept inside the folder's own Git directory, which is never committed, so that it goes with the
// clone it is true of: a folder that is cloned again, or has its files put back by hand, has no
// record, and so is exported whole rather than believed.
fn record_file(folder: &Path) -> PathBuf {
    folder.join(".git").join("export-record.json")
}

// Nothing where there is no record, or one that cannot be read, or one of another layout, which
// says nothing of what a file would say now: each of those is a reason to read every tournament.
pub(super) fn recorded_in(folder: &Path) -> HashMap<String, Recorded> {
    let Ok(text) = std::fs::read_to_string(record_file(folder)) else {
        return HashMap::new();
    };
    let Ok(record) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };
    if record["layout"] != LAYOUT {
        return HashMap::new();
    }
    let Some(tournaments) = record["tournaments"].as_object() else {
        return HashMap::new();
    };
    tournaments
        .iter()
        .filter_map(|(id, recorded)| {
            Some((
                id.clone(),
                Recorded {
                    address: recorded["address"].as_str()?.to_owned(),
                    fingerprint: recorded["fingerprint"].as_str()?.to_owned(),
                },
            ))
        })
        .collect()
}

pub(super) fn record_in(
    folder: &Path,
    tournaments: &BTreeMap<String, Recorded>,
) -> std::io::Result<()> {
    let tournaments: serde_json::Map<String, serde_json::Value> = tournaments
        .iter()
        .map(|(id, recorded)| {
            (
                id.clone(),
                serde_json::json!({
                    "address": recorded.address,
                    "fingerprint": recorded.fingerprint,
                }),
            )
        })
        .collect();
    let text = serde_json::json!({ "layout": LAYOUT, "tournaments": tournaments }).to_string();
    // A name of its own until it is whole, as the files are.
    let file = record_file(folder);
    let mut partial = file.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, &file)
}
