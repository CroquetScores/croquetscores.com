//! What a failed request is answered with, in `serving/errors.rs`: what each failure is answered
//! with, and how a request is told apart.

use crate::alerts::database_outage::DatabaseOutage;
use crate::readers::reader::ReaderNotFound;
use crate::requests::log::{RequestId, request_name};
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::Assets;
use axum::Router;
use axum::extract::Request;
use axum::http::Method;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_busy::PoolStanding;
use croquetscores_domain::refused::Refused;
use std::fmt;
use std::sync::Arc;

use super::logging::{ErrorReport, Logger, RequestLog};
use super::{NothingThere, Unanswered};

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

pub(super) struct Mapping {
    pub(super) given: ErrorMapping,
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
    let mapping = Arc::new(Mapping { given: mapping });
    router.layer(from_fn(move |request: Request, next: Next| {
        let mapping = Arc::clone(&mapping);
        async move { mapping.mapped(request, next).await }
    }))
}

// What the mapping needs of the request once it has gone on: how it asked, the address it asked,
// and the moment it arrived.
pub(super) struct Asked {
    pub(super) method: Method,
    // The path, and the query where there was one.
    pub(super) url: String,
    pub(super) path: String,
    pub(super) requested_at: Option<RequestedAt>,
}

impl Asked {
    // The API answers JSON and the public pages answer HTML, including when they fail. A browser
    // should not be handed a JSON body for a page it asked for.
    pub(super) fn wants_json(&self) -> bool {
        self.path.starts_with("/api/")
    }

    // The public API's errors have one shape, whatever failed, where the website's own interface
    // keeps the one it has. Said in one place so that no failure is shaped by the route that
    // happened to meet it.
    pub(super) fn public_api(&self) -> bool {
        self.path == "/api/v1" || self.path.starts_with("/api/v1/")
    }
}

// A failure as it is said to a program: its code, its message, and the field it is about.
pub(super) struct Said<'a> {
    pub(super) code: &'a str,
    pub(super) message: &'a str,
    pub(super) field: Option<&'a str>,
}

// How long a program is told to wait before asking again. A guess at how long it takes a database
// to come back from a restart, said in seconds as Retry-After wants it; nothing waits on it being
// right.
pub(super) const RETRY_AFTER_SECONDS: &str = "30";

pub(super) const UNAVAILABLE: &str = "The site cannot answer just now. Try again shortly.";

// What the code of every refusal of a body that could not be read begins with
// (requests/body.rs).
pub(super) const UNREADABLE: &str = "FST_ERR_CTP_";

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
// Every refusal is the one `Refused`, so they are named by their codes here, which is all one
// says. A rule a value broke once what it needed of the tournament was known is a type of its own
// for each kind of value here, and is added as the routes that meet one are.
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
pub(super) fn the_callers(failure: &Failure) -> Option<(String, String)> {
    let refused = failure.downcast_ref::<Refused>()?;
    let (code, message) = (refused.code().to_owned(), refused.message().to_owned());
    let (kind, rest) = code.split_once('.')?;
    let a_code = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric());
    let named = a_code(kind)
        && a_code(rest)
        && (THE_CALLERS_KINDS.contains(&kind) || THE_CALLERS_CODES.contains(&code.as_str()));
    named.then_some((code, message))
}

pub(super) fn code_of(failure: &Failure) -> Option<&'static str> {
    failure.downcast_ref::<Refused>().map(Refused::code)
}

// How the pool stood, which a refusal for every connection being in use carries as its cause.
pub(super) fn standing_of(failure: &Failure) -> Option<PoolStanding> {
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
        // Named as the line it arrived with names it, where it was logged arriving, and named here
        // where it was not, as it is where this is laid over routes of its own.
        let named = request
            .extensions()
            .get::<RequestId>()
            .map(|RequestId(id)| id.clone());
        let log = RequestLog {
            logger: Arc::clone(&self.given.logger),
            request: named.unwrap_or_else(request_name),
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
}
