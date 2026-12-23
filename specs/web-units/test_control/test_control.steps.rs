//! The steps of `test_control.feature`, carried out against the site's test control
//! (`src/crates/web/src/test_control.rs`) on the application as the composition root builds it
//! (`src/crates/web/src/serving/server.rs`), over Postgres. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The site is asked in process, as a reader would ask it, so that no socket is opened. It is built
//! as the site runs, with the site's own events and read models, since what the control makes of an
//! account is kept as the site keeps one.

use crate::application;

// The steps that give the site accounts, tournaments and world ranking players, and those of each
// part of what the feature says, named for the control under names nothing beneath uses, since the
// check that nothing beneath names the web tier (layers.feature) counts a module of the web tier's
// files as the web tier's. They are this file's own, and stand on what it has, so they are its
// modules and not the runner's.
#[path = "../support/test_control/accounts.rs"]
mod control_of_accounts;
#[path = "../support/test_control/answers.rs"]
mod control_of_answers;
#[path = "../support/test_control/builds_and_services.rs"]
mod control_of_builds_and_services;
#[path = "../support/test_control/made.rs"]
mod control_of_made;
#[path = "../support/test_control/starting.rs"]
mod control_of_starting;
#[path = "../support/test_control/tournaments.rs"]
mod control_of_tournaments;
#[path = "../support/test_control/world_rankings.rs"]
mod control_of_world_rankings;

pub use control_of_answers::carried_out;

use std::collections::HashMap;

use application::Built;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use control_of_answers::{
    answered_with, asked_of_the_control, controlled, in_the_block, in_the_tournament, read_whole,
    the_block, the_team, the_tournament, told_id, with_the_address, with_the_field,
};
use control_of_made::{MANAGER, a_tournament_of, the_tournaments_page};
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::World;
use serde_json::Value;

/// The control's address for the time the site believes it is, which is what this feature asks.
const THE_CLOCK: &str = "/__test/clock";

/// The control's address for forgetting what the site kept.
const THE_RESET: &str = "/__test/reset";
/// Where the control says what the site's build is named, and is told it was deployed again.
const THE_BUILD: &str = "/__test/build";

/// The control's address for the sign ins that failed.
const FAILED_SIGN_INS: &str = "/__test/signins/failed";

/// The control's address for making an account.
const ACCOUNTS: &str = "/__test/accounts";

/// The control's address for whether an account is there.
const ACCOUNTS_COUNTED: &str = "/__test/accounts/count";

/// The control's address for what an account is called, and whether it is confirmed.
const ACCOUNTS_NAMED: &str = "/__test/accounts/name";

/// The control's address for giving an account a role, and taking one away.
const ACCOUNTS_ROLE: &str = "/__test/accounts/role";

/// The control's address for linking an account to a Google account.
const ACCOUNTS_GOOGLE: &str = "/__test/accounts/google";

/// The control's address for asking an account to forget itself.
const ACCOUNTS_ASKED_TO_FORGET: &str = "/__test/accounts/ask-to-forget";

/// The control's address for the emails the site has queued.
const EMAILS: &str = "/__test/emails";

/// The control's address for askings for a way back in, said to have been made.
const ASKINGS: &str = "/__test/askings";

/// The control's address for asking for a way back in to an account.
const ACCOUNTS_WAY_BACK: &str = "/__test/accounts/way-back";

/// The control's address for forgetting an account.
const ACCOUNTS_FORGOTTEN: &str = "/__test/accounts/forget";

/// The control's address for a session for an account.
const SESSIONS: &str = "/__test/sessions";

/// The control's address for whose a session is.
const SESSIONS_ACCOUNT: &str = "/__test/sessions/account";

/// The control's address for how many sessions an account has.
const ACCOUNTS_SESSIONS: &str = "/__test/accounts/sessions";

/// The control's address for whether the sessions the site keeps hold a cookie.
const SESSIONS_HOLD: &str = "/__test/sessions/holds";

/// The control's address for emails said to have been written to an account.
const EMAILS_WRITTEN: &str = "/__test/emails/written";

/// The control's address for whether the API may read the events.
const API_READS: &str = "/__test/event-store/api-reads";

/// The control's address for taking down the services the site asks, and bringing them back.
const SERVICES: &str = "/__test/services";

/// The control's address for telling reCAPTCHA how to judge.
const RECAPTCHA: &str = "/__test/recaptcha";

/// The control's address for the tokens reCAPTCHA was asked to judge.
const RECAPTCHA_TOKENS: &str = "/__test/recaptcha/tokens";

/// The control's address for whether a password is an account's.
const ACCOUNTS_PASSWORD: &str = "/__test/accounts/password";

/// The control's address for whether the site may use its database.
const DATABASE_ACCESS: &str = "/__test/database-access";

