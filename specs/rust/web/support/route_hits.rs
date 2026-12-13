//! What the run's sites were asked, kept in a file when the run ends, so that
//! `croquetscores-check-routes` (`route_check.rs`) can say which of the site's routes no scenario reached. The
//! requests are read from the site's log, which already says each one, so that nothing is added
//! to the site for it and a site written another way need only log each request as the TypeScript
//! one does. The TypeScript harness's is `specs/web/support/routeHits.ts`.
//!
//! A file to each run, named so that two never meet: the workers of a run and the shards of a
//! pull request's run each write their own, and what they have kept is put together by whoever
//! reads the folder. Only the method and the address are kept, without what follows a question
//! mark, which is a reader's and is what the check does not need.
use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;

use super::site::{logged_since, random_hex, root};

// Beside the other reports, which are not kept in the repository, wherever the run was told to
// put them.
fn folder() -> PathBuf {
    root()
        .join(std::env::var("CUCUMBER_REPORTS_FOLDER").unwrap_or_else(|_| "reports".to_owned()))
        .join("route-hits")
}

fn asked() -> Vec<(String, String)> {
    let mut seen = BTreeSet::new();
    for line in logged_since(0) {
        // A line that is not JSON is not one the site wrote as a record: something it printed.
        let Ok(said) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let request = &said["req"];
        if let (Some(method), Some(url)) = (request["method"].as_str(), request["url"].as_str()) {
            let path = url.split('?').next().unwrap_or_default();
            seen.insert((method.to_owned(), path.to_owned()));
        }
    }
    seen.into_iter().collect()
}

/// Writes what the run's sites were asked to a file of the run's own, once its scenarios are
/// over.
///
/// # Panics
///
/// Where the folder or the file cannot be written.
pub fn after_all() {
    let requests = asked();
    // A run that was given no scenario of the site's has nothing to say, and saying it would read
    // as a run that reached nothing.
    if requests.is_empty() {
        return;
    }
    let folder = folder();
    std::fs::create_dir_all(&folder).expect("the folder of the route hits");
    let requests: Vec<[String; 2]> = requests
        .into_iter()
        .map(|(method, path)| [method, path])
        .collect();
    std::fs::write(
        folder.join(format!("{}-{}.json", std::process::id(), random_hex(4))),
        serde_json::to_string(&requests).expect("the route hits written as JSON"),
    )
    .expect("the route hits written");
}
