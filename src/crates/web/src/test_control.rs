//! The site's test control (`test_control.feature`, docs/SETUP.md section 8.3): what lets the specs
//! of the website alone set up a site they know only by its address. A site is given it by
//! `TEST_CONTROL_TOKEN`, which it refuses to start with over any database the specs did not make
//! (config.rs), and every call to it carries the token, or is answered exactly as an address that
//! is not there would be.
//!
//! It is the one way of changing a running site that is not a reader's, so it is guarded twice, and
//! each guard is enough alone. A site that was not given a token has no control at all: the
//! composition root lays none over it (server.rs), so there is nothing that could answer for one.
//! And a site that was given a token hands a call to the control only when the call carries it.
//!
//! It is a layer, as the control of the event store is (`test_control/event_store.rs`): a call
//! without the token goes on to the router as if nothing had seen it, and is answered by whatever
//! the router answers for an address it does not have. A guard inside the control's own routes
//! would have to imitate that answer, and could be told from it the moment the two differed.
//!
//! What the control can do comes with the rule of its feature that says it. So far it can be asked
//! the time the site believes it is, have that time set and put back, be made to forget what the
//! site kept, be told of sign ins that failed and asked how many there were, be told of askings for
//! a way back in, be asked whether an account is there and what it is called, with the making of an
//! account that asking stands on, bring an account over as the import did, give an account a role
//! and take one away, link an account to a Google account, ask an account to forget itself, forget
//! one, give a session for one, say whose a session is, whether the sessions hold a cookie and how
//! many an account has, ask for a way back in to one, say whether a password is an account's, be
//! told of emails written to an account, tell what email the site has queued, tell the API it may
//! not read the events, which is the control of the event store's
//! to do (`test_control/event_store.rs`), laid beneath this one with it, take down the services the
//! site would otherwise ask, and bring them back, and be told how reCAPTCHA judges and asked what
//! it was asked to judge (`test_control/reader_check.rs`), say which countries the world rankings'
//! lists name (`test_control/world_ranking_countries.rs`), say which players the world rankings
//! hold, archive one, give one another number and tell which they hold
//! (`test_control/world_ranking_players.rs`), turn database access off and on, and say which it is,
//! and make a tournament for an account, on a website or another, change it, archive it and restore
//! it, add players and blocks to it, enter a player in a block, add a game to that and archive one,
//! make somebody a manager or a scorer of it, add a team to it, change that and add a player to it,
//! change a test, move a player in a competition, start a commentary on it, and add, edit and
//! delete a comment in that, and say what a competition holds and what notes a tournament has. What
//! its manager does to what is already there, moving a player, a team, a team's player or a
//! competition, pairing two players, renaming or archiving a team's player, changing what a player
//! carries forward, removing a player from a competition and adding a losers knockout, is the
//! control's too (`test_control/rearranging.rs`). Making a manager or a scorer is sent to the
//! operations the API has on every site (server.rs).

// The parts, a module for each.
mod answering;
mod routes;

pub mod accounts;
pub mod clock;
pub mod competitions;
pub mod database_access;
pub mod event_store;
pub mod forgetting;
pub mod kept;
pub mod limits;
pub mod notes;
pub mod reader_check;
pub mod rearranging;
pub mod tournaments;
pub mod world_ranking_countries;
pub mod world_ranking_players;

use std::convert::Infallible;
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tower::util::ServiceExt;

use axum::Router;
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use sqlx::PgPool;

use self::accounts::AccountsToControl;
use self::clock::SettableClock;
use self::event_store::{
    ReadsRefusable, mark_requests_to_the_api, register_test_control_event_store,
};
use self::reader_check::StandInReaderCheck;
use self::tournaments::TournamentsToControl;
use self::world_ranking_countries::ListedCountries;
use crate::requests::requested_at::Clock;
use crate::serving::admin_page::AdminBuild;

/// The header a call to the test control carries its token in.
pub const TEST_CONTROL_HEADER: &str = "x-test-control";

// Where every call to the control is made, beneath.
const PREFIX: &str = "/__test";

