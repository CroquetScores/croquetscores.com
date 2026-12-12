//! Errors map in one place (errors.feature), so that no route decides for itself what a failure
//! looks like to a caller.
//!
//! A route that fails answers with the failure and nothing else ([`Failed`]), and one that finds
//! nothing at its address with [`not_there`]: each a bare status, carrying among the answer's
//! extensions what went wrong, for the layer here to turn into what the caller is shown. Fastify
//! hands a thrown error to the one handler registered for it; a route here answers rather than
//! throws, so the mapping is a layer laid outside the routes, which sees every answer and says
//! the ones that carry a failure. A failure a layer meets is answered the same way, as the reader's
//! is (`ReaderNotFound`, reader.rs).
//!
//! It is laid outside what decides the reader's language and theme, who they are and which
//! website they asked, since an error page is a page of the site like any other and is drawn with
//! all of them. Each of those keeps what it decided on the answer as well as the request, which is
//! what this reads them from: the request has gone by the time the answer comes back.
//!
//! What `apiError.ts` holds, the one shape of the public API's errors, is here too, as
//! [`api_error`]: the API's routes and this both say it, and neither stands on the other.

use std::collections::HashMap;
use std::fmt;
use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, RETRY_AFTER, VARY};
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderValue, Method, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_application::broken_rule::BrokenRule;
use croquetscores_application::database_busy::{DATABASE_BUSY, PoolStanding};
use croquetscores_application::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_application::failure::Failure;
use croquetscores_application::server_log::Severity;
use croquetscores_application::validation_behaviour::broken_by;
use croquetscores_domain::refused::Refused;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::assets::Assets;
use crate::database_outage::{DatabaseOutage, Log};
use crate::escape::escape;
use crate::language::speaking_of;
use crate::layout::{Frame, Shell, render};
use crate::reader::{ReaderNotFound, has_password, reader_known, signed_in};
use crate::request_log::RequestId;
use crate::requested_at::RequestedAt;
use crate::site::{Placed, site_name_of, website_of};
use crate::theme::theme_of;

/// The body of an error of the public API, in its one shape: the code, which is the contract, the
/// message, for whoever reads it, and the field of the request that was wrong, where one was.
#[must_use]
pub fn api_error(code: &str, message: &str, field: Option<&str>) -> Value {
    let mut body = json!({ "code": code, "message": message });
    if let Some(field) = field {
        body["field"] = Value::from(field);
    }
    body
}

/// What a route answers with when what it was asked failed: the failure, for the mapping to say.
/// Its status is the one the failure chose ([`WithStatus`]), or the server's own failure.
#[derive(Debug)]
pub struct Failed(pub Failure);

impl From<Failure> for Failed {
    fn from(failure: Failure) -> Self {
        Self(failure)
    }
}

// What an answer carries for the mapping: the failure that has to be said. Shared, since an
// extension has to be cloneable and a failure is not.
#[derive(Clone)]
struct Unanswered(Arc<Failure>);

// What an answer carries for the mapping where there was nothing at the address asked.
#[derive(Clone, Copy)]
struct NothingThere;

impl IntoResponse for Failed {
    fn into_response(self) -> Response {
        // The status alone, so that a router the mapping is not laid over still answers with what
        // the failure was; and nothing of what went wrong, which is not for the caller.
        let status = self
            .0
            .downcast_ref::<WithStatus>()
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |chosen| chosen.status);
        let mut response = status.into_response();
        response
            .extensions_mut()
            .insert(Unanswered(Arc::new(self.0)));
        response
    }
}

/// What a route, or the site, answers with where there is nothing at the address asked: the
/// status alone, for the mapping to say.
#[must_use]
pub fn not_there() -> Response {
    let mut response = StatusCode::NOT_FOUND.into_response();
    response.extensions_mut().insert(NothingThere);
    response
}

