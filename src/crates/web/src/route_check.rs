//! Which of the site's routes no scenario asked (`route_check.feature`), in place of
//! `scripts/check-route-hits.mjs` for the TypeScript site. Given what a run of the scenarios asked
//! the site, as the runs keep it in `reports/route-hits` (`specs/rust/web/support/route_hits.rs`
//! and `specs/web/support/routeHits.ts`), it names every route of the site no request reached, so
//! that a route added without a scenario is found by the pull request that adds it.
//!
//! A route that was asked is not a route that was asserted: a page loaded on the way to another
//! counts. What this finds is the route that no scenario so much as reached, which is the one
//! nobody was looking at.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use axum::Router;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// What a route that answers every method is named with in place of a method.
pub const ANY: &str = "ANY";

/// Where the scenarios' own control is, which the site has only where it is given a token, and
/// no deployment is.
const TEST_CONTROL: &str = "/__test";

/// What the site is asked, to list its routes rather than serve them.
pub const LIST_ROUTES: &str = "--list-routes";

/// A route of the site: a method, or [`ANY`], and an address as the site registers it, with
/// `{name}` for a part that varies and `{*name}` for the rest of an address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Route {
    /// The method it answers, or [`ANY`].
    pub method: String,
    /// Its address as the site registers it.
    pub path: String,
}

impl fmt::Display for Route {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.method, self.path)
    }
}

impl Route {
    /// The route written as "GET /players/{slug}", which is how it is written out and excused;
    /// nothing where what is written is not a route, as a line the site logs is not.
    #[must_use]
    pub fn read(written: &str) -> Option<Self> {
        let (method, path) = written.trim().split_once(' ')?;
        let is_method = !method.is_empty()
            && method
                .chars()
                .all(|character| character.is_ascii_uppercase());
        if !is_method || !path.starts_with('/') || path.contains(' ') {
            return None;
        }
        Some(Self {
            method: method.to_owned(),
            path: path.to_owned(),
        })
    }
}

/// Every route of `router`.
///
/// axum has no way to be asked its routes, and its router says them only where it is written out
/// for debugging: each route by a number, with the methods it answers as the `Allow` header it
/// would send, and each address by the same number. That is read here. It is not a promise axum
/// makes, so a version of axum that writes it otherwise would have the site list no routes, which
/// `route_check.feature` asks of the site's own and so fails there, rather than passing a check
/// that found nothing to check. axum is held at one version by Cargo.lock.
///
/// # Errors
///
/// Where the methods of a route are written in a way not read here, as a version of axum that
/// wrote them otherwise for some routes would have them: the check would otherwise be given a
/// list short of those routes, and pass more easily for it.
pub fn routes_of<S>(router: &Router<S>) -> Result<Vec<Route>, String> {
    routes_written(&format!("{router:?}"))
}

/// The routes of a router as it is written out for debugging.
fn routes_written(written: &str) -> Result<Vec<Route>, String> {
    // The router's own routes are written before its fallback, which has routes of its own that
    // are not addresses anybody asks for.
    let own = written.split("fallback_router").next().unwrap_or_default();
    let mut methods: HashMap<&str, Vec<String>> = HashMap::new();
    let mut paths: Vec<(&str, &str)> = Vec::new();
    for piece in own.split("RouteId(").skip(1) {
        let Some((id, rest)) = piece.split_once(')') else {
            continue;
        };
        let Some(rest) = rest.strip_prefix(": ") else {
            continue;
        };
        if let Some(path) = rest.strip_prefix('"') {
            if let Some((path, _)) = path.split_once('"') {
                paths.push((id, path));
            }
        } else if rest.starts_with("MethodRouter(") {
            let allowed = methods_allowed(rest).ok_or_else(|| {
                format!("The methods of route {id} could not be read: {rest:.200}")
            })?;
            methods.insert(id, allowed);
        } else {
            // A service rather than handlers by method, which is handed every method.
            methods.insert(id, vec![ANY.to_owned()]);
        }
    }
    let mut routes: Vec<Route> = paths
        .into_iter()
        .flat_map(|(id, path)| {
            methods
                .get(id)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(move |method| Route {
                    method,
                    path: path.to_owned(),
                })
        })
        .collect();
    routes.sort();
    routes.dedup();
    Ok(routes)
}