/// Whether `headers`, those a call came with, carry the token `expected`.
///
/// Carried once: a call with the header twice is refused, whichever of the two is right.
///
/// Compared in a time that does not depend on how much of it is right, so that how long a refusal
/// takes says nothing of the token. Its length is not hidden, since a token long enough not to be
/// guessed is not found by knowing how long it is.
#[must_use]
pub fn same_token(headers: &HeaderMap, expected: &str) -> bool {
    let mut carried = headers.get_all(TEST_CONTROL_HEADER).iter();
    match (carried.next(), carried.next()) {
        (Some(given), None) => {
            let given = given.as_bytes();
            let expected = expected.as_bytes();
            given.len() == expected.len() && bool::from(given.ct_eq(expected))
        }
        _ => false,
    }
}

/// The test control of a site that was given a token, and what it answers with.
///
/// Made only by the composition root, from the token the site's settings gave it, so that a site
/// whose settings gave none has no control to lay over it.
#[derive(Clone)]
pub struct TestControl {
    token: Arc<str>,
    clock: SettableClock,
    pool: PgPool,
    // What accounts are found and made with, where the site has been given it (server.rs).
    accounts: Option<Arc<dyn AccountsToControl>>,
    // The store whose reads by the API can be refused, where the site has been given one
    // (server.rs).
    reads: Option<Arc<dyn ReadsRefusable>>,
    // The switch for database access, where the site has been given it (server.rs).
    database_access: Option<Arc<dyn DatabaseAccess>>,
    // What the site judges readers and asks about passwords with in place of reCAPTCHA and Have I
    // Been Pwned, where it has been given it (server.rs).
    stand_in: Option<Arc<StandInReaderCheck>>,
    // The countries the world rankings' lists are said to name, where the site has been given them
    // (server.rs).
    listed_countries: Option<Arc<ListedCountries>>,
    // Whether the mediator has been given what makes tournaments, their commentaries and their
    // comments (server.rs).
    tournaments: bool,
    // What says what a tournament holds, where the site has been given it (server.rs).
    kept: Option<Arc<dyn TournamentsToControl>>,
    // The build the site names, which the control can say has been deployed again: the admin's,
    // where the site has been given it (server.rs), and otherwise one not built.
    build: Arc<AdminBuild>,
}

// The token is left out, so that nothing that writes down the control writes it down.
impl std::fmt::Debug for TestControl {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestControl")
            .finish_non_exhaustive()
    }
}

impl TestControl {
    /// The control that answers only to `token`, telling and setting the time by `clock`, the one
    /// the site is served with, and forgetting what the site kept in the database `pool` reaches.
    #[must_use]
    pub fn new(token: &str, clock: SettableClock, pool: PgPool) -> Self {
        Self {
            token: Arc::from(token),
            clock,
            pool,
            accounts: None,
            reads: None,
            database_access: None,
            stand_in: None,
            listed_countries: None,
            tournaments: false,
            kept: None,
            build: Arc::new(AdminBuild::not_built()),
        }
    }

    /// The control, able from now on to say what the site's build is named, and that the site has
    /// been deployed again, by `build`, the one the admin's page and the API name, and to say it
    /// has not again when the site forgets what it kept (`newer_build.feature`).
    pub fn name_the_build_with(&mut self, build: Arc<AdminBuild>) {
        self.build = build;
    }

    /// The control, able from now on to make a tournament for an account and to change it, to start
    /// a commentary on one, and to add, edit and delete a comment in that, by the commands the
    /// site's own pages send, sent to the mediator the control is laid over the site with
    /// ([`register_test_control`]), which the composition root registers their handlers with
    /// (server.rs). Each is sent as the account a scenario names, so the control has the routes
    /// for them only where it has been given what finds accounts as well
    /// ([`Self::find_accounts_with`]).
    pub fn make_tournaments(&mut self) {
        self.tournaments = true;
    }

    /// The control, able from now on to say what a tournament holds, as plain data, by `kept`
    /// (`test_control/kept.rs`).
    pub fn say_what_tournaments_hold_with(&mut self, kept: Arc<dyn TournamentsToControl>) {
        self.kept = Some(kept);
    }

    /// The control, able from now on to turn database access off and on by `access`, the switch the
    /// site reads, and to say which it is. Forgetting what the site kept does not turn it on, since
    /// the switch is kept outside the database: whoever turned it off turns it on, as the specs of
    /// the website alone do before every scenario.
    pub fn switch_database_access_with(&mut self, access: Arc<dyn DatabaseAccess>) {
        self.database_access = Some(access);
    }