/// The routes given, with an address holding a null character answered as not there before any
/// of them is asked (errors.feature). The database refuses any text holding one, so a route that
/// looked such an address up would fail as the server failing, and no page of the site has one in
/// its address. Said once here so that no route has to remember to, and its query is held to the
/// same, since a route that searches hands what it was asked to the database in the same way.
///
/// The escape is looked for rather than the character, as the TypeScript site does, since an
/// address can carry the character only escaped. It is laid on the routes and their fallback,
/// beneath what places the request on a website, since the page that says nothing is there is
/// drawn with that.
///
/// It is over the limits some routes carry, the site's files' and the API's daily allowance among
/// them, so such an address is not counted against them, where the TypeScript site counts it
/// before its hook refuses it. That is left so on purpose: a limit is there to spare what a route
/// does, and an address refused here reaches no route, no file and no database, so there is
/// nothing for one to spare. Laying this beneath each limit instead would mean laying it on every
/// route that has one, which a route added later could forget.
pub fn not_there_with_null_characters<S>(routes: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    routes.layer(from_fn(|request: Request, next: Next| async move {
        let holds_one = request
            .uri()
            .path_and_query()
            .is_some_and(|address| address.as_str().contains("%00"));
        if holds_one {
            not_there()
        } else {
            next.run(request).await
        }
    }))
}

/// A failure whose status was chosen by whatever failed, which knew what it was, with a message
/// written to be read by a program. The API passes both on.
#[derive(Debug)]
pub struct WithStatus {
    status: StatusCode,
    code: Option<&'static str>,
    reason: Option<&'static str>,
    message: String,
    logged_as_information: bool,
}

impl WithStatus {
    /// A failure answered with `status`, saying `message`.
    #[must_use]
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            code: None,
            reason: None,
            message: message.into(),
            logged_as_information: false,
        }
    }

    /// The same, with a code for the API to name it by.
    #[must_use]
    pub fn coded(mut self, code: &'static str) -> Self {
        self.code = Some(code);
        self
    }

    /// The same, with why it failed, by code, for the log alone: what the caller is sent says
    /// nothing of it. For a failure the caller is told the same about whatever its reason, as a
    /// way back from Google is, where whoever reads the log needs to tell the reasons apart.
    #[must_use]
    pub fn because(mut self, reason: &'static str) -> Self {
        self.reason = Some(reason);
        self
    }

    /// The same, logged as information and not as a warning: for a route that knows the failure
    /// is usually a program scanning the site and nothing to look at, as Google's way back with
    /// no cookie is. The marker `loggedAsInformation` is in the TypeScript site.
    #[must_use]
    pub fn logged_as_information(mut self) -> Self {
        self.logged_as_information = true;
        self
    }
}

impl fmt::Display for WithStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for WithStatus {}

/// The request the site failed on, as the administrator is told of it.
#[derive(Debug, Clone, Copy)]
pub struct FailedRequest<'a> {
    /// How it asked.
    pub method: &'a Method,
    /// The address it asked, without its query, which may hold what a reader typed.
    pub path: &'a str,
    /// The moment it arrived ([`RequestedAt`]) and the website it was served as ([`Placed`]),
    /// where each is known.
    pub extensions: &'a Extensions,
}

/// What tells the administrator of a request the site failed on. Its telling is the error
/// report's own (`errorReport.feature`); what the mapping asks of it is only this.
pub trait ErrorReport: Send + Sync + 'static {
    /// Tells the administrator that the site failed on `failed`, under `reference`, logging to
    /// `log` whatever goes wrong. Does not wait, so that a slow mail provider cannot hold up the
    /// answer the reader is owed.
    fn tell(&self, failed: &FailedRequest<'_>, reference: &str, log: Arc<dyn Log>);
}

/// Where the web tier writes what it says of the requests it answers: the server's logger, which
/// writes a line for each ([`ServerLogger`]), unless a scenario keeps them.
pub trait Logger: Send + Sync + 'static {
    /// Writes `message` at `severity`, with `details` for whoever reads the log to look into it by.
    fn write(&self, severity: Severity, message: &str, details: Value);
}

/// The server's logger, which is `tracing`, and which writes each line as the TypeScript site's
/// writes one (`log_lines.rs`). The details are carried whole under `details`, since a field of
/// a line is named when it is written, and what a failure carries is known only when it fails.
///
/// The failure's code and the reason it was refused for, where it has them, are written as fields
/// of the line's own as well, under `err`, as the TypeScript site's logger writes an error's own
/// properties, so that a line can be found by them (google.feature) without the details being read.
#[derive(Debug, Clone, Copy, Default)]
pub struct ServerLogger;