/// The control's address for making a tournament.
const TOURNAMENTS: &str = "/__test/tournaments";

/// The control's address for archiving a tournament.
const TOURNAMENTS_ARCHIVED: &str = "/__test/tournaments/archive";

/// The control's address for starting a commentary on a tournament.
const COMMENTARIES: &str = "/__test/tournaments/commentaries";

/// The control's address for adding a comment to a commentary.
const COMMENTS: &str = "/__test/commentaries/comments";

/// The control's address for editing a comment.
const COMMENTS_EDITED: &str = "/__test/commentaries/comments/edit";

/// The control's address for deleting a comment.
const COMMENTS_DELETED: &str = "/__test/commentaries/comments/delete";

/// The control's address for what a tournament holds, as plain data.
const TOURNAMENTS_KEPT: &str = "/__test/tournaments/kept";

/// The control's address for a tournament's notes, as plain data.
const NOTES_KEPT: &str = "/__test/tournaments/notes/kept";

/// The control's address for what a competition holds, as plain data.
const COMPETITIONS_KEPT: &str = "/__test/competitions/kept";

// The control's addresses for adding a player to a tournament, moving one, changing one, giving one
// a world ranking name, archiving one, anonymising one, and pairing two.
const PLAYERS: &str = "/__test/tournaments/players";
const PLAYERS_MOVED: &str = "/__test/tournaments/players/move";
const PLAYERS_UPDATED: &str = "/__test/tournaments/players/update";
const WORLD_RANKING_NAMES: &str = "/__test/tournaments/players/world-ranking-name";
const PLAYERS_ARCHIVED: &str = "/__test/tournaments/players/archive";
const PLAYERS_ANONYMISED: &str = "/__test/tournaments/players/anonymise";
const PAIRS: &str = "/__test/tournaments/pairs";

// The control's addresses for adding a block, a Swiss, a knockout and a losers knockout to a
// tournament, and for moving, archiving and restoring a competition.
const BLOCKS: &str = "/__test/tournaments/blocks";
const SWISSES: &str = "/__test/tournaments/swisses";
const KNOCKOUTS: &str = "/__test/tournaments/knockouts";
const LOSERS_KNOCKOUTS: &str = "/__test/tournaments/losers-knockouts";
const COMPETITIONS_MOVED: &str = "/__test/tournaments/competitions/move";
const COMPETITIONS_ARCHIVED: &str = "/__test/tournaments/competitions/archive";
const COMPETITIONS_RESTORED: &str = "/__test/tournaments/competitions/restore";

// The control's addresses for a competition's players: entering one, moving one, withdrawing one,
// changing what one carries forward, and removing one.
const ENTERED: &str = "/__test/competitions/players";
const ENTERED_MOVED: &str = "/__test/competitions/players/move";
const WITHDRAWN: &str = "/__test/competitions/players/withdraw";
const CARRIED_FORWARD: &str = "/__test/competitions/players/carry-forward";
const REMOVED: &str = "/__test/competitions/players/remove";

// The control's addresses for a competition's games: adding one, withdrawing one and archiving one.
const GAMES: &str = "/__test/competitions/games";
const GAMES_WITHDRAWN: &str = "/__test/competitions/games/withdraw";
const GAMES_ARCHIVED: &str = "/__test/competitions/games/archive";

// The control's addresses for a tournament's teams: adding one, changing one, moving one and
// archiving one, and adding a player to one, moving one, changing one and archiving one.
const TEAMS: &str = "/__test/tournaments/teams";
const TEAMS_UPDATED: &str = "/__test/tournaments/teams/update";
const TEAMS_MOVED: &str = "/__test/tournaments/teams/move";
const TEAMS_ARCHIVED: &str = "/__test/tournaments/teams/archive";
const TEAM_PLAYERS: &str = "/__test/tournaments/teams/players";
const TEAM_PLAYERS_MOVED: &str = "/__test/tournaments/teams/players/move";
const TEAM_PLAYERS_UPDATED: &str = "/__test/tournaments/teams/players/update";
const TEAM_PLAYERS_ARCHIVED: &str = "/__test/tournaments/teams/players/archive";

// The control's addresses for adding a test between two teams, and changing one.
const TESTS: &str = "/__test/tournaments/tests";
const TESTS_UPDATED: &str = "/__test/tournaments/tests/update";

// The control's addresses for making somebody a manager or a scorer of a tournament.
const MANAGERS: &str = "/__test/tournaments/managers";
const SCORERS: &str = "/__test/tournaments/scorers";

// The control's addresses for adding a manager's note to a tournament, editing one and deleting
// one.
const NOTES: &str = "/__test/tournaments/notes";
const NOTES_EDITED: &str = "/__test/tournaments/notes/edit";
const NOTES_DELETED: &str = "/__test/tournaments/notes/delete";