    /// The control, able from now on to take down the services the site would otherwise ask, by
    /// `stand_in`, which the site asks in their place, and to put it back as it was when the site
    /// forgets what it kept (`test_control/reader_check.rs`).
    pub fn stand_in_for_services_with(&mut self, stand_in: Arc<StandInReaderCheck>) {
        self.stand_in = Some(stand_in);
    }

    /// The control, able from now on to say which countries the world rankings' lists name, by
    /// `listed`, which the site asks in place of the lists themselves, and to say they name none
    /// again when the site forgets what it kept (`test_control/world_ranking_countries.rs`).
    pub fn list_countries_with(&mut self, listed: Arc<ListedCountries>) {
        self.listed_countries = Some(listed);
    }

    /// The control, able from now on to tell the API it may not read the events, by `reads`, the
    /// store the site is served with, and to let it read them again when the site forgets what it
    /// kept. The control of the event store is laid over the site with it
    /// ([`register_test_control`]), and every request to the API is marked for the store to know
    /// it by (`test_control/event_store.rs`).
    pub fn refuse_reads_with(&mut self, reads: Arc<dyn ReadsRefusable>) {
        self.reads = Some(reads);
    }

    /// The control, able from now on to make an account, to say whether one is there and what it is
    /// called, to give one a role and take it away, to link one to a Google account, to ask one to
    /// forget itself, to ask for a way back in to one, to say whether a password is one's, to be
    /// told of emails written to one, to tell what email the site has queued, and to put an entry
    /// in the server's log, finding and changing what it needs to by `accounts`. An account is
    /// made, asked to forget itself, and asked for a way back in to, by the commands the site's own
    /// pages send, sent to the mediator the control is laid over the site with
    /// ([`register_test_control`]), which the composition root registers their handlers with
    /// (server.rs).
    pub fn find_accounts_with(&mut self, accounts: Arc<dyn AccountsToControl>) {
        self.accounts = Some(accounts);
    }

    /// The clock the control sets, which the site with it is served with.
    #[must_use]
    pub fn clock(&self) -> Clock {
        self.clock.clock()
    }

    /// How far, in milliseconds, the control has set the clock from the machine's, as it is when
    /// asked.
    #[must_use]
    pub fn set_ahead(&self) -> Arc<dyn Fn() -> i64 + Send + Sync> {
        self.clock.set_ahead()
    }
}

/// The router given, with `control` laid over it: a call beneath the control's prefix that carries
/// its token, to an address and in a way the control answers, is answered by the control, and every
/// other request goes on to the router as it would have without it. Laid over the router once its
/// routes are on it, since a layer covers only the routes already there.
///
/// A call the control has nothing for is handed on even when it carries the token, so that it is
/// answered as an address that is not there is, and so that another part of the control laid
/// beneath this one, as the control of the event store is (`test_control/event_store.rs`), is
/// reached whichever order the two are laid in. That covers a call to one of its addresses in a
/// way it does not answer, which the router alone would answer as one it does not allow, and
/// which is answered as an address that is not there.
///
/// What the control makes is sent to `mediator`, the one the site's routes send to, so that it is
/// made as a page of the site would make it.
///
/// Where the control has been given a store whose reads can be refused, the control of the event
/// store is laid beneath it, answering to the same token, and every request to the API is marked
/// beneath that.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_test_control(
    router: Router,
    control: &TestControl,
    mediator: &Arc<Mediator>,
) -> Router {
    let router = match &control.reads {
        Some(reads) => register_test_control_event_store(
            mark_requests_to_the_api(router, Arc::clone(reads)),
            &control.token,
            Arc::clone(reads),
        ),
        None => router,
    };
    let token = Arc::clone(&control.token);
    let control_routes = control.routes(mediator);
    router.layer(from_fn(move |mut request: Request, next: Next| {
        let token = Arc::clone(&token);
        let control_routes = control_routes.clone();
        async move {
            if !is_to_the_control(request.uri().path()) || !same_token(request.headers(), &token) {
                return next.run(request).await;
            }
            request.extensions_mut().insert(next);
            let answered: Result<Response, Infallible> = control_routes.oneshot(request).await;
            match answered {
                Ok(response) => response,
                Err(never) => match never {},
            }
        }
    }))
}

// Whole segments of the path, as it was sent: /__testing is not the control.
fn is_to_the_control(path: &str) -> bool {
    path.strip_prefix(PREFIX)
        .is_some_and(|rest| rest.starts_with('/'))
}