impl Logger for ServerLogger {
    fn write(&self, severity: Severity, message: &str, details: Value) {
        let named = |name: &str| {
            details
                .get("err")
                .and_then(|err| err.get(name))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let (code, reason) = (named("code"), named("reason"));
        let (code, reason) = (code.as_deref(), reason.as_deref());
        let details = details.to_string();
        match severity {
            Severity::Trace => {
                tracing::trace!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Debug => {
                tracing::debug!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Info => {
                tracing::info!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            Severity::Warn => {
                tracing::warn!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
            // `tracing` has nothing above Error.
            Severity::Error | Severity::Fatal => {
                tracing::error!(details = %details, err.code = code, err.reason = reason, "{message}");
            }
        }
    }
}

/// The log of one request: every line says which request it was about, as Fastify's logger of a
/// request does, so that what one request logged can be found among the rest.
///
/// Its `Debug` writes out the request it names, and leaves out the logger, which has nothing to
/// show.
#[derive(Clone)]
pub struct RequestLog {
    logger: Arc<dyn Logger>,
    request: String,
}

impl fmt::Debug for RequestLog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequestLog")
            .field("request", &self.request)
            .finish_non_exhaustive()
    }
}

impl RequestLog {
    fn write(&self, severity: Severity, message: &str, mut details: Map<String, Value>) {
        details.insert("reqId".to_owned(), Value::from(self.request.as_str()));
        self.logger.write(severity, message, Value::Object(details));
    }
}

impl Log for RequestLog {
    fn error(&self, failure: &Failure, message: &str) {
        self.write(
            Severity::Error,
            message,
            details([("err", written(failure))]),
        );
    }
}

fn details<const N: usize>(fields: [(&str, Value); N]) -> Map<String, Value> {
    fields
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

// A failure as the log writes it: what it says, and what each failure that caused it says, since
// a refusal's message alone seldom says what the driver beneath it failed with.
fn written(failure: &Failure) -> Value {
    let mut causes = Vec::new();
    let mut cause = failure.source();
    while let Some(each) = cause {
        causes.push(Value::from(each.to_string()));
        cause = each.source();
    }
    json!({ "message": failure.to_string(), "causes": causes })
}

/// What the mapping draws a failure with and tells of it.
///
/// Its `Debug` writes out the version, and leaves out the administrator's address, which is a
/// person's, and what it draws and tells with.
pub struct ErrorMapping {
    /// The site's files, which an error page names its stylesheet from.
    pub assets: Arc<Assets>,
    /// What tells the administrator the database cannot be reached.
    pub database_outage: Arc<DatabaseOutage>,
    /// What tells the administrator of a failure of the server's own.
    pub error_report: Arc<dyn ErrorReport>,
    /// Who administers the site: whom a reader is offered a message to, and whom the shell's
    /// footer reports a bug to.
    pub administrator: String,
    /// Which version of the website this is, where it is known, for the shell's footer.
    pub version: Option<u64>,
    /// Where what is logged is written.
    pub logger: Arc<dyn Logger>,
}

impl fmt::Debug for ErrorMapping {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ErrorMapping")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

struct Mapping {
    given: ErrorMapping,
    // How many requests not named as they arrived have been answered, which such a request's log
    // names it by.
    requests: AtomicU64,
}

/// The router given, with every failure it answers with said as errors.feature says: a refusal as
/// the caller's mistake, the database unavailable as that, a route that is not there as not
/// found, and anything else as the server's own failure, with a reference to find it by.
///
/// It reads what the layers beneath it decided of the request, so it is laid over the reader, the
/// language, the theme and the placing on a website; and over the routes and the fallback, which
/// a layer covers only once they are on the router. The moment a request arrived is read from the
/// request, so it is laid under the stamping.
pub fn map_errors<S>(router: Router<S>, mapping: ErrorMapping) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let mapping = Arc::new(Mapping {
        given: mapping,
        requests: AtomicU64::new(0),
    });
    router.layer(from_fn(move |request: Request, next: Next| {
        let mapping = Arc::clone(&mapping);
        async move { mapping.mapped(request, next).await }
    }))
}

// What the mapping needs of the request once it has gone on: how it asked, the address it asked,
// and the moment it arrived.
struct Asked {
    method: Method,
    // The path, and the query where there was one, as Fastify's `request.url` is.
    url: String,
    path: String,
    requested_at: Option<RequestedAt>,
}

impl Asked {
    // The API answers JSON and the public pages answer HTML, including when they fail. A browser
    // should not be handed a JSON body for a page it asked for.
    fn wants_json(&self) -> bool {
        self.path.starts_with("/api/")
    }

    // The public API's errors have one shape, whatever failed, where the website's own interface
    // keeps the one it has. Said in one place so that no failure is shaped by the route that
    // happened to meet it.
    fn public_api(&self) -> bool {
        self.path == "/api/v1" || self.path.starts_with("/api/v1/")
    }
}

// A failure as it is said to a program: its code, its message, and the field it is about.
struct Said<'a> {
    code: &'a str,
    message: &'a str,
    field: Option<&'a str>,
}

// How long a program is told to wait before asking again. A guess at how long it takes a database
// to come back from a restart, said in seconds as Retry-After wants it; nothing waits on it being
// right.
const RETRY_AFTER_SECONDS: &str = "30";

const UNAVAILABLE: &str = "The site cannot answer just now. Try again shortly.";

// What the code of every refusal of a body that could not be read begins with
// (request_body.rs).
const UNREADABLE: &str = "FST_ERR_CTP_";

// The kinds of refusal the API passes on as the caller's to hear, by the part of the code before
// its full stop: a tournament's, a tournament player's, a competition's and a note's, and the
// refusals of the operations that list a tournament's players, managers, scorers, teams and
// competitions, a team's players, and a competition's players and games and a test's teams, that
// give, take or list a role, change an API key's limits, ask for emergency access, turn database
// access off, find world ranking players and read the log, an id sent that is not one of the
// kind asked for, a score of more points than a number holds exactly, which begins with a digit
// and so is let in by the validator only for the game to refuse, and hoops and a target of a game
// in an Advantage competition that cannot make a scoring fraction, which the dialog says beside
// the field it is about. Named kind by kind rather than as any refusal, because most refusals are
// not the caller's: the mediator's, the event store's and the database's are the server failing,
// and must reach the log as that.
//
// The TypeScript site names them by their classes. Every refusal in the Rust port is the one
// `Refused`, so they are named by their codes here, which is all one says. A rule a value broke
// once what it needed of the tournament was known, which the TypeScript site's `ValidationError`
// carries whatever its code, is a type of its own for each kind of value here, and is added as the
// routes that meet one are.
const THE_CALLERS_KINDS: &[&str] = &[
    "Tournament",
    "Team",
    "AddManager",
    "AddScorer",
    "CreateTournament",
    "DeleteTournament",
    "PlayersOfTournament",
    "ManagersOfTournament",
    "ScorersOfTournament",
    "TeamsOfTournament",
    "CompetitionsOfTournament",
    "PlayersOfTeam",
    "PlayersOfCompetition",
    "GamesOfCompetition",
    "PlayersOfTest",
    "EventsOfTournament",
    "PlayerOfWebsite",
    "PublicBlockOfTournament",
    "PublicCommentaryOfTournament",
    "PublicGroupOfTournament",
    "PublicKnockoutOfTournament",
    "PublicPlayerOfTournament",
    "PublicSwissOfTournament",
    "PublicTeamSummaryOfTournament",
    "PublicTestOfTournament",
    "RecentResults",
    "StandingsForApps",
    "TournamentYears",
    "TournamentsInDays",
    "TournamentsInYear",
    "UpcomingTournaments",
    "UpdateTournament",
    "AccountsWithRole",
    "AddRole",
    "RemoveRole",
    "ChangeApiKeyLimits",
    "EmergencyAccess",
    "DatabaseAccess",
    "WorldRankingPlayersMatching",
    "LogEntries",
    "Competition",
    "CompetitionPlayer",
    "Game",
    "TeamPlayer",
    "TournamentPlayer",
    "ManagerNote",
    "ManagerNotesOfTournament",
    "ManagerNoteToEdit",
    "EditManagerNote",
    "DeleteManagerNote",
    "Id",
    "Score",
    "ScoringFraction",
];

// A refusal named by its whole code, where the rest of its kind is not the caller's.
const THE_CALLERS_CODES: &[&str] = &["Account.NotAnAdministrator"];

// The code of a refusal the caller is owed, and what it says, where `failure` is one.
fn the_callers(failure: &Failure) -> Option<(String, String)> {
    let refused = failure.downcast_ref::<Refused>()?;
    let (code, message) = (refused.code().to_owned(), refused.message().to_owned());
    let (kind, rest) = code.split_once('.')?;
    let a_code = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric());
    let named = a_code(kind)
        && a_code(rest)
        && (THE_CALLERS_KINDS.contains(&kind) || THE_CALLERS_CODES.contains(&code.as_str()));
    named.then_some((code, message))
}

fn code_of(failure: &Failure) -> Option<&'static str> {
    failure.downcast_ref::<Refused>().map(Refused::code)
}

// How the pool stood, which a refusal for every connection being in use carries as its cause.
fn standing_of(failure: &Failure) -> Option<PoolStanding> {
    failure
        .downcast_ref::<Refused>()
        .and_then(std::error::Error::source)
        .and_then(|cause| cause.downcast_ref::<PoolStanding>())
        .copied()
}

impl Mapping {
    async fn mapped(&self, request: Request, next: Next) -> Response {
        let asked = Asked {
            method: request.method().clone(),
            url: request.uri().path_and_query().map_or_else(
                || request.uri().path().to_owned(),
                |url| url.as_str().to_owned(),
            ),
            path: request.uri().path().to_owned(),
            requested_at: request.extensions().get::<RequestedAt>().copied(),
        };
        // Named as the line it arrived with names it, where it was logged arriving, and counted
        // here where it was not, as it is where this is laid over routes of its own.
        let named = request
            .extensions()
            .get::<RequestId>()
            .map(|RequestId(id)| id.clone());
        let log = RequestLog {
            logger: Arc::clone(&self.given.logger),
            request: named.unwrap_or_else(|| {
                let number = self.requests.fetch_add(1, Ordering::Relaxed) + 1;
                format!("req-{number}")
            }),
        };
        let (parts, body) = next.run(request).await.into_parts();
        let failure = parts
            .extensions
            .get::<Unanswered>()
            .map(|Unanswered(failure)| Arc::clone(failure))
            .or_else(|| {
                parts
                    .extensions
                    .get::<ReaderNotFound>()
                    .map(|ReaderNotFound(failure)| Arc::clone(failure))
            });
        if let Some(failure) = failure {
            return self.failed(&asked, &failure, parts, &log);
        }
        if parts.extensions.get::<NothingThere>().is_some() {
            return self.nothing_there(&asked, parts);
        }
        Response::from_parts(parts, body)
    }