/// The methods a route answers, from the `Allow` header it is written with: the methods named,
/// less HEAD where GET is one, since axum answers the head of every page it answers, and a request
/// for the head counts for the page. A route that answers every method, by `any` or by a fallback
/// alone, sends no such header. Nothing where the header is written in a way not read here.
fn methods_allowed(written: &str) -> Option<Vec<String>> {
    let (_, allowed) = written.split_once("allow_header: ")?;
    if allowed.starts_with("Skip") || allowed.starts_with("None") {
        return Some(vec![ANY.to_owned()]);
    }
    let (listed, _) = allowed.strip_prefix("Bytes(b\"")?.split_once('"')?;
    let named: Vec<&str> = listed.split(',').filter(|name| !name.is_empty()).collect();
    Some(
        named
            .iter()
            .filter(|name| !(**name == "HEAD" && named.contains(&"GET")))
            .map(|name| (*name).to_owned())
            .collect(),
    )
}

/// What the check found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// How many routes the site has, less the scenarios' own control.
    pub routes: usize,
    /// How many of them were asked.
    pub asked: usize,
    /// Routes nobody asked and nothing excuses.
    pub not_asked: Vec<String>,
    /// Routes nobody asked that are excused.
    pub excused: Vec<String>,
    /// Routes excused that were asked after all.
    pub excused_and_asked: Vec<String>,
    /// Routes excused that are no route of the site.
    pub excused_and_no_route: Vec<String>,
}

impl Checked {
    /// Whether nothing was found that needs a scenario or an excuse taken off.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.not_asked.is_empty()
            && self.excused_and_asked.is_empty()
            && self.excused_and_no_route.is_empty()
    }
}

/// Which of `routes` none of `asked`, each a method and an address, reached, with `excused` the
/// routes knowingly not asked, each by its name, as "GET /players".
///
/// Each request counts for the route the site would have chosen for it, as axum's router chooses
/// one: an address written out before one with a part that varies, and the address before the
/// method, so that a request by a method the address does not answer counts for nothing.
#[must_use]
pub fn check_routes(
    routes: &[Route],
    asked: &[(String, String)],
    excused: &BTreeMap<String, String>,
) -> Checked {
    let ours: Vec<&Route> = routes
        .iter()
        .filter(|route| !route.path.starts_with(TEST_CONTROL))
        .collect();
    let mut by_path: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for route in &ours {
        by_path
            .entry(route.path.as_str())
            .or_default()
            .push(route.method.as_str());
    }
    let mut chooser = matchit::Router::new();
    for (path, methods) in &by_path {
        // An address the router cannot hold is one axum could not have held either, and so is
        // not one the site has.
        let _ = chooser.insert(*path, (*path, methods.clone()));
    }

    let mut reached: BTreeSet<String> = BTreeSet::new();
    for (method, address) in asked {
        let path = address.split('?').next().unwrap_or_default();
        let Ok(found) = chooser.at(path) else {
            continue;
        };
        let (pattern, methods) = found.value;
        let chosen = [
            method.as_str(),
            if method == "HEAD" { "GET" } else { "" },
            ANY,
        ]
        .into_iter()
        .find(|wanted| !wanted.is_empty() && methods.contains(wanted));
        if let Some(chosen) = chosen {
            reached.insert(format!("{chosen} {pattern}"));
        }
    }

    let every: BTreeSet<String> = ours.iter().map(ToString::to_string).collect();
    let not_reached: Vec<&String> = every
        .iter()
        .filter(|name| !reached.contains(*name))
        .collect();
    Checked {
        routes: every.len(),
        asked: every.len() - not_reached.len(),
        not_asked: not_reached
            .iter()
            .filter(|name| !excused.contains_key(**name))
            .map(|name| (*name).clone())
            .collect(),
        excused: not_reached
            .iter()
            .filter(|name| excused.contains_key(**name))
            .map(|name| (*name).clone())
            .collect(),
        excused_and_asked: excused
            .keys()
            .filter(|name| reached.contains(*name))
            .cloned()
            .collect(),
        excused_and_no_route: excused
            .keys()
            .filter(|name| !every.contains(*name))
            .cloned()
            .collect(),
    }
}