// The control's addresses for the players the world rankings hold: giving one, archiving one and
// giving one another number, and the countries their lists name.
const WORLD_RANKING_PLAYERS: &str = "/__test/world-ranking-players";
const WORLD_RANKING_PLAYERS_ARCHIVED: &str = "/__test/world-ranking-players/archive";
const WORLD_RANKING_PLAYERS_RENUMBERED: &str = "/__test/world-ranking-players/renumber";
const WORLD_RANKING_COUNTRIES: &str = "/__test/world-ranking-countries";

/// An address the site has nothing at, to hold what the control's refusal is like to.
const NOT_THERE: &str = "/there-is-no-page-here";

/// More than any answer here could be.
const BODY_LIMIT: usize = 1024 * 1024;

/// An answer, read whole, so that two can be held to each other.
#[derive(Debug, PartialEq, Eq)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

/// A player the control added to the tournament: the id it was given there, and the one it was
/// given when it was entered in the block, where it was.
#[derive(Debug, Clone, Default)]
struct Played {
    tournament: String,
    entered: Option<String>,
}

/// The site a scenario of the test control asks, and what the scenario has kept of what it was
/// told.
#[derive(Debug, Default, World)]
struct TestControlSite {
    built: Option<Built<SiteEvents>>,
    answer: Option<Answer>,
    /// The address the answer was to, with its query where it had one.
    asked: Option<String>,
    // Kept apart from `built`, since a site refused its token is never built, and these are all
    // a scenario of the refusal has of it. The token is kept for a site given one, too, which is
    // what a call that sets up the site carries.
    token: Option<String>,
    database_url: Option<String>,
    refusal: Option<String>,
    /// The session the control gave, as a browser holds it as its cookie.
    session: Option<String>,
    // The id of the tournament the control made, the commentary it started on it, and the comment
    // it added to that, each as the control told it, which the steps after name them by.
    tournament: Option<String>,
    commentary: Option<String>,
    comment: Option<String>,
    /// Where the tournament the control made is found, as the control told it.
    address: Option<String>,
    // The block, or the knockout, the control added last, and the game it added to it, each by the
    // id the control told.
    block: Option<String>,
    game: Option<String>,
    /// The tournament's players the control added, by their names, each with the id it was given in
    /// the tournament and the one it was given when entered in the block, where it was.
    players: HashMap<String, Played>,
    /// The teams the control added, in the order it added them, by their names.
    teams: Vec<(String, String)>,
    /// The players the control added to a team, by their names.
    team_players: HashMap<String, String>,
    /// The blocks the control added together, by their names.
    blocks: HashMap<String, String>,
    /// The note the control added.
    note: Option<String>,
    /// The ids told of world ranking players, kept by their names.
    ids_kept: HashMap<String, String>,
    /// Each build the site named when asked, in the order it was asked.
    builds: Vec<String>,
}

impl TestControlSite {
    /// The site the scenario started.
    ///
    /// # Panics
    ///
    /// Where the scenario started no site.
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built.as_mut().expect("The site was not started.")
    }

    /// What the site answered last.
    ///
    /// # Panics
    ///
    /// Where nothing was asked of the site.
    fn answer(&self) -> &Answer {
        self.answer
            .as_ref()
            .expect("Nothing was asked of the site.")
    }

    /// The token the site was given, which a call that sets it up carries.
    ///
    /// # Panics
    ///
    /// Where the site was given no token.
    fn token(&self) -> String {
        self.token.clone().expect("The site was given no token.")
    }

    /// `request` asked of the site as it is, read whole.
    ///
    /// # Panics
    ///
    /// Where no site was started, or the site's answer cannot be read whole, as one longer than
    /// `BODY_LIMIT` could not be.
    async fn asked_as_a_reader(&mut self, request: Request<Body>) -> Answer {
        let response = self.built().ask(request).await;
        let (parts, body) = response.into_parts();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: to_bytes(body, BODY_LIMIT).await.expect("the answer's body"),
        }
    }

    /// What the site answers `method` at `path`, asked with `token` where there is one, read whole.
    ///
    /// # Panics
    ///
    /// As `send` does: where no site was started.
    async fn ask(&mut self, method: Method, path: &str, token: Option<&str>) -> Answer {
        self.send(method, path, token, None).await
    }

    /// Asked as `ask` is, with `body` sent as JSON where there is one.
    ///
    /// # Panics
    ///
    /// Where `path` is not an address or `token` cannot be written in a header, where no site was
    /// started, or where the site's answer cannot be read whole.
    async fn send(
        &mut self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header(TEST_CONTROL_HEADER, token);
        }
        let body = match body {
            Some(body) => {
                request = request.header(CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        self.asked_as_a_reader(request.body(body).expect("a request"))
            .await
    }
}