    fn nothing_there(&self, asked: &Asked, parts: Parts) -> Response {
        if asked.wants_json() {
            let said = Said {
                code: "Route.NotFound",
                message: "There is nothing at that address.",
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": "NotFound" }), Map::new());
            return json_answer(parts, StatusCode::NOT_FOUND, &body);
        }
        let page = self.page(&parts.extensions, asked, "errors.notFound", None, "");
        page_answer(parts, StatusCode::NOT_FOUND, page)
    }

    // Every connection in use, warned of with how the pool stood, where the refusal says.
    fn busy(&self, asked: &Asked, failure: &Failure, parts: Parts, log: &RequestLog) -> Response {
        let mut said = details([("code", Value::from(DATABASE_BUSY))]);
        if let Some(standing) = standing_of(failure) {
            for (name, count) in [
                ("connections", standing.connections),
                ("free", standing.free),
                ("waiting", standing.waiting),
            ] {
                said.insert(name.to_owned(), Value::from(count));
            }
        }
        log.write(
            Severity::Warn,
            "Every connection to the database was in use.",
            said,
        );
        self.unavailable(asked, DATABASE_BUSY, parts)
    }

    // Every rule the request broke, by code, logged as information and answered to the caller.
    fn broke_rules(
        &self,
        asked: &Asked,
        rules: &[BrokenRule],
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        let broken: Vec<Value> = rules
            .iter()
            .map(|rule| json!({ "code": rule.code, "fields": rule.fields }))
            .collect();
        log.write(
            Severity::Info,
            "Request refused",
            details([("broken", Value::from(broken.clone()))]),
        );
        if asked.wants_json() {
            let first = rules.first();
            let said = Said {
                code: first.map_or("Request.Invalid", |rule| rule.code),
                message: "The request broke a rule.",
                field: first
                    .and_then(|rule| rule.fields.first())
                    .map(|field| &**field),
            };
            let body = said_to(
                asked,
                &said,
                json!({ "error": "Request.Invalid", "broken": broken }),
                details([("broken", Value::from(broken.clone()))]),
            );
            return json_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, &body);
        }
        let page = self.page(
            &parts.extensions,
            asked,
            "errors.refused",
            Some(("errors.refusedDetail", &HashMap::new())),
            "",
        );
        page_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, page)
    }