/// The routes knowingly not asked, each by its name, with why, as the file of them is written: a
/// route to a line, "GET /players -- why", and lines that are empty or begin with # passed over.
#[must_use]
pub fn excuses_written(written: &str) -> BTreeMap<String, String> {
    written
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (route, why) = line.split_once(" -- ").unwrap_or((line, ""));
            (route.trim().to_owned(), why.trim().to_owned())
        })
        .collect()
}

/// Every request a run kept a record of in `places`, each a folder of records or a record, as a
/// method and an address; nothing where there is no record at all.
///
/// # Errors
///
/// Where a record, or a folder of them, cannot be read, or a record is not a list of requests.
pub fn requests_kept(places: &[PathBuf]) -> io::Result<Option<Vec<(String, String)>>> {
    let mut records = Vec::new();
    for place in places {
        if place.is_dir() {
            records_beneath(place, &mut records)?;
        } else if place.is_file() {
            records.push(place.clone());
        }
    }
    if records.is_empty() {
        return Ok(None);
    }
    let mut requests = Vec::new();
    for record in records {
        let read: Vec<(String, String)> =
            serde_json::from_slice(&fs::read(&record)?).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {error}", record.display()),
                )
            })?;
        requests.extend(read);
    }
    Ok(Some(requests))
}

fn records_beneath(folder: &Path, records: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            records_beneath(&path, records)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            records.push(path);
        }
    }
    Ok(())
}

/// The routes of the site the program `site` serves, as it lists them when it is asked to.
///
/// It is given what it needs to be put together and no more: a database nobody can reach, since a
/// site asked for its routes asks nothing of it, and keys of its own. Google and reCAPTCHA are
/// given, so that the routes they add are there to be checked, and the test control is not, since
/// no deployment has it.
///
/// # Errors
///
/// Where the site cannot be started, or does not list its routes.
pub fn routes_of_the_site(site: &Path, root: &Path) -> io::Result<Vec<Route>> {
    let key = || {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
        // As a key of the site's is written, and as the TypeScript check made them.
        Ok::<_, io::Error>(STANDARD.encode(bytes))
    };
    let listed = Command::new(site)
        .arg(LIST_ROUTES)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("DATABASE_URL", "postgres://nobody@127.0.0.1:1/routes")
        .env("LOG_LEVEL", "fatal")
        .env("SESSION_COOKIE_SECRET", key()?)
        .env("TOKEN_SIGNING_KEY", key()?)
        .env("ACCOUNT_ENCRYPTION_KEY", key()?)
        .env("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", key()?)
        .env("ADMINISTRATOR_EMAIL_ADDRESS", "administrator@example.com")
        .env("ADMINISTRATOR_EMAIL_FROM_NAME", "The administrator")
        .env(
            "DATABASE_ACCESS_FILE",
            root.join("reports").join(".route-check-database-access"),
        )
        .env("GOOGLE_CLIENT_ID", "x")
        .env("GOOGLE_CLIENT_SECRET", "x")
        .env("RECAPTCHA_SITE_KEY", "x")
        .env("RECAPTCHA_SECRET_KEY", "x")
        .output()?;
    if !listed.status.success() {
        return Err(io::Error::other(format!(
            "The site did not list its routes: {}",
            String::from_utf8_lossy(&listed.stderr)
        )));
    }
    let routes: Vec<Route> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(Route::read)
        .collect();
    if routes.is_empty() {
        return Err(io::Error::other("The site listed no routes."));
    }
    Ok(routes)
}
