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

use axum::response::IntoResponse;
use std::convert::Infallible;
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tower::util::ServiceExt;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::{Failure, as_refusal};
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use jiff::Timestamp;
use serde_json::Value;
use sqlx::PgPool;

use self::accounts::{
    AccountsToControl, account_of_a_session, ask_for_a_way_back_in, ask_to_forget, change_a_role,
    check_a_password, count_accounts, count_sessions, emails_queued, forget_an_account,
    link_a_google_account, make_an_account, name_an_account, start_a_session,
    whether_sessions_hold, write_emails,
};
use self::clock::{SettableClock, now, put_the_clock_back, set_the_clock};
use self::competitions::what_a_competition_holds;
use self::database_access::{database_access_told, switch_database_access};
use self::event_store::{
    ReadsRefusable, mark_requests_to_the_api, register_test_control_event_store,
};
use self::forgetting::forget;
use self::limits::{count_failed_sign_ins, write_askings, write_failed_sign_ins};
use self::notes::{
    add_a_comment, delete_a_comment, edit_a_comment, start_a_commentary,
    what_notes_a_tournament_holds,
};
use self::reader_check::StandInReaderCheck;
use self::tournaments::{
    Part, TournamentsToControl, add_a_team, add_a_team_player, archive_a_team, change_a_team,
    give_a_part, make_a_tournament, tournament_contents, update_a_tournament,
    what_a_tournament_holds,
};
use self::world_ranking_countries::ListedCountries;
use crate::requests::requested_at::{Clock, moment_of};
use crate::serving::admin_page::AdminBuild;
use crate::serving::errors::Failed;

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
    /// a commentary on one, and to add, edit and delete a comment in that, by the commands the site's own pages
    /// send, sent to the mediator the control is laid over the site with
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

    // What the control answers, beneath its prefix. Asked only by a call that carried the token.
    // Each route is written out whole rather than nested under the prefix, since what is handed on
    // is set on the routes as they are, and a router nested inside another keeps its own.
    fn routes(&self, mediator: &Arc<Mediator>) -> Router {
        let routes = [
            self.kept_routes(),
            self.database_access_routes(),
            self.account_routes(mediator),
            self.session_routes(mediator),
            self.tournament_routes(mediator),
            self.tournament_making_routes(mediator),
            self.commentary_routes(mediator),
        ]
        .into_iter()
        .flatten()
        .fold(self.clock_and_counting_routes(), Router::merge);
        // Only where the site has been given the stand-in, so that a site that was not has no
        // address for it, as `account_routes` says.
        let routes = match &self.stand_in {
            Some(stand_in) => routes.merge(reader_check::routes(stand_in)),
            None => routes,
        };
        let routes = match &self.listed_countries {
            Some(listed) => routes.merge(world_ranking_countries::routes(listed)),
            None => routes,
        };
        let routes = routes.merge(world_ranking_players::routes(
            &self.pool,
            &self.clock.clock(),
        ));
        routes
            .method_not_allowed_fallback(hand_on)
            .fallback(hand_on)
    }

    // The control's own: the clock, forgetting, the build, and what signing in and asking for a way
    // back in count.
    fn clock_and_counting_routes(&self) -> Router {
        let (told, set, reset) = (self.clock.clone(), self.clock.clone(), self.clock.clone());
        let put_back = self.clock.clone();
        let (failed_at, asked_at) = (self.clock.clone(), self.clock.clone());
        let (pool, written, counted) = (self.pool.clone(), self.pool.clone(), self.pool.clone());
        let asked = self.pool.clone();
        let (reads, stand_in) = (self.reads.clone(), self.stand_in.clone());
        let listed = self.listed_countries.clone();
        let (named, deployed, built) = (
            Arc::clone(&self.build),
            Arc::clone(&self.build),
            Arc::clone(&self.build),
        );
        Router::new()
            .route(
                &format!("{PREFIX}/clock"),
                get(move || {
                    let now = now(&told.clock());
                    async move { now }
                })
                .post(move |request: Request| set_the_clock(set.clone(), request))
                .delete(move || {
                    let put_back = put_the_clock_back(&put_back);
                    async move { put_back }
                }),
            )
            .route(
                &format!("{PREFIX}/reset"),
                post(move || {
                    forget(
                        pool.clone(),
                        reset.clone(),
                        reads.clone(),
                        stand_in.clone(),
                        listed.clone(),
                        Arc::clone(&built),
                    )
                }),
            )
            // What the site's build is named now, and the site said to have been deployed again,
            // as a deploy would leave it: naming a build the admin open in a browser was not
            // loaded as.
            .route(
                &format!("{PREFIX}/build"),
                get(move || {
                    let named = Arc::clone(&named);
                    async move {
                        (
                            [(CONTENT_TYPE, "application/json; charset=utf-8")],
                            serde_json::json!({ "build": named.named() }).to_string(),
                        )
                    }
                })
                .post(move || {
                    let deployed = Arc::clone(&deployed);
                    async move {
                        deployed.deploy_again();
                        (
                            [(CONTENT_TYPE, "application/json; charset=utf-8")],
                            serde_json::json!({ "build": deployed.named() }).to_string(),
                        )
                    }
                }),
            )
            .route(
                &format!("{PREFIX}/signins/failed"),
                get(move |request: Request| count_failed_sign_ins(counted.clone(), request)).post(
                    move |request: Request| {
                        write_failed_sign_ins(written.clone(), failed_at.clock(), request)
                    },
                ),
            )
            .route(
                &format!("{PREFIX}/askings"),
                post(move |request: Request| {
                    write_askings(asked.clone(), asked_at.clock(), request)
                }),
            )
    }

    // Only where the site has been given what says what a tournament holds.
    fn kept_routes(&self) -> Option<Router> {
        let kept = self.kept.as_ref()?;
        Some({
            let (kept, noted, played) = (Arc::clone(kept), Arc::clone(kept), Arc::clone(kept));
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments/kept"),
                    get(move |request: Request| {
                        what_a_tournament_holds(Arc::clone(&kept), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/notes/kept"),
                    get(move |request: Request| {
                        what_notes_a_tournament_holds(Arc::clone(&noted), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/competitions/kept"),
                    get(move |request: Request| {
                        what_a_competition_holds(Arc::clone(&played), request)
                    }),
                )
        })
    }

    // Only where the site has been given the switch, as for the accounts.
    fn database_access_routes(&self) -> Option<Router> {
        let access = self.database_access.as_ref()?;
        Some({
            let (told, switched) = (Arc::clone(access), Arc::clone(access));
            let switched_at = self.clock.clone();
            Router::new().route(
                &format!("{PREFIX}/database-access"),
                get(move || database_access_told(Arc::clone(&told))).post(
                    move |request: Request| {
                        switch_database_access(Arc::clone(&switched), switched_at.clock(), request)
                    },
                ),
            )
        })
    }

    // Only where the site has been given what accounts are found with, so that a site that was not
    // has no addresses for them, and a call to one is handed on as any other is.
    fn account_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref()?;
        Some({
            let (making, made_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (counting, naming) = (Arc::clone(accounts), Arc::clone(accounts));
            let (giving, linking) = (Arc::clone(accounts), Arc::clone(accounts));
            let (asking, asked_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (forgetting, forgotten_by) = (Arc::clone(accounts), Arc::clone(mediator));
            Router::new()
                .route(
                    &format!("{PREFIX}/accounts"),
                    post(move |request: Request| {
                        make_an_account(Arc::clone(&made_by), Arc::clone(&making), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/count"),
                    get(move |request: Request| count_accounts(Arc::clone(&counting), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/name"),
                    get(move |request: Request| name_an_account(Arc::clone(&naming), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/role"),
                    post(move |request: Request| change_a_role(Arc::clone(&giving), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/google"),
                    post(move |request: Request| {
                        link_a_google_account(Arc::clone(&linking), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/ask-to-forget"),
                    post(move |request: Request| {
                        ask_to_forget(Arc::clone(&asked_by), Arc::clone(&asking), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/forget"),
                    post(move |request: Request| {
                        forget_an_account(
                            Arc::clone(&forgotten_by),
                            Arc::clone(&forgetting),
                            request,
                        )
                    }),
                )
        })
    }

    // The sessions, the ways back in and the emails of the accounts, where `account_routes` are.
    fn session_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref()?;
        Some({
            let queued = Arc::clone(accounts);
            let (checking, way_back_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (writing, written_at) = (Arc::clone(accounts), self.clock.clone());
            let (starting, started_at) = (Arc::clone(accounts), self.clock.clone());
            let (whose, holding) = (Arc::clone(accounts), Arc::clone(accounts));
            let sessions_counted = Arc::clone(accounts);
            Router::new()
                .route(
                    &format!("{PREFIX}/sessions"),
                    post(move |request: Request| {
                        start_a_session(Arc::clone(&starting), started_at.clock(), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/sessions"),
                    get(move |request: Request| {
                        count_sessions(Arc::clone(&sessions_counted), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/sessions/holds"),
                    get(move |request: Request| {
                        whether_sessions_hold(Arc::clone(&holding), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/sessions/account"),
                    get(move |request: Request| account_of_a_session(Arc::clone(&whose), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/way-back"),
                    post(move |request: Request| {
                        ask_for_a_way_back_in(Arc::clone(&way_back_by), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/password"),
                    post(move |request: Request| check_a_password(Arc::clone(&checking), request)),
                )
                .route(
                    &format!("{PREFIX}/emails/written"),
                    post(move |request: Request| {
                        write_emails(Arc::clone(&writing), written_at.clock(), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/emails"),
                    get(move |request: Request| emails_queued(Arc::clone(&queued), request)),
                )
        })
    }

    // Only where the site has been given both what makes tournaments and what finds the accounts
    // they are made as, so that a site that was not has no addresses for them, as
    // `account_routes` says.
    fn tournament_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (teaming, teamed_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (retiring, retired_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (teamed_at, retired_at) = (self.clock.clone(), self.clock.clone());
            let (renaming, renamed_by, renamed_at) = (
                Arc::clone(accounts),
                Arc::clone(mediator),
                self.clock.clone(),
            );
            Router::new()
                .merge(tournament_contents(mediator, accounts, &self.clock))
                .merge(rearranging::routes(mediator, accounts, &self.clock.clock()))
                .route(
                    &format!("{PREFIX}/tournaments/teams"),
                    post(move |request: Request| {
                        add_a_team(
                            Arc::clone(&teamed_by),
                            Arc::clone(&teaming),
                            teamed_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/update"),
                    post(move |request: Request| {
                        change_a_team(
                            Arc::clone(&renamed_by),
                            Arc::clone(&renaming),
                            renamed_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/archive"),
                    post(move |request: Request| {
                        archive_a_team(
                            Arc::clone(&retired_by),
                            Arc::clone(&retiring),
                            retired_at.clock(),
                            request,
                        )
                    }),
                )
        })
    }

    // Making and changing tournaments, and giving their parts, where `tournament_routes` are.
    fn tournament_making_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (creating, created_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (updating, updated_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (created_at, updated_at) = (self.clock.clone(), self.clock.clone());
            let (managing, managed_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (scoring, scored_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (managed_at, scored_at) = (self.clock.clone(), self.clock.clone());
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments"),
                    post(move |request: Request| {
                        make_a_tournament(
                            Arc::clone(&created_by),
                            Arc::clone(&creating),
                            created_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/update"),
                    post(move |request: Request| {
                        update_a_tournament(
                            Arc::clone(&updated_by),
                            Arc::clone(&updating),
                            updated_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/managers"),
                    post(move |request: Request| {
                        give_a_part(
                            Arc::clone(&managed_by),
                            Arc::clone(&managing),
                            managed_at.clock(),
                            Part::Manager,
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/scorers"),
                    post(move |request: Request| {
                        give_a_part(
                            Arc::clone(&scored_by),
                            Arc::clone(&scoring),
                            scored_at.clock(),
                            Part::Scorer,
                            request,
                        )
                    }),
                )
        })
    }

    // Commentaries, their comments, and the players of teams, where `tournament_routes` are.
    fn commentary_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (starting, started_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (adding, added_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (editing, edited_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (deleting, deleted_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let started_at = self.clock.clone();
            let (added_at, edited_at) = (self.clock.clone(), self.clock.clone());
            let deleted_at = self.clock.clone();
            let (joining, joined_by, joined_at) = (
                Arc::clone(accounts),
                Arc::clone(mediator),
                self.clock.clone(),
            );
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments/commentaries"),
                    post(move |request: Request| {
                        start_a_commentary(
                            Arc::clone(&started_by),
                            Arc::clone(&starting),
                            started_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments"),
                    post(move |request: Request| {
                        add_a_comment(
                            Arc::clone(&added_by),
                            Arc::clone(&adding),
                            added_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments/edit"),
                    post(move |request: Request| {
                        edit_a_comment(
                            Arc::clone(&edited_by),
                            Arc::clone(&editing),
                            edited_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments/delete"),
                    post(move |request: Request| {
                        delete_a_comment(
                            Arc::clone(&deleted_by),
                            Arc::clone(&deleting),
                            deleted_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/players"),
                    post(move |request: Request| {
                        add_a_team_player(
                            Arc::clone(&joined_by),
                            Arc::clone(&joining),
                            joined_at.clock(),
                            request,
                        )
                    }),
                )
        })
    }
}

// A call the control has nothing for, handed on to the rest of the site. The rest of the site is
// what the layer put on the call as it reached the control, since the routes are made once and a
// call's way on is its own, and it is taken off again so that the call goes on as it came. The
// router puts nothing else on a call: what it can put there, the route it matched, is left out of
// the features axum is built with (Cargo.toml).
async fn hand_on(mut request: Request) -> Response {
    match request.extensions_mut().remove::<Next>() {
        Some(next) => next.run(request).await,
        // Not reached: the routes are asked only by the layer, which puts the way on there first.
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

// More than a moment could ever be written in. The API's limit on a body, as the event store's
// control has it (test_control/event_store.rs).
const BODY_LIMIT: usize = 1024 * 1024;

// What a call to the control says in its body: read only when it is sent as JSON, and up to that
// site's limit. A body that is not JSON, or is too large, says nothing.
pub(crate) async fn body_of(request: Request) -> Option<Value> {
    let (parts, body) = request.into_parts();
    said_in(&parts.headers, body).await
}

// What `body`, sent with `headers`, says, read as `body_of` reads a call's, for a call whose other
// parts are kept to be handed on.
async fn said_in(headers: &HeaderMap, body: Body) -> Option<Value> {
    let json = headers
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    if !json {
        return None;
    }
    let bytes = to_bytes(body, BODY_LIMIT).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

// A call refused for what it asked, answered with the code alone.
pub(crate) fn refused(code: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": code }).to_string(),
    )
        .into_response()
}

// What the query's field `name` says, as a form's field is written, or nothing where it says none.
pub(crate) fn asked_in(request: &Request, name: &str) -> String {
    field_in(request, name).unwrap_or_default()
}

// What the query's field `name` says, as a form's field is written, where the query has the field,
// even empty.
fn field_in(request: &Request, name: &str) -> Option<String> {
    request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(field, _)| field == name)
            .map(|(_, said)| said.into_owned())
    })
}

// The id of the account the address `"manager"` names in `said`, as it is written, which the
// control sends a command as. An address that is not written, that breaks the rules for one, or
// that has no account, is refused, so that the scenario that named it is told why.
pub(crate) async fn manager_named(
    accounts: &dyn AccountsToControl,
    said: &Value,
) -> Result<String, Failure> {
    let written = needed(said, "manager", "A manager")?;
    let id = accounts
        .account_at(&EmailAddress::new(written).map_err(as_refusal)?)
        .await?
        .ok_or_else(|| {
            Refused::new(
                "TestControl.NoAccount",
                format!("No account for {written}."),
            )
        })?;
    Ok(id.value().to_owned())
}

// What the field `name` of `said` says, as text that is not blank, or refused as `what` being
// needed.
pub(crate) fn needed<'a>(said: &'a Value, name: &str, what: &str) -> Result<&'a str, Failure> {
    said.get(name)
        .and_then(Value::as_str)
        .filter(|written| !written.trim().is_empty())
        .ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotWritable",
                format!("{what} is needed."),
            )) as Failure
        })
}

/// The moment `"at"` names, or the moment the site believes it is where it names none. The harness
/// sends the moment a scenario set up at with every call that makes or changes a tournament, so
/// that what is made is said to have changed exactly then and not a few milliseconds after the
/// clock was set, which a scenario asking what changed since that very moment would see.
///
/// # Panics
///
/// Never in practice: only where a clock reads a moment the site cannot hold, which none does.
pub(crate) fn stamped(said: &Value, clock: &Clock) -> Result<ReadOnlyDate, Failure> {
    let Some(written) = said.get("at").and_then(Value::as_str) else {
        return Ok(moment_of(&clock()));
    };
    written
        .parse::<jiff::Timestamp>()
        .ok()
        .and_then(|moment| ReadOnlyDate::from_millis(moment.as_millisecond()).ok())
        .ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotAMoment",
                "The moment is not one.",
            )) as Failure
        })
}

// What the control made, answered as made, with `told` of it.
pub(crate) fn made_as(told: &Value) -> Response {
    (
        StatusCode::CREATED,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        told.to_string(),
    )
        .into_response()
}

// A request of the control's own, sent once.
fn request_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

// By the machine's clock and not the site's: the link it is confirmed by is good for a time from
// when it was made, and a scenario that has set the site's clock into the past must not find it
// already stale.
fn by_the_machine() -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(
        Timestamp::now().as_millisecond(),
    )?)
}

// A call the control could not carry out for a refusal, answered as the request being wrong, with
// the reason, since a scenario that asked wrongly is told why. A fault of the site's, such as its
// database out of reach, is answered as one, so that it is not read as the scenario's mistake.
pub(crate) fn not_carried_out(failure: Failure) -> Response {
    match failure.downcast_ref::<Refused>() {
        Some(refusal) => wrong_request(refusal.message()),
        None => Failed(failure).into_response(),
    }
}

// A call the control could not carry out, answered as the request being wrong, with the reason.
fn wrong_request(reason: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "message": reason }).to_string(),
    )
        .into_response()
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