    fn failed(&self, asked: &Asked, failure: &Failure, parts: Parts, log: &RequestLog) -> Response {
        // Every connection busy is the site being asked for more than it holds connections for,
        // and the database is there. A warning, and no email to the administrator: it is for
        // whoever reads the log to see whether the limit is too low or something is holding them,
        // which is what how the pool stood tells them, where the refusal says it.
        if code_of(failure) == Some(DATABASE_BUSY) {
            return self.busy(asked, failure, parts, log);
        }
        // The database being out of reach is the site being unable to answer, and is said as
        // that: not the caller's mistake, and not the server having been built wrongly, which is
        // what falling through would say. It is answered the same for a page and for the API,
        // with what to do about it, and without where the database is, which is for the log.
        if code_of(failure) == Some(DATABASE_UNREACHABLE) {
            log.write(
                Severity::Error,
                "The database could not be reached.",
                details([
                    ("err", written(failure)),
                    ("code", Value::from(DATABASE_UNREACHABLE)),
                ]),
            );
            self.given
                .database_outage
                .tell(&told(asked, &parts.extensions), Arc::new(log.clone()));
            return self.unavailable(asked, DATABASE_UNREACHABLE, parts);
        }

        // A request that broke its rules is the caller's mistake, not the server's, and is
        // neither answered nor logged as the server failing. The caller is owed every rule it
        // broke, by code, so that it can say so to whoever typed it. A form does not get here: it
        // shows itself again. What gets here is the API, and a page that has no form to show.
        //
        // The mediator's other refusals, a request nobody handles, one through the wrong door,
        // are mistakes in how the application was put together, which the caller could have done
        // nothing about, so they fall through to be the server's own failure below.
        if let Some(rules) = broken_by(failure) {
            return self.broke_rules(asked, rules, parts, log);
        }

        // A tournament's refusal is as much the caller's to hear as a broken rule: a tournament
        // that finishes before it starts, a reader who no longer manages it. The API passes on its
        // code, which is the contract, for the caller to say in its own words. A page has no form
        // here to show again, so it falls through to what it did before.
        if asked.wants_json()
            && let Some((code, message)) = the_callers(failure)
        {
            log.write(
                Severity::Info,
                "Request refused",
                details([("code", Value::from(code.as_str()))]),
            );
            let said = Said {
                code: &code,
                message: &message,
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": code }), Map::new());
            return json_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, &body);
        }

        // A status on the failure means something chose it, and its message was written to be
        // read, by a program. The API passes it on. A page does not: the message is in English
        // whatever the reader's language, so a page says the catalogue's words for a request that
        // could not be dealt with instead.
        if let Some(chosen) = failure.downcast_ref::<WithStatus>() {
            // A body that could not be read is the caller's mistake, as a broken rule is, and a
            // warning is for what somebody should look at. Programs that scan the site send a few
            // dozen of these in minutes, which buried the warnings worth reading. Named by the
            // prefix of the codes request_body.rs refuses a body with, which are Fastify's, as the
            // TypeScript site names them.
            if let Some(code) = chosen.code.filter(|code| code.starts_with(UNREADABLE)) {
                log.write(
                    Severity::Info,
                    "Request could not be read",
                    details([("code", Value::from(code))]),
                );
            } else {
                // The whole failure is still written either way, so that its code is there for
                // whoever goes looking.
                let severity = if chosen.logged_as_information {
                    Severity::Info
                } else {
                    Severity::Warn
                };
                let mut err = written(failure);
                if let Some(code) = chosen.code {
                    err["code"] = Value::from(code);
                }
                if let Some(reason) = chosen.reason {
                    err["reason"] = Value::from(reason);
                }
                log.write(severity, "Request failed", details([("err", err)]));
            }
            if asked.wants_json() {
                let code = chosen.code.unwrap_or("Error");
                let said = Said {
                    code,
                    message: &chosen.message,
                    field: None,
                };
                let body = said_to(
                    asked,
                    &said,
                    json!({ "error": code, "message": chosen.message }),
                    Map::new(),
                );
                return json_answer(parts, chosen.status, &body);
            }
            let page = self.page(
                &parts.extensions,
                asked,
                "errors.sorry",
                Some(("errors.sorryDetail", &HashMap::new())),
                "",
            );
            return page_answer(parts, chosen.status, page);
        }

        self.the_servers_own(asked, failure, parts, log)
    }

