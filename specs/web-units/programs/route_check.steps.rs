//! The steps of `route_check.feature`, carried out against
//! `src/crates/web/src/programs/route_check.rs`, with what a run asked kept as a run keeps it, in a
//! folder of the scenario's own, and the site's own routes asked of the site program cargo built.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use crate::scenario_folders;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use croquetscores_web::programs::route_check::{
    Checked, Route, check_routes, requests_kept, routes_of_the_site,
};
use cucumber::{World, given, then, when};
use scenario_folders::an_empty_folder_of_its_own;

/// What came of checking the routes.
#[derive(Debug)]
enum Outcome {
    /// What the check found.
    Checked(Checked),
    /// The check had no record of what was asked to go by.
    NoRecord,
}

/// The site's routes and what a run asked of them, as a scenario sets them, and what the check
/// found.
#[derive(Debug, World)]
#[world(init = Self::new)]
struct Routes {
    folder: PathBuf,
    registered: Vec<Route>,
    asked: Vec<(String, String)>,
    /// Whether the run kept no record at all, rather than a record of the requests above.
    no_record: bool,
    excused: BTreeMap<String, String>,
    checked: Option<Outcome>,
    listed: Vec<Route>,
}

impl Routes {
    fn new() -> Self {
        Self {
            folder: an_empty_folder_of_its_own("route-check"),
            registered: Vec::new(),
            asked: Vec::new(),
            no_record: false,
            excused: BTreeMap::new(),
            checked: None,
            listed: Vec::new(),
        }
    }

    /// What the check found.
    ///
    /// # Panics
    ///
    /// Where the routes were not checked, or the check had no record to go by.
    fn checked(&self) -> &Checked {
        match self.checked.as_ref().expect("The routes were not checked.") {
            Outcome::Checked(checked) => checked,
            Outcome::NoRecord => panic!("The check had no record of what was asked."),
        }
    }
}

/// The route written as "GET /players".
///
/// # Panics
///
/// Where what is written is not a route.
fn route(written: &str) -> Route {
    Route::read(written).unwrap_or_else(|| panic!("{written:?} is not a route."))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the site has the route {string}")]
fn the_site_has_the_route(world: &mut Routes, written: String) {
    world.registered.push(route(&written));
}

/// Keeps a request the run asked, written as a method and an address.
///
/// # Panics
///
/// Where it is not written so.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the run asked {string}")]
fn the_run_asked(world: &mut Routes, written: String) {
    let (method, address) = written
        .split_once(' ')
        .unwrap_or_else(|| panic!("{written:?} is not a request."));
    world.asked.push((method.to_owned(), address.to_owned()));
}

#[given(expr = "the run kept no record of what it asked")]
fn the_run_kept_no_record(world: &mut Routes) {
    world.no_record = true;
}

#[given(expr = "{string} is excused because {string}")]
fn is_excused_because(world: &mut Routes, name: String, why: String) {
    world.excused.insert(name, why);
}

/// Checks the routes with what the run asked kept as a run keeps it, and read back as the check
/// reads it.
///
/// # Panics
///
/// Where the record cannot be written or read.
#[when(expr = "the routes are checked")]
fn the_routes_are_checked(world: &mut Routes) {
    let records = world.folder.join("route-hits");
    fs::create_dir_all(&records).expect("the folder of records");
    if !world.no_record {
        let kept: Vec<[&str; 2]> = world
            .asked
            .iter()
            .map(|(method, address)| [method.as_str(), address.as_str()])
            .collect();
        fs::write(
            records.join("run.json"),
            serde_json::to_string(&kept).expect("the record written as JSON"),
        )
        .expect("the record");
    }
    let asked = requests_kept(&[records]).expect("the record can be read");
    world.checked = Some(match asked {
        Some(asked) => Outcome::Checked(check_routes(&world.registered, &asked, &world.excused)),
        None => Outcome::NoRecord,
    });
}

/// Asks the site program for its routes.
///
/// # Panics
///
/// Where the site cannot be started or lists none.
#[when(expr = "the site's routes are listed")]
fn the_sites_routes_are_listed(world: &mut Routes) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    world.listed = routes_of_the_site(Path::new(env!("CARGO_BIN_EXE_croquetscores-site")), &root)
        .expect("the site lists its routes");
}

#[then(expr = "the check passes")]
fn the_check_passes(world: &mut Routes) {
    let checked = world.checked();
    assert!(checked.passes(), "{checked:#?}");
}

#[then(expr = "the check fails")]
fn the_check_fails(world: &mut Routes) {
    let checked = world.checked();
    assert!(!checked.passes(), "{checked:#?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the check names {string} as not asked")]
fn the_check_names_as_not_asked(world: &mut Routes, name: String) {
    let checked = world.checked();
    assert!(checked.not_asked.contains(&name), "{checked:#?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the check does not name {string} as not asked")]
fn the_check_does_not_name_as_not_asked(world: &mut Routes, name: String) {
    let checked = world.checked();
    assert!(!checked.not_asked.contains(&name), "{checked:#?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the check names {string} as excused and asked")]
fn the_check_names_as_excused_and_asked(world: &mut Routes, name: String) {
    let checked = world.checked();
    assert!(checked.excused_and_asked.contains(&name), "{checked:#?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the check names {string} as excused and no route")]
fn the_check_names_as_excused_and_no_route(world: &mut Routes, name: String) {
    let checked = world.checked();
    assert!(checked.excused_and_no_route.contains(&name), "{checked:#?}");
}

#[then(expr = "the check fails for want of a record")]
fn the_check_fails_for_want_of_a_record(world: &mut Routes) {
    let checked = world
        .checked
        .as_ref()
        .expect("The routes were not checked.");
    assert!(matches!(checked, Outcome::NoRecord), "{checked:#?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is among them")]
fn is_among_them(world: &mut Routes, written: String) {
    let wanted = route(&written);
    assert!(world.listed.contains(&wanted), "{:#?}", world.listed);
}

/// What the runner carries out of these steps: `route_check.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/programs/route_check.feature",
        |features, filter| {
            // Run to the end and say what happened, and fail when a step has no definition, since a
            // scenario that quietly did nothing would read as one that passed. Each scenario's
            // folder is taken away once it has run.
            let writer = futures::executor::block_on(
                Routes::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(world) = world {
                                let _ = fs::remove_dir_all(&world.folder);
                            }
                        })
                    })
                    .filter_run(features, filter),
            );
            !cucumber::writer::Stats::execution_has_failed(&writer)
        },
    )
}
