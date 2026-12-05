//! Turning database access off for maintenance (maintenance.feature).
//!
//! While it is off nothing is asked of the database: not the page, not who is reading it, not
//! that the request was handled. So this is laid over the site beneath the stamping and the
//! placing of a request, and over everything that would ask, and the answer it gives is built from
//! the request alone. The one exception is an administrator's page for turning access on again,
//! where who is asking is looked up, and only there.
//!
//! It is the site being unavailable as it is when the database cannot be reached, said with what
//! is known: that it is for maintenance, and about how long. Nobody is emailed, since the
//! administrator turned it off. What answers the database not being reachable when access is on is
//! the answer to a failure's (`errors.ts`, being converted beside this), and not this.
//!
//! The TypeScript site does this with a Fastify hook as the request arrives; here it is a layer
//! over the router, which, like `security_headers.rs`, covers only the routes already on the
//! router when it is laid, so it is laid once the pages are on it, and outside what knows the
//! reader (reader.rs), which would otherwise ask the database before this could refuse.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_application::database_access::{DatabaseAccess, DatabaseAccessState};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::{Map, Value};

use crate::assets::{ASSETS_PATH, Assets};
use crate::escape::escape;
use crate::language::speaking_of;
use crate::layout::{Frame, Shell, render};
use crate::reader::Reader;
use crate::requested_at::RequestedAt;
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;

const A_MINUTE: u64 = 60 * 1000;
const A_SECOND: u64 = 1000;

/// The code a program is told the site is down for maintenance by, so that it can tell a stretch
/// somebody planned from an outage nobody did.
pub const DATABASE_MAINTENANCE: &str = "Database.Maintenance";

// The page where an administrator turns access on again, and what it asks of the site. They are
// let through while access is off, to an administrator and to nobody else, since otherwise the
// only way to turn access on would be the script on the machine the site runs on
// (databaseStatus.feature). Matched by the path, whatever comes after the question mark, as the
// TypeScript site's patterns match its address.
const STATUS_PAGE: &str = "/admin/administrator/database-status";
const STATUS_ROUTE: &str = "/api/site/database-access";

// Where a program is told to ask again once the estimate has passed: by then it is the
// administrator's to revise, and asking more often only adds load to a site that is down.
const ASK_AGAIN_AFTER_THE_ESTIMATE_SECONDS: u64 = 300;

// Files and not the database, so they are still served, which is what keeps the page the site's
// own.
const ADMINISTRATORS_ASSETS_PATH: &str = "/admin/assets/";

// The health check, which says the process is well and uses no database to say so: a balancer or
// a monitor told otherwise for the whole of the maintenance would take the site out of service for
// what was done on purpose. Matched whole, the question mark and what follows it included, as the
// TypeScript site matches it: a check asked with more is not the check the balancer was given.
const HEALTH_CHECK: &str = "/api/site/health";

/// What the site is refused with while database access is off, and what it lets by.
pub struct Maintenance {
    /// The switch, which is kept where it can be read without the database.
    pub access: Arc<dyn DatabaseAccess>,
    /// What says who the reader is, asked only on the page where an administrator turns access on
    /// again, and on what that page asks of the site. Whether the reader is an administrator is
    /// the database's to say, since that is where sessions are kept, so a reader it cannot say
    /// for is not one: the failure is the database not being there, and the script is what an
    /// administrator has then.
    pub administrators: Arc<dyn Reader>,
    /// What else is served whatever the state of access, by the start of its address: the test
    /// control, where a site has one, since a scenario that turned access off must be able to say
    /// it is on again and to reset what it did.
    pub also_served: Vec<String>,
    /// The site's files, which the page is drawn with.
    pub assets: Arc<Assets>,
    /// Who administers the site, which the page's footer offers a bug to be reported to.
    pub administrator_email_address: String,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
}

impl std::fmt::Debug for Maintenance {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Maintenance")
            .field("also_served", &self.also_served)
            .finish_non_exhaustive()
    }
}

/// The router given, with every request it answers refused while database access is off, but for
/// the site's files, the health check, whatever `maintenance` says is also served, and an
/// administrator turning access on again. A route, a fallback or a router merged or nested after
/// this is not covered, so it is called once the pages are on the router.
pub fn refuse_while_database_access_is_off<S>(
    router: Router<S>,
    maintenance: Maintenance,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let maintenance = Arc::new(maintenance);
    router.layer(from_fn(move |request: Request, next: Next| {
        let maintenance = Arc::clone(&maintenance);
        async move { refused_while_off(&maintenance, request, next).await }
    }))
}