    // Everything else is ours and stays ours. The reference goes to the log with the cause, and
    // to the caller without it.
    fn the_servers_own(
        &self,
        asked: &Asked,
        failure: &Failure,
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        let reference = Uuid::new_v4().to_string();
        log.write(
            Severity::Error,
            "Unhandled error",
            details([
                ("err", written(failure)),
                ("correlationId", Value::from(reference.as_str())),
            ]),
        );
        let told = told(asked, &parts.extensions);
        let failed = FailedRequest {
            method: &asked.method,
            path: &asked.path,
            extensions: &told,
        };
        self.given
            .error_report
            .tell(&failed, &reference, Arc::new(log.clone()));
        if asked.wants_json() {
            let body = if asked.public_api() {
                let mut body = api_error(
                    "Internal",
                    "The site failed. Give the reference to its administrator.",
                    None,
                );
                body["correlationId"] = Value::from(reference.as_str());
                body
            } else {
                json!({ "error": "Internal", "correlationId": reference })
            };
            return json_answer(parts, StatusCode::INTERNAL_SERVER_ERROR, &body);
        }
        // The administrator has been told and the log has the cause. What the reader can add is
        // what neither can hold: what they were doing. The message is a link and not a form
        // because the site has nowhere to keep a reply and the reader's own mail program already
        // knows who they are.
        let speaking = speaking_of(&parts.extensions);
        let site_name = site_name_of(&parts.extensions);
        let subject = speaking.say(
            "errors.messageSubject",
            &HashMap::from([("reference", reference.as_str()), ("siteName", site_name)]),
        );
        let body = speaking.say("errors.messageBody", &HashMap::new());
        let message = format!(
            "mailto:{}?subject={}&body={}",
            self.given.administrator,
            encode_uri_component(&subject),
            encode_uri_component(&body)
        );
        let more = format!(
            r#"
          <p>{}</p>
          <p><a href="{}">{}</a></p>"#,
            escape(&speaking.say("errors.recorded", &HashMap::new())),
            escape(&message),
            escape(&speaking.say("errors.message", &HashMap::new())),
        );
        let page = self.page(
            &parts.extensions,
            asked,
            "errors.failed",
            Some((
                "errors.reference",
                &HashMap::from([("reference", reference.as_str())]),
            )),
            &more,
        );
        page_answer(parts, StatusCode::INTERNAL_SERVER_ERROR, page)
    }

