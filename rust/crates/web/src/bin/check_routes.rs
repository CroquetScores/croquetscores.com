//! `croquetscores-check-routes [<folder or record>...]`, after a run of the site's scenarios:
//! names every route of the site that no scenario of the run asked, and fails where there is one
//! (`route_check.feature`), in place of `scripts/check-route-hits.mjs` for the TypeScript site.
//! It is given where the runs kept what they asked, folders of records or records, so that the
//! shards of a run in CI can be put together by naming each; by default the folder the runs keep
//! them in, `reports/route-hits`.
//!
//! The site's routes are its own, got by starting the site program built beside this one and
//! asking it for them (`--list-routes`). What is knowingly not asked is in
//! `scripts/routes-not-asked.txt`, each with its reason.
//!
//! Ends 0 where every route was asked or is excused, 1 where one was not or an excuse no longer
//! excuses anything, and 2 where there is no record of what was asked, or something could not be
//! read.

use std::path::PathBuf;
use std::process::ExitCode;

use croquetscores_web::route_check::{
    check_routes, excuses_written, requests_kept, routes_of_the_site,
};
use croquetscores_web::server::repository_root;

fn main() -> ExitCode {
    let root = repository_root();
    let given: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let places = if given.is_empty() {
        // Where the runs were told to put the reports, as they were.
        let reports = std::env::var_os("CUCUMBER_REPORTS_FOLDER")
            .map_or_else(|| root.join("reports"), |folder| root.join(folder));
        vec![reports.join("route-hits")]
    } else {
        given
    };

    let asked = match requests_kept(&places) {
        Ok(Some(asked)) => asked,
        Ok(None) => {
            eprintln!(
                "No record of requests was found in {}. Run the site's scenarios first, which \
                 keep one for each run.",
                places
                    .iter()
                    .map(|place| place.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            return ExitCode::from(2);
        }
        Err(failure) => {
            eprintln!("What was asked could not be read: {failure}");
            return ExitCode::from(2);
        }
    };

    // The site program cargo built beside this one.
    let site = std::env::current_exe().map(|this| this.with_file_name("croquetscores-site"));
    let routes = match site.and_then(|site| routes_of_the_site(&site, &root)) {
        Ok(routes) => routes,
        Err(failure) => {
            eprintln!("The site's routes could not be found: {failure}");
            return ExitCode::from(2);
        }
    };

    let excuses_file = root.join("scripts").join("routes-not-asked.txt");
    let excuses = match std::fs::read_to_string(&excuses_file) {
        Ok(written) => excuses_written(&written),
        Err(failure) => {
            eprintln!("{} could not be read: {failure}", excuses_file.display());
            return ExitCode::from(2);
        }
    };

    let checked = check_routes(&routes, &asked, &excuses);
    println!(
        "{} routes, {} asked by the run, {} knowingly not asked, {} not asked and not excused.",
        checked.routes,
        checked.asked,
        checked.excused.len(),
        checked.not_asked.len()
    );
    if !checked.not_asked.is_empty() {
        eprintln!(
            "\nNo scenario asked these routes. Write one, or say why not in \
             scripts/routes-not-asked.txt:"
        );
        for route in &checked.not_asked {
            eprintln!("  {route}");
        }
    }
    let stale: Vec<&String> = checked
        .excused_and_asked
        .iter()
        .chain(&checked.excused_and_no_route)
        .collect();
    if !stale.is_empty() {
        eprintln!(
            "\nThese are excused in scripts/routes-not-asked.txt and are asked, or are no route; \
             take them off:"
        );
        for route in stale {
            eprintln!("  {route}");
        }
    }
    if checked.passes() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