async fn refused_while_off(maintenance: &Maintenance, request: Request, next: Next) -> Response {
    let address = request.uri().path_and_query().map_or_else(
        || request.uri().path().to_owned(),
        |all| all.as_str().to_owned(),
    );
    let served_whatever = [ASSETS_PATH, ADMINISTRATORS_ASSETS_PATH]
        .into_iter()
        .chain(maintenance.also_served.iter().map(String::as_str))
        .any(|start| address.starts_with(start));
    if served_whatever || address == HEALTH_CHECK {
        return next.run(request).await;
    }
    let DatabaseAccessState::Off {
        expected_back_at,
        words,
        ..
    } = maintenance.access.current().await
    else {
        return next.run(request).await;
    };
    if !lets_an_administrator_through(request.uri().path()) {
        return refused(maintenance, &request, &address, expected_back_at, words);
    }
    let (parts, body) = request.into_parts();
    let mut said_back = HeaderMap::new();
    let administrator = matches!(
        maintenance.administrators.reader_of(&parts, &mut said_back).await,
        Ok(Some(reader)) if reader.is_administrator
    );
    let request = Request::from_parts(parts, body);
    if administrator {
        // What the way of telling said back is left to be said again beneath, by what knows the
        // reader for the page itself, which asks it again.
        return next.run(request).await;
    }
    // Sent with the refusal, as the TypeScript site's hook sends what the reader's way of telling
    // set on the reply, such as a session cookie it cleared.
    let mut response = refused(maintenance, &request, &address, expected_back_at, words);
    let headers = response.headers_mut();
    let mut name = None;
    for (named, value) in said_back {
        // A name is given only with the first of its values, and the rest are under it.
        if named.is_some() {
            name = named;
        }
        if let Some(name) = &name {
            headers.append(name.clone(), value);
        }
    }
    response
}

fn lets_an_administrator_through(path: &str) -> bool {
    path == STATUS_PAGE
        || path.strip_prefix(STATUS_PAGE) == Some("/")
        || path == STATUS_ROUTE
        || path
            .strip_prefix(STATUS_ROUTE)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// How the site says it is back, from the estimate and the moment it is now: the minutes and the
/// seconds left, or nothing once the estimate has passed.
fn return_said(expected_back_at: ReadOnlyDate, now: ReadOnlyDate) -> Option<(u64, u64)> {
    let left = u64::try_from(expected_back_at.to_millis() - now.to_millis())
        .ok()
        .filter(|left| *left > 0)?;
    // Rounded up, so that a reader is never told "0 minutes" while the site is still down.
    Some((left.div_ceil(A_MINUTE), left.div_ceil(A_SECOND)))
}

fn refused(
    maintenance: &Maintenance,
    request: &Request,
    address: &str,
    expected_back_at: ReadOnlyDate,
    words: Option<String>,
) -> Response {
    let now = request
        .extensions()
        .get::<RequestedAt>()
        .copied()
        .expect("The request has not been stamped with the moment it arrived.")
        .moment();
    let back = return_said(expected_back_at, now);
    let seconds = back.map_or(ASK_AGAIN_AFTER_THE_ESTIMATE_SECONDS, |(_, seconds)| seconds);

    let mut response = if address.starts_with("/api/") {
        said_to_a_program(back, words)
    } else {
        said_to_a_reader(maintenance, request, address, back, words)
    };
    response
        .headers_mut()
        .insert(RETRY_AFTER, HeaderValue::from(seconds));
    response
}

fn said_to_a_program(back: Option<(u64, u64)>, words: Option<String>) -> Response {
    let mut answer = Map::new();
    answer.insert("error".to_owned(), Value::from(DATABASE_MAINTENANCE));
    if let Some((minutes, _)) = back {
        answer.insert("minutes".to_owned(), Value::from(minutes));
    }
    if let Some(words) = words {
        answer.insert("words".to_owned(), Value::from(words));
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        Value::Object(answer).to_string(),
    )
        .into_response()
}

fn said_to_a_reader(
    maintenance: &Maintenance,
    request: &Request,
    address: &str,
    back: Option<(u64, u64)>,
    words: Option<String>,
) -> Response {
    let extensions = request.extensions();
    let speaking = speaking_of(extensions);
    let nothing = HashMap::new();
    let heading = speaking.say("errors.unavailable", &nothing);
    let detail = match back {
        None => speaking.say("errors.maintenanceLonger", &nothing),
        Some((1, _)) => speaking.say("errors.maintenanceMinute", &nothing),
        Some((minutes, _)) => {
            let minutes = minutes.to_string();
            speaking.say(
                "errors.maintenanceMinutes",
                &HashMap::from([("minutes", minutes.as_str())]),
            )
        }
    };
    let said = words.unwrap_or_else(|| speaking.say("errors.maintenance", &nothing));
    let site_name = site_name_of(extensions);
    let home = speaking.say("errors.backHome", &HashMap::from([("siteName", site_name)]));
    let body = format!(
        r#"          <h1>{}</h1>
          <p>{}</p>
          <p>{}</p>
          <p><a href="/">{}</a></p>"#,
        escape(&heading),
        escape(&said),
        escape(&detail),
        escape(&home),
    );
    let page = render(
        &maintenance.assets,
        &Shell {
            title: &heading,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: None,
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            // Who is reading is the database's to say, and it is not being asked: neither signed
            // out nor told who they are.
            signed_in: false,
            has_password: false,
            reader_known: false,
            speaking,
            site_name,
            try_website: website_of(extensions).is_try(),
            path: address,
            frame: Frame::Panel,
            body: &body,
            without_scripting: None,
            administrator_email_address: &maintenance.administrator_email_address,
            version: maintenance.version,
        },
    );
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        page,
    )
        .into_response()
}