    // The site unable to answer just now, for `code`: the same for a page and for the API, with
    // how long to wait before asking again.
    fn unavailable(&self, asked: &Asked, code: &str, parts: Parts) -> Response {
        let mut response = if asked.wants_json() {
            let said = Said {
                code,
                message: UNAVAILABLE,
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": code }), Map::new());
            json_answer(parts, StatusCode::SERVICE_UNAVAILABLE, &body)
        } else {
            let page = self.page(
                &parts.extensions,
                asked,
                "errors.unavailable",
                Some(("errors.unavailableDetail", &HashMap::new())),
                "",
            );
            page_answer(parts, StatusCode::SERVICE_UNAVAILABLE, page)
        };
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from_static(RETRY_AFTER_SECONDS));
        response
    }

    // An error page is still a page of this site, so it wears the same shell and speaks the
    // reader's language. Its words are named by what they are for, and said here, so nothing
    // outside the catalogue reaches the reader.
    fn page(
        &self,
        extensions: &Extensions,
        asked: &Asked,
        heading: &str,
        detail: Option<(&str, &HashMap<&str, &str>)>,
        more: &str,
    ) -> String {
        let speaking = speaking_of(extensions);
        let site_name = site_name_of(extensions);
        let title = speaking.say(heading, &HashMap::new());
        let mut body = format!("          <h1>{}</h1>", escape(&title));
        if let Some((detail, fill)) = detail {
            let _ = write!(
                body,
                "\n          <p>{}</p>",
                escape(&speaking.say(detail, fill))
            );
        }
        let _ = write!(
            body,
            "{more}\n          <p><a href=\"/\">{}</a></p>",
            escape(&speaking.say("errors.backHome", &HashMap::from([("siteName", site_name)])))
        );
        render(
            &self.given.assets,
            &Shell {
                title: &title,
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
                signed_in: signed_in(extensions),
                has_password: has_password(extensions),
                reader_known: reader_known(extensions),
                speaking,
                site_name,
                try_website: website_of(extensions).is_try(),
                path: &asked.url,
                frame: Frame::Panel,
                body: &body,
                without_scripting: None,
                administrator_email_address: &self.given.administrator,
                version: self.given.version,
            },
        )
    }
}

// What the administrator is told of a request by: the moment it arrived, from the request, and
// the website it was served as, from the answer, which is where the placing leaves it for
// whatever is laid outside it.
fn told(asked: &Asked, answered: &Extensions) -> Extensions {
    let mut told = Extensions::new();
    if let Some(requested_at) = asked.requested_at {
        told.insert(requested_at);
    }
    if let Some(placed) = answered.get::<Placed>() {
        told.insert(*placed);
    }
    told
}

// A failure said as the request asked for it said: in the public API's shape where it is that
// API's, and otherwise as the website's interface says it, `site`. `also` is what the public API
// says as well, where it has more to say than its one shape holds: every rule a request broke, as
// the website's pages need to say each beside its field, and as an app wants to show all at once.
fn said_to(asked: &Asked, said: &Said<'_>, site: Value, also: Map<String, Value>) -> Value {
    if !asked.public_api() {
        return site;
    }
    let mut body = api_error(said.code, said.message, said.field);
    if let Value::Object(fields) = &mut body {
        fields.extend(also);
    }
    body
}

// The answer, made of what the failed one carried, so that what was said back on the way, a
// renewed session's cookie among it, is still sent, as Fastify sends what a hook said before the
// failure was met.
fn answer(
    mut parts: Parts,
    status: StatusCode,
    content_type: &'static str,
    body: String,
) -> Response {
    parts.status = status;
    parts.headers.remove(CONTENT_LENGTH);
    parts
        .headers
        .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    Response::from_parts(parts, Body::from(body))
}

// An error page is drawn from the reader's cookies and the languages their browser asks for,
// exactly as every other page is, and the shell it wears carries whether the reader is signed in.
// So it is sent with what every other page is sent with: a cache between the site and its readers
// that kept one would hand the next reader a page saying they are somebody. The page that says to
// wait is for the one who asked, now, and is kept by nobody, as the TypeScript site's hooks make
// every 429 no-store.
fn page_answer(parts: Parts, status: StatusCode, page: String) -> Response {
    let mut response = answer(parts, status, "text/html; charset=utf-8", page);
    let headers = response.headers_mut();
    let kept = if status == StatusCode::TOO_MANY_REQUESTS {
        "no-store"
    } else {
        "private, no-cache"
    };
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(kept));
    headers.insert(VARY, HeaderValue::from_static("Cookie, Accept-Language"));
    response
}

// An API failure is kept by nobody, the caller included. The API answers to a bearer token or the
// session cookie, so a failure can be about whoever asked, and unlike a page there is no going
// back to it: a program that wants to know again asks again. So there is nothing to keep it for,
// which is why this is no-store rather than the pages' private, no-cache and a vary to go with it.
fn json_answer(parts: Parts, status: StatusCode, body: &Value) -> Response {
    let mut response = answer(
        parts,
        status,
        "application/json; charset=utf-8",
        body.to_string(),
    );
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

// `text` as JavaScript's encodeURIComponent writes it, which is how the TypeScript site writes the
// subject and body of the message it offers: every byte of what is not a letter, a digit or one of
// the marks left as they are written as a percent and its two hexadecimal digits.
pub(crate) fn encode_uri_component(text: &str) -> String {
    const LEFT_AS_THEY_ARE: &[u8] = b"-_.!~*'()";
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || LEFT_AS_THEY_ARE.contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
