//! The site's test control (`test_control.feature`, SETUP.md section 8.3): what lets the specs of the
//! website alone set up a site they know only by its address. A site is given it by
//! `TEST_CONTROL_TOKEN`, which it refuses to start with over any database the specs did not make
//! (config.rs), and every call to it carries the token, or is answered exactly as an address that
//! is not there would be.
//!
//! It is the one way of changing a running site that is not a reader's, so it is guarded twice, and
//! each guard is enough alone. A site that was not given a token has no control at all: the
//! composition root lays none over it (server.rs), so there is nothing that could answer for one.
//! And a site that was given a token hands a call to the control only when the call carries it.
//!
//! What `testControl.ts` does with a Fastify hook over a plugin of routes is a layer here, as the
//! control of the event store is (`test_control_event_store.rs`): a call without the token goes on to
//! the router as if nothing had seen it, and is answered by whatever the router answers for an
//! address it does not have. A guard inside the control's own routes would have to imitate that
//! answer, and could be told from it the moment the two differed.
//!
//! What the control can do comes with the rule of its feature that says it. So far it can be asked
//! the time the site believes it is, have that time set and put back, be made to forget what the
//! site kept, be told of sign ins that failed and asked how many there were, be told of askings for
//! a way back in, be asked whether an account is there and what it is called, with the making of an
//! account that asking stands on, bring an account over from the old site, give an account a role
//! and take one away, link an account to a Google account, ask an account to forget itself, forget
//! one, give a session for one, say whose a session is, whether the sessions hold a cookie and how
//! many an account has, ask for a way back in to one, say whether a password is an account's, be
//! told of emails written to an account, tell what email the site has queued, put an entry in the
//! server's log, tell the API it may not read the events, which is the control of the event store's
//! to do (`test_control_event_store.rs`), laid beneath this one with it, take down the services the
//! site would otherwise ask, and bring them back, and be told how reCAPTCHA judges and asked what it
//! was asked to judge (`test_control_reader_check.rs`), say which countries the world rankings'
//! lists name (`test_control_world_ranking_countries.rs`), say which players the world rankings hold,
//! archive one, give one another number and tell which they hold
//! (`test_control_world_ranking_players.rs`), turn database access off and on, and say which it is,
//! and make a tournament for an account, on a website or another, change it, archive it and restore
//! it, add players and blocks to it, enter a player in a block, add a game to that and archive one,
//! make somebody a manager or a scorer of it, add a team to it, change that and add a player to it,
//! change a test, move a player in a competition, start a commentary on it, and add, edit and
//! delete a comment in that, and say what a competition holds and what notes a tournament has. What
//! its manager does to what is already there, moving a player, a team, a team's player or a
//! competition, pairing two players, renaming or archiving a team's player, changing what a player
//! carries forward, removing a player from a competition and adding a losers knockout, is the
//! control's too (`test_control_rearranging.rs`). Making a manager or a scorer is sent to the
//! operations the API has on every site (server.rs), as the TypeScript control sends it to the
//! site's own.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::command::Command;
use croquetscores_application::database_access::{
    DatabaseAccess, DatabaseAccessRefused, DatabaseAccessState,
};
use croquetscores_application::failure::{Failure, as_refusal};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::ask_to_forget_account::AskToForgetAccount;
use croquetscores_application::operations::accounts::confirm_email_address::ConfirmEmailAddress;
use croquetscores_application::operations::accounts::forget_account::ForgetAccount;
use croquetscores_application::operations::accounts::register_account::RegisterAccount;
use croquetscores_application::operations::accounts::reset_password::ResetPassword;
use croquetscores_application::operations::accounts::sign_in_with_google::SignInWithGoogle;
use croquetscores_application::operations::commentaries::add_comment::AddComment;
use croquetscores_application::operations::commentaries::delete_comment::DeleteComment;
use croquetscores_application::operations::commentaries::edit_comment::EditComment;
use croquetscores_application::operations::competitions::add_game::{AddGame, GameRequest};
use croquetscores_application::operations::competitions::advantage_scores::{ScoresAsked, Typed};
use croquetscores_application::operations::competitions::archive_game::ArchiveGame;
use croquetscores_application::operations::competitions::enter_player::EnterPlayer;
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayer;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGame;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayer;
use croquetscores_application::operations::tournaments::add_block::{AddBlock, BlockRequest};
use croquetscores_application::operations::tournaments::add_knockout::{
    AddKnockout, KnockoutRequest,
};
use croquetscores_application::operations::tournaments::add_manager::AddManager;
use croquetscores_application::operations::tournaments::add_manager_note::AddManagerNote;
use croquetscores_application::operations::tournaments::add_player::{AddPlayer, PlayerRequest};
use croquetscores_application::operations::tournaments::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::add_swiss::{AddSwiss, SwissRequest};
use croquetscores_application::operations::tournaments::add_team::{AddTeam, TeamRequest};
use croquetscores_application::operations::tournaments::add_team_player::{
    AddTeamPlayer, TeamPlayerRequest,
};
use croquetscores_application::operations::tournaments::add_test::AddTest;
use croquetscores_application::operations::tournaments::archive_competition::ArchiveCompetition;
use croquetscores_application::operations::tournaments::archive_player::ArchivePlayer;
use croquetscores_application::operations::tournaments::archive_team::ArchiveTeam;
use croquetscores_application::operations::tournaments::archive_tournament::ArchiveTournament;
use croquetscores_application::operations::tournaments::change_player_world_ranking_name::ChangePlayerWorldRankingName;
use croquetscores_application::operations::tournaments::create_tournament::CreateTournament;
use croquetscores_application::operations::tournaments::delete_manager_note::DeleteManagerNote;
use croquetscores_application::operations::tournaments::edit_manager_note::EditManagerNote;
use croquetscores_application::operations::tournaments::restore_competition::RestoreCompetition;
use croquetscores_application::operations::tournaments::restore_tournament::RestoreTournament;
use croquetscores_application::operations::tournaments::start_commentary::StartCommentary;
use croquetscores_application::operations::tournaments::test_operations::TestRequest;
use croquetscores_application::operations::tournaments::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::update_player::UpdatePlayer;
use croquetscores_application::operations::tournaments::update_team::UpdateTeam;
use croquetscores_application::operations::tournaments::update_test::UpdateTest;
use croquetscores_application::operations::tournaments::update_tournament::UpdateTournament;
use croquetscores_application::password_hasher::PasswordCheck;
use croquetscores_application::server_log::Severity;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Maybe;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use croquetscores_domain::validation::Code;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgPool};
use subtle::ConstantTimeEq;
use tower::ServiceExt;

use crate::admin_page::AdminBuild;
use crate::errors::Failed;
use crate::requested_at::{Clock, moment_of};
use crate::test_control_event_store::{
    ReadsRefusable, mark_requests_to_the_api, register_test_control_event_store,
};
use crate::test_control_reader_check::{self, StandInReaderCheck};
use crate::test_control_rearranging;
use crate::test_control_world_ranking_countries::{self, ListedCountries};
use crate::test_control_world_ranking_players;

/// The header a call to the test control carries its token in.
pub const TEST_CONTROL_HEADER: &str = "x-test-control";

// Where every call to the control is made, beneath, as the TypeScript site has it.
const PREFIX: &str = "/__test";

/// Whether `headers`, those a call came with, carry the token `expected`.
///
/// Carried once: a call with the header twice is refused, whichever of the two is right, as the
/// TypeScript site refuses one, which Node hands over as the two joined into one.
///
/// Compared in a time that does not depend on how much of it is right, so that how long a refusal
/// takes says nothing of the token. Its length is not hidden, as it is not by the TypeScript
/// site's, since a token long enough not to be guessed is not found by knowing how long it is.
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

/// The time a site with the test control believes it is, which a call to the control can set.
///
/// Held as a distance from the clock beneath it, the machine's, so that the time goes on moving
/// after it has been set, as a clock does, rather than standing still. Clones share the one
/// distance, so the control that sets it and the site that reads it agree.
#[derive(Clone)]
pub struct SettableClock {
    beneath: Clock,
    distance: Arc<Mutex<SignedDuration>>,
}

impl std::fmt::Debug for SettableClock {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettableClock")
            .field("distance", &self.distance())
            .finish_non_exhaustive()
    }
}

impl SettableClock {
    /// A clock reading what `beneath` reads, until it is set.
    #[must_use]
    pub fn over(beneath: Clock) -> Self {
        Self {
            beneath,
            distance: Arc::new(Mutex::new(SignedDuration::ZERO)),
        }
    }

    /// The clock the site is served with, which reads whatever this has been set to as it is read.
    #[must_use]
    pub fn clock(&self) -> Clock {
        let beneath = Arc::clone(&self.beneath);
        let distance = Arc::clone(&self.distance);
        Arc::new(move || {
            let distance = *distance
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            beneath().saturating_add(distance)
        })
    }

    /// How far, in milliseconds, this has been set ahead of the clock beneath it, as it is when
    /// asked, and nothing where it has been set behind it. A clock set behind stamps nothing later
    /// than now, and the control stamps what has to be good by the machine's clock, as an account
    /// it makes is (`by_the_machine`), which is ahead of the site's then: taking the distance as it
    /// was would have refused every account made once a scenario had set the time back, as
    /// home.feature does in every one of its scenarios.
    #[must_use]
    pub fn set_ahead(&self) -> Arc<dyn Fn() -> i64 + Send + Sync> {
        let distance = Arc::clone(&self.distance);
        Arc::new(move || {
            let distance = *distance
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // Held at the end it overflows past, so that a clock set too far back for the count is
            // not read as set too far ahead.
            let millis = distance.as_millis();
            i64::try_from(millis).unwrap_or(if millis < 0 { i64::MIN } else { i64::MAX })
        })
    }

    /// Sets the time to `moment`, from which it goes on.
    pub fn set(&self, moment: Timestamp) {
        let distance = moment.duration_since(self.beneath().timestamp());
        *self.lock() = distance;
    }

    /// Puts the time back to the one beneath it.
    pub fn reset(&self) {
        *self.lock() = SignedDuration::ZERO;
    }

    fn beneath(&self) -> jiff::ZonedDateTime {
        (self.beneath)()
    }

    fn distance(&self) -> SignedDuration {
        *self.lock()
    }

    // A lock poisoned by a panic elsewhere still holds a whole distance, since writing one cannot
    // be stopped halfway, so it is read rather than passed on as a second panic.
    fn lock(&self) -> std::sync::MutexGuard<'_, SignedDuration> {
        self.distance
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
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
    /// has not again when the site forgets what it kept (newerBuild.feature).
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

    /// The control, able from now on to say what a tournament holds, as plain data, by `kept`, as
    /// the TypeScript control says it (`test_control_kept.rs`).
    pub fn say_what_tournaments_hold_with(&mut self, kept: Arc<dyn TournamentsToControl>) {
        self.kept = Some(kept);
    }

    /// The control, able from now on to turn database access off and on by `access`, the switch the
    /// site reads, and to say which it is. Forgetting what the site kept does not turn it on, as it
    /// does not in the TypeScript site, since the switch is kept outside the database: whoever
    /// turned it off turns it on, as the specs of the website alone do before every scenario.
    pub fn switch_database_access_with(&mut self, access: Arc<dyn DatabaseAccess>) {
        self.database_access = Some(access);
    }

    /// The control, able from now on to take down the services the site would otherwise ask, by
    /// `stand_in`, which the site asks in their place, and to put it back as it was when the site
    /// forgets what it kept (`test_control_reader_check.rs`).
    pub fn stand_in_for_services_with(&mut self, stand_in: Arc<StandInReaderCheck>) {
        self.stand_in = Some(stand_in);
    }

    /// The control, able from now on to say which countries the world rankings' lists name, by
    /// `listed`, which the site asks in place of the lists themselves, and to say they name none
    /// again when the site forgets what it kept (`test_control_world_ranking_countries.rs`).
    pub fn list_countries_with(&mut self, listed: Arc<ListedCountries>) {
        self.listed_countries = Some(listed);
    }

    /// The control, able from now on to tell the API it may not read the events, by `reads`, the
    /// store the site is served with, and to let it read them again when the site forgets what it
    /// kept. The control of the event store is laid over the site with it
    /// ([`register_test_control`]), and every request to the API is marked for the store to know
    /// it by (`test_control_event_store.rs`).
    pub fn refuse_reads_with(&mut self, reads: Arc<dyn ReadsRefusable>) {
        self.reads = Some(reads);
    }

    /// The control, able from now on to make an account, to say whether one is there and what it is
    /// called, to give one a role and take it away, to link one to a Google account, to ask one to
    /// forget itself, to ask for a way back in to one, to say whether a password is one's, to be
    /// told of emails written to one, to tell what email the site has queued, and to put an entry
    /// in the server's log, finding and changing what it needs to by `accounts`, as the TypeScript
    /// control's accounts and readers find and change them. An account is made, asked to forget
    /// itself, and asked for a way back in to, by the commands the site's own pages send, sent to
    /// the mediator the control is laid over the site with ([`register_test_control`]), which the
    /// composition root registers their handlers with (server.rs).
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
            Some(stand_in) => routes.merge(test_control_reader_check::routes(stand_in)),
            None => routes,
        };
        let routes = match &self.listed_countries {
            Some(listed) => routes.merge(test_control_world_ranking_countries::routes(listed)),
            None => routes,
        };
        let routes = routes.merge(test_control_world_ranking_players::routes(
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
            let (queued, logging) = (Arc::clone(accounts), Arc::clone(accounts));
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
                .route(
                    &format!("{PREFIX}/log-entries"),
                    post(move |request: Request| add_a_log_entry(Arc::clone(&logging), request)),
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
                .merge(test_control_rearranging::routes(
                    mediator,
                    accounts,
                    &self.clock.clock(),
                ))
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

// The time the site believes it is, as the TypeScript site writes it: in UTC, to the millisecond.
fn now(clock: &Clock) -> Response {
    let now = clock()
        .timestamp()
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "now": now }).to_string(),
    )
        .into_response()
}

// Whether the site may use its database, as the TypeScript site tells it: `{"off": false}`, or
// `{"off": true}` with when it is expected back and the words readers are told, where there are any.
async fn database_access_told(access: Arc<dyn DatabaseAccess>) -> Response {
    let told = match access.current().await {
        DatabaseAccessState::On => serde_json::json!({ "off": false }),
        DatabaseAccessState::Off {
            expected_back_at,
            words,
            ..
        } => {
            let mut told = serde_json::json!({
                "off": true,
                "expectedBackAt": expected_back_at.to_iso_string(),
            });
            if let Some(words) = words {
                told["words"] = Value::from(words);
            }
            told
        }
    };
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        told.to_string(),
    )
        .into_response()
}

// Turns database access on, with `{"off": false}`, or off for a number of minutes from the time the
// site believes it is, with `{"minutes": 30}`, and words for readers where `"words"` gives them, or
// moves the expected return to that many minutes from now where `"move"` is true, as an
// administrator does. A body that says neither is refused as one nothing can be written of, and
// minutes or words the switch will not take are refused with the switch's own code, as the
// TypeScript site refuses them. Answered with an empty object, as that site answers.
async fn switch_database_access(
    access: Arc<dyn DatabaseAccess>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let words = said.get("words").and_then(Value::as_str);
    let now = moment_of(&clock());
    let switched = if said.get("off") == Some(&Value::Bool(false)) {
        access.turn_on().await
    } else if let Some(minutes) = said.get("minutes").and_then(Value::as_f64) {
        if said.get("move") == Some(&Value::Bool(true)) {
            access.move_return(minutes, now, words).await
        } else {
            access.turn_off(minutes, now, words).await
        }
    } else {
        return refused("TestControl.NotWritable");
    };
    match switched {
        Ok(()) => ([(CONTENT_TYPE, "application/json; charset=utf-8")], "{}").into_response(),
        Err(failure) => match failure.downcast_ref::<DatabaseAccessRefused>() {
            Some(refusal) => refused(refusal.code().as_str()),
            None => Failed(failure).into_response(),
        },
    }
}

// More than a moment could ever be written in. The TypeScript site's limit on a body, which is
// Fastify's, as the event store's control has it (test_control_event_store.rs).
const BODY_LIMIT: usize = 1024 * 1024;

// Sets the time to the moment the body names, as `{"now": "2031-03-04T05:06:07Z"}`.
//
// A body that names no moment, or that is not one the site can read, is refused as having none,
// as the TypeScript site refuses a body that has no `now` written as text. So is a body not said to
// be JSON, or too large to be read, which the TypeScript site answers with a failure of Fastify's
// own: either way the call is refused and the clock is not moved. What is taken as a moment is an
// instant written with its offset, which every moment the specs set is. The TypeScript site takes
// whatever JavaScript's `Date` makes something of, which is more than that; that a time that is
// not one, such as "yesterday", is refused is the clock's own rule's to say, and it says it.
async fn set_the_clock(clock: SettableClock, request: Request) -> Response {
    let said = body_of(request).await;
    let Some(Value::String(moment)) = said.as_ref().and_then(|said| said.get("now")) else {
        return refused("TestControl.NowMissing");
    };
    let Ok(moment) = moment.parse::<Timestamp>() else {
        return refused("TestControl.NowNotAMoment");
    };
    clock.set(moment);
    StatusCode::NO_CONTENT.into_response()
}

// Puts the time back to the machine's, from which it goes on, as the TypeScript site does, and
// answers with nothing. Nothing else is put back, as forgetting what the site kept puts it back
// with the rest.
fn put_the_clock_back(clock: &SettableClock) -> Response {
    clock.reset();
    StatusCode::NO_CONTENT.into_response()
}

// What a call to the control says in its body: read only when it is sent as JSON, as the
// TypeScript site reads it, and up to that site's limit. A body that is not JSON, or is too large,
// says nothing.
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

// A call refused for what it asked, answered with the code alone, as the TypeScript site answers.
pub(crate) fn refused(code: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": code }).to_string(),
    )
        .into_response()
}

// Sign ins that failed, said to have happened, which the site counts against its limits on signing
// in: `{"emailAddress": "…", "times": 2, "minutesAgo": 5}` writes that many, that many minutes
// before the time the site believes it is, so that a scenario about a limit need not fail to sign
// in that many times first. They are written as the TypeScript site writes them, straight into the
// table the limits read. A failure is counted against an account's address, in the form it is
// compared in, or against the address of the reader it came from (`"ipAddress"`), which the specs
// of the website alone say of the reader they are; whichever is not said is written as nothing.
//
// A call that does not say how many, how long ago, or against what, is refused as one nothing can
// be written of, as the TypeScript site refuses it. How many and how long ago are whole numbers,
// and how many is not below none, where the TypeScript site takes any number and writes none for
// one below one.
async fn write_failed_sign_ins(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let text = |name: &str| said.get(name).and_then(Value::as_str);
    let (email_address, ip_address) = (text("emailAddress"), text("ipAddress"));
    let (Some(times), Some(minutes_ago)) = (
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    if email_address.is_none() && ip_address.is_none() {
        return refused("TestControl.NotWritable");
    }
    let comparable = match email_address.map(EmailAddress::new).transpose() {
        Ok(address) => address.map_or_default(|address| address.comparable()),
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let Ok(times) = i64::try_from(times) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago.checked_mul(-60).and_then(|seconds| {
        clock()
            .timestamp()
            .checked_add(SignedDuration::from_secs(seconds))
            .ok()
    }) else {
        return refused("TestControl.NotWritable");
    };
    // One statement for however many, so that a scenario that says many is not as many round trips.
    // The moment is handed over as text for Postgres to read, since sqlx is built here without the
    // types it would bind a moment as (Cargo.toml).
    let written = sqlx::query(
        "insert into failed_sign_ins (email_address, ip_address, failed_at) \
         select $1, $2, $3::timestamptz from generate_series(1, $4)",
    )
    .bind(comparable)
    .bind(ip_address.unwrap_or_default())
    .bind(at.to_string())
    .bind(times)
    .execute(&pool)
    .await;
    match written {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// Askings for a way back in, said to have been made, which the site counts against its limit on
// askings from one address: `{"ipAddress": "…", "times": 3, "minutesAgo": 5}` writes that many,
// that many minutes before the time the site believes it is, so that a scenario about the limit
// need not ask that many times first. They are written as the TypeScript site writes them, straight
// into the table the limit reads, as the sign ins that failed are.
//
// A call that does not say from where, how many, or how long ago, is refused as one nothing can be
// written of, as the TypeScript site refuses it. How many and how long ago are whole numbers, and
// how many is not below none, as of the sign ins that failed, where the TypeScript site takes any
// number and writes none for one below one.
async fn write_askings(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let (Some(ip_address), Some(times), Some(minutes_ago)) = (
        said.get("ipAddress").and_then(Value::as_str),
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    let Ok(times) = i64::try_from(times) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago.checked_mul(-60).and_then(|seconds| {
        clock()
            .timestamp()
            .checked_add(SignedDuration::from_secs(seconds))
            .ok()
    }) else {
        return refused("TestControl.NotWritable");
    };
    // One statement for however many, and the moment handed over as text, as the sign ins that
    // failed are written.
    let written = sqlx::query(
        "insert into password_reset_askings (ip_address, asked_at) \
         select $1, $2::timestamptz from generate_series(1, $3)",
    )
    .bind(ip_address)
    .bind(at.to_string())
    .bind(times)
    .execute(&pool)
    .await;
    match written {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// How many sign ins have failed against the address `?emailAddress=…` names, as `{"count": 2}`,
// however long ago, as the TypeScript site counts them.
async fn count_failed_sign_ins(pool: PgPool, request: Request) -> Response {
    let named = address_asked(&request);
    let address = match EmailAddress::new(&named) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let counted: Result<i64, sqlx::Error> =
        sqlx::query_scalar("select count(*) from failed_sign_ins where email_address = $1")
            .bind(address.comparable())
            .fetch_one(&pool)
            .await;
    match counted {
        Ok(count) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": count }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure.into()).into_response(),
    }
}

// The address `?emailAddress=…` names, as a form's field is written, or nothing where it names none.
fn address_asked(request: &Request) -> String {
    asked_in(request, "emailAddress")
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

// An address a scenario wrote wrongly, or did not write, which is the scenario's mistake and not
// a fault of the site's: answered as the request being wrong, with the rule it broke said beside,
// as the TypeScript site's control answers any value it cannot make.
fn not_an_address(broken: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": "TestControl.NotWritable", "message": broken }).to_string(),
    )
        .into_response()
}

/// What the control says what a tournament holds by, as the TypeScript control's `keptOf` says it.
#[async_trait]
pub trait TournamentsToControl: Send + Sync + 'static {
    /// What the tournament whose id is `id` holds, as plain data, or where `name` is given the one
    /// called that, which a scenario that made it through a page knows only by its name; nothing
    /// where there is no such tournament.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the tournaments.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn kept_of(&self, id: &str, name: Option<&str>) -> Result<Option<Value>, Failure>;

    /// What the competition whose id is `id` holds, its players and its games, as plain data;
    /// nothing where there is no such competition.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the competitions.
    async fn competition_of(&self, id: &str) -> Result<Option<Value>, Failure>;

    /// The notes of the tournament whose id is `id`, none of them deleted, each as plain data,
    /// the most recently written first; none where there is no such tournament.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the notes.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn notes_of(&self, id: &str) -> Result<Vec<Value>, Failure>;
}

/// What the test control finds of accounts and their readers, which the composition root answers
/// from what the site keeps (server.rs), so that nothing here names where that is. The server's log
/// is among it, as it is among what the TypeScript control's accounts and readers are given.
#[async_trait]
pub trait AccountsToControl: Send + Sync + 'static {
    /// The account `address` belongs to, where it has one.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts.
    async fn account_at(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure>;

    /// The link in the newest email waiting to be sent to `address`, of the kind `kind` where one
    /// is named, where one carries a link and has not been given up.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the emails.
    async fn newest_link_to(
        &self,
        address: &EmailAddress,
        kind: Option<&str>,
    ) -> Result<Option<String>, Failure>;

    /// A new session for the account `address` belongs to, started at `at`, answered with the id
    /// its browser is to hold as its cookie, or nothing where the address has no account.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts or the sessions.
    async fn start_session(
        &self,
        address: &EmailAddress,
        at: ReadOnlyDate,
    ) -> Result<Option<String>, Failure>;

    /// The account the session a browser holds as the cookie `cookie` belongs to, where it is one
    /// the site keeps, however long ago it was last used.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn account_of_session(&self, cookie: &str) -> Result<Option<AccountId>, Failure>;

    /// Whether anything the site keeps of its sessions holds `cookie` as a browser holds it.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn sessions_hold(&self, cookie: &str) -> Result<bool, Failure>;

    /// How many sessions the site keeps for `account`, however long ago each was last used.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the sessions.
    async fn sessions_of(&self, account: &AccountId) -> Result<u64, Failure>;

    /// The account `address` belongs to, as the site keeps it, where it has one.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts.
    async fn kept_at(&self, address: &EmailAddress) -> Result<Option<AccountAsKept>, Failure>;

    /// Gives the account `address` belongs to `role`, or takes it away, as `change` says, at `at`.
    ///
    /// # Errors
    ///
    /// A refusal where the address has no account, or the account refuses the change, as one
    /// that is forgotten, or not yet confirmed, refuses a role; and the failure of whatever keeps
    /// the accounts.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn change_role(
        &self,
        address: &EmailAddress,
        role: Role,
        change: RoleChange,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Links the account `address` belongs to to the Google account Google knows as `subject`, at
    /// `at`, as signing in with Google would have left it.
    ///
    /// # Errors
    ///
    /// A refusal where the address has no account, or the account refuses the link, as one that is
    /// forgotten, not yet confirmed, or linked to another Google account already refuses it; a
    /// refusal where the Google account is linked to another account already; and the failure of
    /// whatever keeps the accounts.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn link_google_account(
        &self,
        address: &EmailAddress,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Brings an account over from the old site for `address`, called `name`, with `password` as
    /// the old site would have kept it, at `at`, as the import of the old site's accounts brings
    /// one over.
    ///
    /// # Errors
    ///
    /// A refusal where the site has no salt of the old site's, or the name breaks the rules for
    /// one; and the failure of whatever keeps the accounts, or of what hashes the password.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn bring_over(
        &self,
        address: &EmailAddress,
        name: &str,
        password: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Whether `password` is the one the account `address` belongs to has, and whether its hash was
    /// made some older way, or nothing where the address has no account. An account with no
    /// password matches none.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the accounts, or of what checks the password.
    async fn check_password(
        &self,
        address: &EmailAddress,
        password: &str,
    ) -> Result<Option<PasswordCheck>, Failure>;

    /// Records that `times` emails of `kind` were written to `account` at `at`, as the site records
    /// one it writes, against its limit on how many it writes to an account in an hour.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the record of emails written.
    async fn write_emails(
        &self,
        account: &AccountId,
        kind: &str,
        times: u64,
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Every email in the site's queue, oldest first, the ones given up included.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the emails.
    async fn emails_queued(&self) -> Result<Vec<EmailAsQueued>, Failure>;

    /// Puts `entry` in the server's log, as the log keeps a line the server wrote.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the log.
    async fn add_log_entry(&self, entry: &LogEntryToAdd) -> Result<(), Failure>;
}

/// An entry the test control puts in the server's log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntryToAdd {
    /// When it is said to have been written.
    pub written_at: ReadOnlyDate,
    /// How severe it was.
    pub severity: Severity,
    /// What it said.
    pub message: String,
    /// The reference a reader was given for it, where it carries one.
    pub reference: Option<String>,
}

/// What the test control tells of an email the site has queued, as a scenario that follows its
/// link reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAsQueued {
    /// The address it goes to, or nothing where it cannot be opened.
    pub to: Option<String>,
    /// Its kind, such as `Email.ConfirmAddress`.
    pub kind: String,
    /// The link it carries, where it carries one and can be opened.
    pub link: Option<String>,
    /// Whether the site has given up sending it.
    pub given_up: bool,
    /// What fills it, where it can be opened.
    pub fill: Option<BTreeMap<String, String>>,
}

/// Whether a role is given to an account or taken away from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleChange {
    /// The role is given.
    Given,
    /// The role is taken away.
    TakenAway,
}

/// What the test control tells of an account, as its events make it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountAsKept {
    /// The account.
    pub id: AccountId,
    /// What the account is called, or nothing until it is confirmed.
    pub name: Option<String>,
    /// Whether its email address has been shown to be somebody's.
    pub confirmed: bool,
}

// What an account is called, and the password it has, where the scenario has not said: the
// TypeScript control's, the password being one that passes the site's rules for one.
const CALLED: &str = "Sam Someone";
const PASSWORD: &str = "correct horse battery staple";

// The language and the website an account is made from, as the TypeScript control makes it.
const LANGUAGE: &str = "en";
const WEBSITE: &str = "croquetscores.com";

// An account, made as the site makes one: registered, and confirmed by the link the registering
// queued for it, with a name and a password, as `{"emailAddress": "…"}` says. It is called what
// `"name"` says, where that is written and not blank, and is left unconfirmed where `"confirmed"`
// is `false`, as the TypeScript control reads both. Sent as the site's own pages send the commands,
// to its mediator, so that the account is one the site could have: its events kept through the
// store, and what is personal in them sealed with the account's own key.
//
// Where `"fromTheOldSite"` is `true` it is brought over from the old site instead, with the
// password `"password"` says where that is written and not blank, as the import brings one over,
// since no page of the site's makes such an account. It is confirmed whatever `"confirmed"` says,
// since the old site's accounts all were, and the TypeScript control reads it first and nothing
// after. Where `"noPassword"` is `true` instead, it is made the one way the site makes an account
// with no password, by signing in with Google, with an address Google has verified, as the
// TypeScript control reads it second.
//
// What else the TypeScript control's body can say of an account (the password of one made the
// site's way, the roles it holds) comes with the rules that say it. An
// account the site refuses to make is refused with the reason, as the TypeScript control refuses
// it, since a scenario that asked for one wrongly is told why. A fault of the site's, such as its
// database out of reach, is answered as one, where the TypeScript control answers it as a refusal
// too, so that it is not read as the scenario's mistake, as the counting of accounts answers a
// fault.
async fn make_an_account(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let address = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .filter(|address| !address.trim().is_empty());
    let Some(address) = address else {
        return wrong_request("An email address is needed.");
    };
    let to_make = AccountToMake {
        address,
        name: said
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(CALLED),
        password: said
            .get("password")
            .and_then(Value::as_str)
            .filter(|password| !password.trim().is_empty())
            .unwrap_or(PASSWORD),
        confirmed: said.get("confirmed").and_then(Value::as_bool) != Some(false),
        from_the_old_site: said.get("fromTheOldSite").and_then(Value::as_bool) == Some(true),
        no_password: said.get("noPassword").and_then(Value::as_bool) == Some(true),
    };
    match make(&mediator, accounts.as_ref(), &to_make).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What an account a scenario says is there is made as, of what the rules converted so far say.
struct AccountToMake<'a> {
    address: &'a str,
    name: &'a str,
    password: &'a str,
    confirmed: bool,
    from_the_old_site: bool,
    no_password: bool,
}

async fn make(
    mediator: &Mediator,
    accounts: &dyn AccountsToControl,
    to_make: &AccountToMake<'_>,
) -> Result<(), Failure> {
    let address = to_make.address;
    if to_make.from_the_old_site {
        // An address that is not one is the scenario's mistake, refused with its code as the
        // TypeScript control refuses it, and not a fault of the site's. Registering has no such
        // need, since the mediator refuses it by the command's own rules before it is handled.
        return accounts
            .bring_over(
                &EmailAddress::new(address).map_err(as_refusal)?,
                to_make.name,
                to_make.password,
                by_the_machine()?,
            )
            .await;
    }
    if to_make.no_password {
        mediator
            .send(SignInWithGoogle::new(
                format!("google-{address}"),
                address,
                true,
                Some(to_make.name),
                by_the_machine()?,
            ))
            .await?;
        return Ok(());
    }
    mediator
        .send(RegisterAccount::new(
            &request_id(),
            address,
            LANGUAGE,
            WEBSITE,
            by_the_machine()?,
        )?)
        .await?;
    if !to_make.confirmed {
        return Ok(());
    }
    let link = accounts
        .newest_link_to(&EmailAddress::new(address)?, None)
        .await?
        .ok_or_else(|| {
            Refused::new(
                "TestControl.NoLinkQueued",
                format!("No email carrying a link is queued for {address}."),
            )
        })?;
    mediator
        .send(ConfirmEmailAddress::new(
            &request_id(),
            &link,
            to_make.name,
            PASSWORD,
            PASSWORD,
            by_the_machine()?,
        )?)
        .await
}

// A tournament, made as the site's own form makes one, for the account `{"manager": "…"}` names,
// as `{"tournament": {…}}` says it in the form's own words (`tournament_said`), on the website
// `"website"` names by its host. Answered with what the site made, as `{"id": "…", "address":
// "…"}`, as the TypeScript control answers it, so that a scenario can name it afterwards and find
// it where it is. The manager is found first, as the TypeScript control finds it, so that a body
// that says neither is refused for the manager.
//
// Stamped with the moment the site believes it is, as the TypeScript control stamps it, and not
// the machine's, as a page's command is stamped, since nothing it makes is held to a link made by
// the machine's clock, as an account's confirming is.
//
// Made on the website accounts are made on where the body names none, as the TypeScript control
// makes it; a website said as something other than text is taken as not said, as it is there. A
// host that is no website's is refused by the command's own rules. Made at the moment `"at"`
// names, where it names one (`stamped`).
async fn make_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let manager = match manager_named(accounts.as_ref(), &said).await {
        Ok(manager) => manager,
        Err(failure) => return not_carried_out(failure),
    };
    let Some(asked) = tournament_said(&said) else {
        return wrong_request("A tournament is needed.");
    };
    let website = said
        .get("website")
        .and_then(Value::as_str)
        .unwrap_or(WEBSITE);
    let at = match stamped(&said, &clock) {
        Ok(at) => at,
        Err(failure) => return not_carried_out(failure),
    };
    let made = mediator
        .send(CreateTournament::new(manager, website, asked, at))
        .await;
    match made {
        Ok(created) => made_as(&serde_json::json!({
            "id": created.id.value(),
            "address": created.address.to_string(),
        })),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament, changed as the site's own form changes one, to be everything `{"tournament":
// {…}}` says, in the words it is made with (`tournament_said`): the tournament `{"id": "…"}`
// names, by the account `"manager"` names. Answered with nothing, as the TypeScript control
// answers it, and stamped as a tournament is made, at the moment `"at"` names where it names one.
// Its website is not among what is said, since a tournament keeps the one it was made on.
async fn update_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let updated = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        let asked = tournament_said(&said).ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotWritable",
                "A tournament is needed.",
            )) as Failure
        })?;
        mediator
            .send(UpdateTournament::new(
                manager,
                id,
                asked,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match updated.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team added to the tournament `{"tournament": "…"}` names by its id, as `{"team": {…}}` says it
// in the dialog's own words: its `name` and `shortName`, and where it is said the `flag` it flies,
// by the account `"manager"` names. Answered with its id, as `{"id": "…"}`, as the TypeScript
// control answers it, and stamped as a tournament is made. The moment `"at"` names, which that
// control also reads, is read by no scenario converted yet, so it comes with the rules that say
// it, as a tournament's does.
async fn add_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        let team = said.get("team").unwrap_or(&Value::Null);
        let text = |name: &str| team.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddTeam::new(
                manager,
                tournament,
                TeamRequest {
                    name: text("name").unwrap_or_default(),
                    short_name: text("shortName").unwrap_or_default(),
                    flag: text("flag"),
                },
                moment_of(&clock()),
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A player added to the team `{"team": "…"}` names of the tournament `"tournament"` names, each by
// its id, as `{"player": {…}}` says them in the dialog's own words: their `name`, and where it is
// said their `worldRankingName`, by the account `"manager"` names. Answered with their id, as
// `{"id": "…"}`, and stamped, as a team is added.
async fn add_a_team_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        let player = said.get("player").unwrap_or(&Value::Null);
        let text = |name: &str| player.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddTeamPlayer::new(
                manager,
                tournament,
                team,
                TeamPlayerRequest {
                    name: text("name").unwrap_or_default(),
                    world_ranking_name: text("worldRankingName"),
                },
                moment_of(&clock()),
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// Which of the two a call gives, since making a manager and making a scorer are said alike and
// differ only in the command sent, so one route's handler serves both.
#[derive(Clone, Copy)]
enum Part {
    Manager,
    Scorer,
}

// Somebody made a manager or a scorer of the tournament `"tournament"` names, by the email address
// `"emailAddress"` says, as the website's page for a tournament's people asks it, by the account
// `"manager"` names. Answered with nothing, as the TypeScript control answers it, and stamped as a
// tournament is made. The moment `"at"` names, which that control also reads, is read by no
// scenario converted yet, so it comes with the rules that say it, as a tournament's does.
async fn give_a_part(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    part: Part,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let given = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, email_address) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "emailAddress", "An email address")?,
        );
        let at = moment_of(&clock());
        match part {
            Part::Manager => {
                mediator
                    .send(AddManager::new(manager, tournament, email_address, at))
                    .await
            }
            Part::Scorer => {
                mediator
                    .send(AddScorer::new(manager, tournament, email_address, at))
                    .await
            }
        }
    };
    match given.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team changed, as the site's own dialog changes one: the team `"team"` names by its id, of the
// tournament `"tournament"` names, to what `{"details": {…}}` says it is in the dialog's own words,
// its `name`, `shortName` and where it is said its `flag`, by the account `"manager"` names.
// Answered with nothing, as the TypeScript control answers it, and stamped as a tournament is
// changed, at the moment `"at"` names where it names one.
async fn change_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        let details = said.get("details").unwrap_or(&Value::Null);
        let text = |name: &str| details.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(UpdateTeam::new(
                manager,
                tournament,
                team,
                TeamRequest {
                    name: text("name").unwrap_or_default(),
                    short_name: text("shortName").unwrap_or_default(),
                    flag: text("flag"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team archived, as the site's own tab archives one: the team `"team"` names by its id, of the
// tournament `"tournament"` names, by the account `"manager"` names. Answered with nothing, as the
// TypeScript control answers it, and stamped as a tournament is made.
async fn archive_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        mediator
            .send(ArchiveTeam::new(
                manager,
                tournament,
                team,
                moment_of(&clock()),
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What `{"tournament": {…}}` says a tournament is, in the form's own words: its `name`, `starts`,
// `finishes`, `format`, `sport`, `country`, and where they are said its `region`, `subtitle`,
// `levelTestsDrawn`, `national` and `international`; or nothing, where it says no tournament. A
// field said as something other than text is taken as not said, and refused by the command's own
// rules where they ask for it, as the TypeScript control leaves it to them.
fn tournament_said(said: &Value) -> Option<TournamentRequest> {
    let tournament = said.get("tournament").filter(|told| told.is_object())?;
    let text = |name: &str| {
        tournament
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let text_if_said = |name: &str| {
        tournament
            .get(name)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let yes_or_no = |name: &str| tournament.get(name).and_then(Value::as_bool);
    Some(TournamentRequest {
        name: text("name"),
        starts: text("starts"),
        finishes: text("finishes"),
        format: text("format"),
        sport: text("sport"),
        country: text("country"),
        region: text_if_said("region"),
        subtitle: text_if_said("subtitle"),
        level_tests_drawn: yes_or_no("levelTestsDrawn"),
        national: yes_or_no("national"),
        international: yes_or_no("international"),
    })
}

// A commentary, started as the site's own dialog starts one, on the tournament
// `{"tournament": "…"}` names by its id, called what `"title"` says, by the account `"manager"`
// names. Answered with its id, as `{"id": "…"}`, as the TypeScript control answers it, and stamped
// at the moment `"at"` names, as a tournament is made.
async fn start_a_commentary(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let started = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, title) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "title", "A title")?,
        );
        mediator
            .send(StartCommentary::new(
                manager,
                tournament,
                title,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match started.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, added as the site's own commentary page adds one, to the commentary
// `{"commentary": "…"}` names on the tournament `"tournament"` names, both by their ids, saying
// what `"text"` says, by the account `"manager"` names, which has to be the commentary's writer.
// Answered with its id, as `{"id": "…"}`, as the TypeScript control answers it, and stamped at the
// moment `"at"` names, as a tournament is made.
async fn add_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, text) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "text", "A text")?,
        );
        mediator
            .send(AddComment::new(
                manager,
                tournament,
                commentary,
                text,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, edited as the site's own commentary page edits one, to say what `"text"` says: the
// comment `{"comment": "…"}` names in the commentary and on the tournament the body names, as
// adding one names them, by the account `"manager"` names. Answered with nothing, as the
// TypeScript control answers it, and stamped at the moment `"at"` names, as a tournament is made.
async fn edit_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let edited = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, comment, text) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "comment", "A comment")?,
            needed(&said, "text", "A text")?,
        );
        mediator
            .send(EditComment::new(
                manager,
                tournament,
                commentary,
                comment,
                text,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match edited.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A comment, deleted as the site's own commentary page deletes one: the comment the body names, as
// editing one names it, by the account `"manager"` names. Answered with nothing, as the TypeScript
// control answers it, and stamped at the moment `"at"` names, as a tournament is made.
async fn delete_a_comment(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let deleted = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, commentary, comment) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "commentary", "A commentary")?,
            needed(&said, "comment", "A comment")?,
        );
        mediator
            .send(DeleteComment::new(
                manager,
                tournament,
                commentary,
                comment,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match deleted.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What a tournament holds, made and changed by the routes beneath: archiving the tournament; its
// players, blocks, Swisses, knockouts, tests and managers' notes, and editing and deleting a note;
// archiving a player and changing their world ranking name, archiving and restoring a competition;
// the players entered in a block; and its games, each sent as the account `"manager"` names, as the
// site's own dialogs send them, and stamped at the moment `"at"` names, as a tournament is made
// (`stamped`), since which note is the newest is read.
fn tournament_contents(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (archive, player, block) = (with(), with(), with());
    let (swiss, knockout, restore) = (with(), with(), with());
    let (restored, renamed, player_updated) = (with(), with(), with());
    Router::new()
        .route(
            &format!("{PREFIX}/tournaments/players/update"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_updated.clone();
                change_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players/world-ranking-name"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = renamed.clone();
                change_a_world_ranking_name(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/competitions/restore"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = restored.clone();
                restore_a_competition(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = archive.clone();
                archive_a_tournament(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/restore"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = restore.clone();
                restore_a_tournament(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player.clone();
                add_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/blocks"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = block.clone();
                add_a_block(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/swisses"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = swiss.clone();
                add_a_swiss(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/knockouts"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = knockout.clone();
                add_a_knockout(mediator, accounts, clock, request)
            }),
        )
        .merge(tournament_tests_and_notes(mediator, accounts, clock))
}

// A tournament's tests and its managers' notes, and archiving its players and competitions, as `tournament_contents` says.
fn tournament_tests_and_notes(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (noted, note_edited, note_deleted) = (with(), with(), with());
    let (retired, player_retired, tested) = (with(), with(), with());
    let retested = with();
    Router::new()
        .route(
            &format!("{PREFIX}/tournaments/tests"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = tested.clone();
                add_a_test(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/tests/update"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = retested.clone();
                change_a_test(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = noted.clone();
                add_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes/edit"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = note_edited.clone();
                edit_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/notes/delete"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = note_deleted.clone();
                delete_a_note(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_retired.clone();
                archive_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/competitions/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = retired.clone();
                archive_a_competition(mediator, accounts, clock, request)
            }),
        )
        .merge(competition_contents(mediator, accounts, clock))
}

// What a competition holds, made and changed by the routes beneath, as `tournament_contents` says.
fn competition_contents(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (entered, game, archive_game) = (with(), with(), with());
    let (game_withdrawn, player_withdrawn, player_moved) = (with(), with(), with());
    Router::new()
        .route(
            &format!("{PREFIX}/competitions/players"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = entered.clone();
                enter_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = game.clone();
                add_a_game(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = archive_game.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("game", "A game"),
                    ArchiveGame::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games/withdraw"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = game_withdrawn.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("game", "A game"),
                    WithdrawGame::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/players/withdraw"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_withdrawn.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("player", "A player"),
                    WithdrawPlayer::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/players/move"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_moved.clone();
                move_an_entered_player(mediator, accounts, clock, request)
            }),
        )
}

// One of a competition's players moved up or down a place, as its manager moves them: the player
// `"player"` names, in the competition and tournament `"competition"` and `"tournament"` name, the
// way `"direction"` says, by the account `"manager"` names. Answered with nothing, as the
// TypeScript control answers it.
async fn move_an_entered_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let moved = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(MoveCompetitionPlayer::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "competition", "A competition")?,
                needed(&said, "player", "A player")?,
                needed(&said, "direction", "A direction")?,
                None,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match moved.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament archived, as its manager archives it: the tournament `{"id": "…"}` names, by the
// account `"manager"` names. Answered with nothing, as the TypeScript control answers it.
async fn archive_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        mediator
            .send(ArchiveTournament::new(manager, id, stamped(&said, &clock)?))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A Swiss added to the tournament `"tournament"` names, called what `"name"` says, each of its
// matches the best of `"bestOf"`, one where the body says none, as the TypeScript control has it,
// and played by the rules `"rules"` says ([`rules_said`]). Answered with its id, as `{"id": "…"}`.
async fn add_a_swiss(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        mediator
            .send(AddSwiss::new(
                manager,
                tournament,
                SwissRequest {
                    name: name.to_owned(),
                    best_of: said.get("bestOf").and_then(Value::as_f64).unwrap_or(1.0),
                    rules: said.get("rules").and_then(rules_said),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A knockout added to the tournament `"tournament"` names, called what `"name"` says, of `"places"`
// places, four where the body says none, each round the best of the games `"rounds"` says, one
// each of two rounds where it says none, as the TypeScript control has it, played by the rules
// `"rules"` says. With no losers' knockouts, which are added after it. Answered with its id.
async fn add_a_knockout(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        let rounds = said.get("rounds").and_then(Value::as_array).map_or_else(
            || vec![1.0, 1.0],
            |rounds| rounds.iter().filter_map(Value::as_f64).collect(),
        );
        mediator
            .send(AddKnockout::new(
                manager,
                tournament,
                KnockoutRequest {
                    name: name.to_owned(),
                    places: said.get("places").and_then(Value::as_f64).unwrap_or(4.0),
                    rounds,
                    rules: said.get("rules").and_then(rules_said),
                    losers: Vec::new(),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A test between two of the tournament's teams, which is a competition of its own, added to the
// tournament `{"tournament": "…"}` names by its id, by the account `"manager"` names, as
// `{"test": {…}}` says it in the dialog's own words ([`test_said`]). Answered with its id, as
// `{"id": "…"}`, as the TypeScript control answers it.
async fn add_a_test(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        mediator
            .send(AddTest::new(
                manager,
                tournament,
                test_said(said.get("test").unwrap_or(&Value::Null)),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A test changed, as the test's dialog changes one: the test `{"id": "…"}` names by its whole id,
// of the tournament `{"tournament": "…"}` names, to be everything `{"test": {…}}` says, in the
// words it is added with ([`test_said`]), by the account `"manager"` names. Answered with nothing,
// as the TypeScript control answers it, and stamped at the moment `"at"` names, as a test is added.
async fn change_a_test(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, test) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "id", "A test")?,
        );
        mediator
            .send(UpdateTest::new(
                manager,
                tournament,
                test,
                test_said(said.get("test").unwrap_or(&Value::Null)),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What `{"test": {…}}` says a test is, in the dialog's own words: its `firstTeam` and `secondTeam`
// by their whole ids, the days it `starts` and `finishes`, its `expectedMatches` and what each match
// is the `bestOf`, where it is said its `group`, and its `rules` ([`rules_said`]). What is not said
// is refused by the command's own rules where they ask for it.
fn test_said(test: &Value) -> TestRequest {
    let words = |name: &str| test.get(name).and_then(Value::as_str).map(str::to_owned);
    let number = |name: &str| test.get(name).and_then(Value::as_f64).unwrap_or(f64::NAN);
    TestRequest {
        first_team: words("firstTeam"),
        second_team: words("secondTeam"),
        starts: words("starts").unwrap_or_default(),
        finishes: words("finishes").unwrap_or_default(),
        expected_matches: number("expectedMatches"),
        best_of: number("bestOf"),
        group: words("group"),
        rules: test.get("rules").and_then(rules_said),
    }
}

// A player archived, as the players tab archives one: the player `{"player": "…"}` names by
// their id, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing, as the TypeScript control answers it.
async fn archive_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
        );
        mediator
            .send(ArchivePlayer::new(
                manager,
                tournament,
                player,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament archived restored, as its manager restores it: the tournament `{"id": "…"}` names,
// by the account `"manager"` names. Answered with nothing, as the TypeScript control answers it.
async fn restore_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let restored = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        mediator
            .send(RestoreTournament::new(manager, id, stamped(&said, &clock)?))
            .await
    };
    match restored.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A manager's note added to the tournament `{"tournament": "…"}` names by its id, by the account
// `"manager"` names: its `"title"`, and what it says, `"description"`, which is nothing where it
// is not text, as the TypeScript control reads it. Written at the moment `"at"` names, where it
// names one (`stamped`), as the TypeScript control writes it, so that which note is the newest is
// as the scenario set them up. Answered with its id, as `{"id": "…"}`.
async fn add_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(AddManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "title", "A title")?,
                described(&said),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A manager's note edited, as its manager edits it: the note `{"note": "…"}` names by its id, of
// the tournament `{"tournament": "…"}` names, to the `"title"` and the `"description"` the body
// says, read as adding one reads them, by the account `"manager"` names, at the moment `"at"`
// names. Answered with nothing.
async fn edit_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let edited = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(EditManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "note", "A note")?,
                needed(&said, "title", "A title")?,
                described(&said),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match edited.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A manager's note deleted, for good: the note `{"note": "…"}` names by its id, of the tournament
// `{"tournament": "…"}` names, by the account `"manager"` names, at the moment `"at"` names.
// Answered with nothing.
async fn delete_a_note(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let deleted = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(DeleteManagerNote::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "note", "A note")?,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match deleted.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What a note says, as the control is sent it: nothing where it is not text.
fn described(said: &Value) -> &str {
    said.get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

// A player's world ranking name changed, as the player dialog changes it alone: to the name
// `{"name": "…"}` gives, of the player `{"player": "…"}` names, of the tournament
// `{"tournament": "…"}` names, by the account `"manager"` names. Answered with nothing, as the
// TypeScript control answers it.
async fn change_a_world_ranking_name(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
            needed(&said, "name", "A name")?,
        );
        mediator
            .send(ChangePlayerWorldRankingName::new(
                manager,
                tournament,
                player,
                name,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A competition archived, as its manager archives it: the competition `{"competition": "…"}`
// names, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing, as the TypeScript control answers it.
async fn archive_a_competition(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        mediator
            .send(ArchiveCompetition::new(
                manager,
                tournament,
                competition,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A competition restored, as its manager restores it: the competition `{"competition": "…"}`
// names, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing, as the TypeScript control answers it.
async fn restore_a_competition(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let restored = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        mediator
            .send(RestoreCompetition::new(
                manager,
                tournament,
                competition,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match restored.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The rules a competition is made with, as the dialog says them, which the TypeScript control
// passes on as they were sent: whether it is played with handicaps, allows draws, counts to the
// world rankings or is Advantage, each left unsaid where it is not a yes or a no, and its most
// hoops, which a null says there is no most of. Nothing at all where nothing, or a null, is sent.
fn rules_said(rules: &Value) -> Option<CompetitionRulesSaid> {
    let yes_or_no = |name: &str| rules.get(name).and_then(Value::as_bool);
    rules.is_object().then(|| CompetitionRulesSaid {
        handicap: yes_or_no("handicap"),
        draws_allowed: yes_or_no("drawsAllowed"),
        world_rankings: yes_or_no("worldRankings"),
        maximum_hoops: match rules.get("maximumHoops") {
            None => Maybe::Absent,
            Some(Value::Null) => Maybe::Null,
            Some(hoops) => hoops.as_f64().map_or(Maybe::Absent, Maybe::Value),
        },
        advantage: yes_or_no("advantage"),
    })
}

// A player added to the tournament `{"tournament": "…"}` names by its id, who is not yet in any
// competition, as `{"player": {…}}` says them in the dialog's own words: their `name`, and where
// they are said their `representing`, `handicap`, `flag` and `worldRankingName`. Answered with
// their id, as `{"id": "…"}`, as the TypeScript control answers it.
async fn add_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        let player = said.get("player").unwrap_or(&Value::Null);
        let text = |name: &str| player.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddPlayer::new(
                manager,
                tournament,
                PlayerRequest {
                    name: text("name").unwrap_or_default(),
                    representing: text("representing"),
                    handicap: text("handicap"),
                    flag: text("flag"),
                    world_ranking_name: text("worldRankingName"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A player of the tournament `"tournament"` names by its id corrected, as the site's own dialog
// corrects one: the player `"player"` names by their id, said again as `"details"` says, every
// field of them, since a correction says everything. Answered with nothing, as the TypeScript
// control answers it.
async fn change_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
        );
        let details = said.get("details").unwrap_or(&Value::Null);
        let text = |name: &str| details.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(UpdatePlayer::new(
                manager,
                tournament,
                player,
                PlayerRequest {
                    name: text("name").unwrap_or_default(),
                    representing: text("representing"),
                    handicap: text("handicap"),
                    flag: text("flag"),
                    world_ranking_name: text("worldRankingName"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A block added to the tournament `{"tournament": "…"}` names by its id, called what `"name"` says,
// with no players until some are entered. Each of its matches is the best of `"bestOf"` and each
// pair meets `"rounds"` times, one of each where the body says nothing, as the TypeScript control
// has it, and its players level on matches won are told apart as `"tieBreak"` says, where it says.
// It is played by the rules `"rules"` says ([`rules_said`]), and by the tournament's where it says
// none. Answered with its id, as `{"id": "…"}`.
async fn add_a_block(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        let number = |name: &str| said.get(name).and_then(Value::as_f64).unwrap_or(1.0);
        mediator
            .send(AddBlock::new(
                manager,
                tournament,
                BlockRequest {
                    name: name.to_owned(),
                    best_of: number("bestOf"),
                    rounds: number("rounds"),
                    rules: said.get("rules").and_then(rules_said),
                    tie_break: said
                        .get("tieBreak")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// One of the tournament's players, `{"player": "…"}`, entered in the competition `"competition"`
// names, of the tournament `"tournament"` names, each by its id. Answered with the player's id in
// that competition, as `{"id": "…"}`, which is what a game names.
async fn enter_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let entered = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
            needed(&said, "player", "A player")?,
        );
        mediator
            .send(EnterPlayer::new(
                manager,
                tournament,
                competition,
                player,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match entered.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A game added to the competition and the tournament the body names, as entering a player names
// them: won by `"winner"` and lost by `"loser"`, each by their id in the competition, with the
// scores `"winnerScore"` and `"loserScore"` as they were typed, or, in an Advantage competition,
// the hoops each made of their target, `"winnerHoops"` of `"winnerTarget"` and `"loserHoops"` of
// `"loserTarget"`, each a number or as it was typed. Answered with its id, as `{"id": "…"}`.
async fn add_a_game(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        let text = |name: &str| said.get(name).and_then(Value::as_str).map(str::to_owned);
        let typed = |name: &str| match said.get(name) {
            Some(Value::Number(number)) => number.as_f64().map(Typed::Number),
            Some(Value::String(written)) => Some(Typed::Text(written.clone())),
            _ => None,
        };
        mediator
            .send(AddGame::new(
                manager,
                tournament,
                competition,
                GameRequest {
                    winner: text("winner"),
                    loser: text("loser"),
                    scores: ScoresAsked {
                        winner_score: text("winnerScore"),
                        loser_score: text("loserScore"),
                        winner_hoops: typed("winnerHoops"),
                        winner_target: typed("winnerTarget"),
                        loser_hoops: typed("loserHoops"),
                        loser_target: typed("loserTarget"),
                    },
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A game or a player of a competition changed, as its manager changes it from the competition's
// page: archiving or withdrawing a game, which `{"game": "…"}` names by its id, or withdrawing a
// player, which `{"player": "…"}` names by their id in the competition, in the competition and the
// tournament the body names, as entering a player names them, by the account `"manager"` names.
// `named` is which of them the body names and what it is called where it names none, and `command` makes what is sent of the four ids and
// the moment. Answered with nothing, as the TypeScript control answers each.
async fn in_a_competition<C: Command<Answer = ()>>(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
    named: (&str, &str),
    command: fn(String, String, String, String, ReadOnlyDate) -> C,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition, which) = (
            needed(&said, "tournament", "A tournament")?.to_owned(),
            needed(&said, "competition", "A competition")?.to_owned(),
            needed(&said, named.0, named.1)?.to_owned(),
        );
        mediator
            .send(command(
                manager,
                tournament,
                competition,
                which,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The id of the account the address `"manager"` names in `said`, as it is written, which the
// control sends a command as. An address that is not written, that breaks the rules for one, or
// that has no account, is refused, as the TypeScript control refuses each, so that the scenario
// that named it is told why.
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
// needed, as the TypeScript control refuses a field it needs and is not given.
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

/// The moment `"at"` names, as the TypeScript control reads it, or the moment the site believes it
/// is where it names none. The harness sends the moment a scenario set up at with every call that
/// makes or changes a tournament, so that what is made is said to have changed exactly then and not
/// a few milliseconds after the clock was set, which a scenario asking what changed since that very
/// moment would see.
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

// What the control made, answered as made, with `told` of it, as the TypeScript control answers.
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

// By the machine's clock and not the site's, as the TypeScript control makes an account: the link
// it is confirmed by is good for a time from when it was made, and a scenario that has set the
// site's clock into the past must not find it already stale.
fn by_the_machine() -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(
        Timestamp::now().as_millisecond(),
    )?)
}

// A call the control could not carry out for a refusal, answered as the request being wrong, with
// the reason, as the TypeScript control answers it, since a scenario that asked wrongly is told
// why. A fault of the site's, such as its database out of reach, is answered as one, where the
// TypeScript control answers it as a refusal too, so that it is not read as the scenario's mistake.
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

// Whether the site has an account for the address `?emailAddress=…` names, as `{"count": 1}` or
// `{"count": 0}`. An address that breaks the rules for one never had an account, and is counted as
// none, as the TypeScript control counts it. A failure to read the accounts is a failure, where the
// TypeScript control counts that as none too: a fault answered as nothing being there would let a
// scenario that asks whether an account is gone pass on a site that could not tell.
async fn count_accounts(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let found = match EmailAddress::new(&address_asked(&request)) {
        Ok(address) => accounts.account_at(&address).await,
        Err(_) => Ok(None),
    };
    match found {
        Ok(found) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": usize::from(found.is_some()) }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// What the account for the address `?emailAddress=…` names is called, and whether it is confirmed,
// as `{"id": "…", "name": "…", "confirmed": true}`, with a name of `null` for an account not yet
// confirmed, as the TypeScript control tells it. An address that breaks the rules for one is the
// scenario's mistake, answered as the request being wrong, and one with no account is answered as
// not found, with the reason, as the TypeScript control answers both. A failure to read the account
// is a failure.
async fn name_an_account(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let asked = address_asked(&request);
    let address = match EmailAddress::new(&asked) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    match accounts.kept_at(&address).await {
        Ok(Some(account)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({
                "id": account.id.value(),
                "name": account.name,
                "confirmed": account.confirmed,
            })
            .to_string(),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "message": format!("No account for {asked}.") }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// Gives the account for `{"emailAddress": "…"}` the role `"role"` names, as a role is kept, or takes
// it away where `"taken"` is `true`, as the TypeScript control reads both, and answers with nothing
// once it is done. A name that is no role is refused before the address is read, as the TypeScript
// control refuses it, and so is an address that breaks the rules for one, one with no account, and
// an account that refuses the change, each with the reason.
//
// Through the account itself, as the TypeScript control does it, and not by the command an
// administrator gives a role with, since that command is asked by an administrator and the control
// has none to ask it: the change is recorded as made by an account minted for it, which no account
// is. At the machine's time, as the TypeScript control records it, as an account is made.
async fn change_a_role(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let named = said.get("role").and_then(Value::as_str);
    let Some(role) = named.and_then(Role::read) else {
        return wrong_request(&format!("{} is no role.", named.unwrap_or("Nothing")));
    };
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let change = if said.get("taken").and_then(Value::as_bool) == Some(true) {
        RoleChange::TakenAway
    } else {
        RoleChange::Given
    };
    let changed = match by_the_machine() {
        Ok(at) => accounts.change_role(&address, role, change, at).await,
        Err(failure) => Err(failure),
    };
    match changed {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Links the account for `{"emailAddress": "…"}` to the Google account Google knows as `"subject"`,
// as signing in with Google would have left it, and answers with nothing once it is done. An
// address that breaks the rules for one, one with no account, and an account that refuses the link
// are each refused with the reason, as the TypeScript control refuses them, so that a scenario that
// links a second Google account is told the account refused it. A subject that is not written, or
// is blank, is read as nothing, as the TypeScript control reads it: what the control is told to
// link is the scenario's to say.
//
// Through the account itself, as the TypeScript control does it, and not by the command signing in
// with Google sends, since that command asks for what Google said of the reader, which the control
// has none of. At the machine's time, as a role is changed.
async fn link_a_google_account(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let subject = said
        .get("subject")
        .and_then(Value::as_str)
        .filter(|subject| !subject.trim().is_empty())
        .unwrap_or_default();
    let linked = match by_the_machine() {
        Ok(at) => accounts.link_google_account(&address, subject, at).await,
        Err(failure) => Err(failure),
    };
    match linked {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Asks the account for `{"emailAddress": "…"}` to forget itself, as the page for forgetting an
// account asks it, so that the link to confirm it is emailed, and answers with nothing once it is
// asked. An address that breaks the rules for one, and one with no account, are refused with the
// reason, as the TypeScript control refuses them. A refusal of the command's is answered the same
// way, and a fault of the site's as one, as an account is made.
//
// Found by its address first, and then asked by the command the site's own page sends, to the
// mediator, as the TypeScript control asks it, since the command is of the account a reader is
// signed in to and names it by its id. At the machine's time, as an account is made.
async fn ask_to_forget(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let id = match accounts.account_at(&address).await {
        Ok(Some(id)) => id,
        Ok(None) => return wrong_request(&format!("No account for {written}.")),
        Err(failure) => return Failed(failure).into_response(),
    };
    let asked = async {
        mediator
            .send(AskToForgetAccount::new(
                id.value(),
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            ))
            .await
    };
    match asked.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Forgets the account for `{"emailAddress": "…"}`, as forgetting one is done: asked for, and
// confirmed with the link the asking emailed, and answers with nothing once it is forgotten. An
// address that breaks the rules for one, one with no account, and a forgetting the account refuses,
// as the site's last administrator refuses it, are refused with the reason, as the TypeScript
// control refuses them; a fault of the site's is answered as one, as an account is made.
//
// Found by its address first, and then asked and confirmed by the commands the site's own pages
// send, to the mediator, as the TypeScript control does it, with the link of the newest email
// asking to confirm the forgetting, and not merely the newest email, as the TypeScript control
// follows it. At the machine's time, as an account is made, so that the link is not stale to a
// scenario that has set the site's clock into the past.
async fn forget_an_account(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return wrong_request(broken.code().as_str()),
    };
    let forgotten = async {
        let id = accounts.account_at(&address).await?.ok_or_else(|| {
            Refused::new(
                "TestControl.NoAccount",
                format!("No account for {written}."),
            )
        })?;
        mediator
            .send(AskToForgetAccount::new(
                id.value(),
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            ))
            .await?;
        let link = accounts
            .newest_link_to(&address, Some(CONFIRM_FORGETTING))
            .await?
            .ok_or_else(|| {
                Refused::new(
                    "TestControl.NoLinkQueued",
                    format!("No email carrying a link is queued for {written}."),
                )
            })?;
        mediator
            .send(ForgetAccount::new(&link, id.value(), by_the_machine()?))
            .await
    };
    match forgotten.await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The kind of the email that asks for an account's forgetting to be confirmed.
const CONFIRM_FORGETTING: &str = "Email.ConfirmForgetting";

// A session for the account for `{"emailAddress": "…"}`, which a browser holds as its cookie,
// answered as `{"session": "…"}` once it is started, as the TypeScript control answers it. Started
// at the site's time, as the TypeScript control starts it, and not the machine's: a session is
// used by the site's clock, and one started by another would be stale, or not yet started, to a
// scenario that has set it.
//
// An address with no account is answered as an address that is not there, which the TypeScript
// control answers with that status and a reason beside it. The answer is handed on to the rest of
// the site instead, so that it is the site's own page for an address that is not there, since the
// step that says so here holds the answer to the whole of that page (test_control.steps.rs), and
// not to its status alone. An address that breaks the rules for one has no account either, and is
// answered the same way; a fault of the site's is answered as one.
async fn start_a_session(
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let started = match EmailAddress::new(written) {
        Ok(address) => match ReadOnlyDate::from_millis(clock().timestamp().as_millisecond()) {
            Ok(at) => accounts.start_session(&address, at).await,
            Err(failure) => Err(failure.into()),
        },
        Err(_) => Ok(None),
    };
    match started {
        Ok(Some(session)) => (
            StatusCode::CREATED,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "session": session }).to_string(),
        )
            .into_response(),
        Ok(None) => hand_on(Request::from_parts(parts, Body::empty())).await,
        Err(failure) => Failed(failure).into_response(),
    }
}

// How many sessions an account has, as `{"count": 0}`, as the TypeScript control tells it, as a
// scenario about signing out asks. The account is named by `?accountId=…` where that field is
// given, even empty, as the TypeScript control reads it, since a forgotten account still has its
// id when its address no longer finds it; and otherwise by `?emailAddress=…`. An address with no
// account is answered as not found, with `TestControl.NoAccount`, as the TypeScript control answers
// it, and an id with no account has no sessions, and is counted as none. An address or an id that
// cannot be read as one is the scenario's mistake, answered as the request being wrong, with the
// rule it broke, as counting the failures to sign in answers an address. A failure to read the
// accounts or the sessions is a failure.
async fn count_sessions(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let account = if let Some(id) = field_in(&request, "accountId") {
        match AccountId::from_str(&id) {
            Ok(account) => account,
            Err(broken) => return not_an_address(broken.code()),
        }
    } else {
        let address = match EmailAddress::new(&address_asked(&request)) {
            Ok(address) => address,
            Err(broken) => return not_an_address(broken.code().as_str()),
        };
        match accounts.account_at(&address).await {
            Ok(Some(account)) => account,
            Ok(None) => return no_account(),
            Err(failure) => return Failed(failure).into_response(),
        }
    };
    match accounts.sessions_of(&account).await {
        Ok(count) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "count": count }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// Whether what the site keeps of its sessions holds the cookie `?cookie=…` as it is, as
// `{"holds": true}` or `{"holds": false}`, as the TypeScript control tells it, which ought always
// to be the second: the site keeps a hash of it, so that
// what is kept is not what is sent. A failure to read the sessions is a failure.
// What the tournament `?id=…` names holds, or where no id is given the one `?name=…` names, as
// plain data, as the TypeScript control says it; refused as `TestControl.NoTournament` where there
// is no such tournament. A failure to read it is a failure.
async fn what_a_tournament_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    let (id, name) = (asked_in(&request, "id"), asked_in(&request, "name"));
    let name = (id.is_empty() && !name.is_empty()).then_some(name.as_str());
    match kept.kept_of(&id, name).await {
        Ok(Some(plain)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            plain.to_string(),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "code": "TestControl.NoTournament" }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// The notes of the tournament `?id=…` names, as a list of `{"title": "…", "description": "…"}`, as
// the TypeScript control tells them: none where it names no tournament. A failure to read them is
// a failure.
async fn what_notes_a_tournament_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    match kept.notes_of(&asked_in(&request, "id")).await {
        Ok(notes) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            Value::from(notes).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// What the competition `?id=…` names holds, its players and its games, as plain data, as the
// TypeScript control tells it: one nobody has entered or played in has kept nothing yet, and is
// told as holding nothing. A failure to read it is a failure.
async fn what_a_competition_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    match kept.competition_of(&asked_in(&request, "id")).await {
        Ok(plain) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            plain
                .unwrap_or_else(|| serde_json::json!({ "players": [], "games": [] }))
                .to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

async fn whether_sessions_hold(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let cookie = asked_in(&request, "cookie");
    match accounts.sessions_hold(&cookie).await {
        Ok(holds) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "holds": holds }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// The account the session the cookie `?cookie=…` names belongs to, as the browser holds it, as
// `{"accountId": "…"}`, or `{"accountId": null}` where it is no session the site keeps, as the
// TypeScript control tells it. A failure to read the sessions is a failure.
async fn account_of_a_session(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let cookie = asked_in(&request, "cookie");
    match accounts.account_of_session(&cookie).await {
        Ok(account) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "accountId": account.as_ref().map(AccountId::value) }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// Asks for a way back in to the account for `{"emailAddress": "…"}`, as the page for a forgotten
// password asks for one, so that the link to set a new password is emailed, and answers with
// nothing once it is asked. The address is sent as it was written, as the page sends what was typed,
// so an address that breaks the rules for one is refused by the command, with the reason, as the
// TypeScript control refuses it; and one with no account is answered as the page answers it, by an
// email that says so, which is the command's to write. A fault of the site's is answered as one,
// as an account is made.
//
// At the machine's time, as an account is made, so that the link is not stale to a scenario that
// has set the site's clock into the past.
async fn ask_for_a_way_back_in(mediator: Arc<Mediator>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let asked = async {
        mediator
            .send(ResetPassword::new(
                &request_id(),
                written,
                LANGUAGE,
                WEBSITE,
                by_the_machine()?,
            )?)
            .await
    };
    match asked.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Whether `{"password": "…"}` is the password of the account for `{"emailAddress": "…"}`, and
// whether its hash was made some older way and is to be made again, as `{"matches": true, "remake":
// false}`, as the TypeScript control tells it. An address with no account, or a call that names no
// password, is answered as not found, as the TypeScript control answers both. So is an address that
// breaks the rules for one, which has no account, where the TypeScript control fails. A failure to
// read the account, or to check the password, is a failure.
async fn check_a_password(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (Ok(address), Some(password)) = (
        EmailAddress::new(written),
        said.get("password").and_then(Value::as_str),
    ) else {
        return no_account();
    };
    match accounts.check_password(&address, password).await {
        Ok(Some(checked)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "matches": checked.matches, "remake": checked.remake }).to_string(),
        )
            .into_response(),
        Ok(None) => no_account(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// An entry of the server's log, as the logger keeps a line: `{"severity": "Error", "message": "…",
// "writtenAt": "…"}`, with a `"reference"` where it carries one, so that a scenario about reading
// the log need not make the site fail first. A call that does not say what it said, when, or at a
// severity the log writes in, is refused as one nothing can be written of, as the TypeScript site
// refuses it. When is a moment with its offset, as "2031-03-04T05:06:07Z", which is narrower than
// what the TypeScript control reads with `new Date`: a moment without one would be read in the
// zone of whatever machine runs the site, and say something different on each. A severity is named as the log names it, and only so: a name that is not one is
// refused rather than read as the nearest, since a scenario that named it meant something else.
async fn add_a_log_entry(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let text = |name: &str| said.get(name).and_then(Value::as_str);
    let written_at = text("writtenAt")
        .and_then(|at| at.parse::<Timestamp>().ok())
        .and_then(|at| ReadOnlyDate::from_millis(at.as_millisecond()).ok());
    let (Some(severity), Some(message), Some(written_at)) = (
        text("severity").and_then(|named| named.parse::<Severity>().ok()),
        text("message"),
        written_at,
    ) else {
        return refused("TestControl.NotWritable");
    };
    let entry = LogEntryToAdd {
        written_at,
        severity,
        message: message.to_owned(),
        reference: text("reference").map(str::to_owned),
    };
    match accounts.add_log_entry(&entry).await {
        Ok(()) => (
            StatusCode::CREATED,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            "{}",
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// A call about an account there is none of, answered with the code alone, as the TypeScript
// control answers it.
fn no_account() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "code": "TestControl.NoAccount" }).to_string(),
    )
        .into_response()
}

// Emails said to have been written to the account for `{"emailAddress": "…"}`, which the site
// counts against its limit on how many it writes to an account in an hour: `{"kind": "…", "times":
// 3, "minutesAgo": 5}` records that many of that kind, that many minutes before the time the site
// believes it is, so that a scenario about the limit need not have that many written first. They
// are recorded as the site records an email it writes to the account, by what the site keeps them
// with, so that the limit counts them as it counts those.
//
// An address with no account, and a call that does not say what kind, how many, or how long ago, are
// refused as one nothing can be written of, as the TypeScript control refuses them. So is an address
// that breaks the rules for one, with the rule it broke beside, where the TypeScript control fails.
// How many and how long ago are whole numbers, and how many is not below none, as of the sign ins
// that failed, where the TypeScript control takes any number and writes none for one below one. A
// failure to find the account, or to record the emails, is a failure.
async fn write_emails(
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let written = said
        .get("emailAddress")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let address = match EmailAddress::new(written) {
        Ok(address) => address,
        Err(broken) => return not_an_address(broken.code().as_str()),
    };
    let (Some(kind), Some(times), Some(minutes_ago)) = (
        said.get("kind").and_then(Value::as_str),
        said.get("times").and_then(Value::as_u64),
        said.get("minutesAgo").and_then(Value::as_i64),
    ) else {
        return refused("TestControl.NotWritable");
    };
    let Some(at) = minutes_ago
        .checked_mul(-60)
        .and_then(|seconds| {
            clock()
                .timestamp()
                .checked_add(SignedDuration::from_secs(seconds))
                .ok()
        })
        .and_then(|at| ReadOnlyDate::from_millis(at.as_millisecond()).ok())
    else {
        return refused("TestControl.NotWritable");
    };
    let account = match accounts.account_at(&address).await {
        Ok(Some(account)) => account,
        Ok(None) => return refused("TestControl.NotWritable"),
        Err(failure) => return Failed(failure).into_response(),
    };
    match accounts.write_emails(&account, kind, times, at).await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

// What the site has queued, oldest first, as `{"emails": [{"to": "…", "kind": "…", "link": "…",
// "givenUp": false, "fill": {…}}]}`, with what an email does not have left out, as the TypeScript
// control writes it. Only those to the address `?to=…` names, written as it was queued, where the
// call names one, and every one where it does not, as the TypeScript control tells them. A failure
// to read the queue is a failure.
async fn emails_queued(accounts: Arc<dyn AccountsToControl>, request: Request) -> Response {
    let to = request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == "to")
            .map(|(_, address)| address.into_owned())
    });
    let queued = match accounts.emails_queued().await {
        Ok(queued) => queued,
        Err(failure) => return Failed(failure).into_response(),
    };
    let emails: Vec<Value> = queued
        .into_iter()
        .filter(|email| to.is_none() || email.to == to)
        .map(|email| {
            let mut told = serde_json::Map::new();
            if let Some(to) = email.to {
                told.insert("to".to_owned(), Value::String(to));
            }
            told.insert("kind".to_owned(), Value::String(email.kind));
            if let Some(link) = email.link {
                told.insert("link".to_owned(), Value::String(link));
            }
            told.insert("givenUp".to_owned(), Value::Bool(email.given_up));
            if let Some(fill) = email.fill {
                let fill = fill
                    .into_iter()
                    .map(|(name, value)| (name, Value::String(value)));
                told.insert("fill".to_owned(), Value::Object(fill.collect()));
            }
            Value::Object(told)
        })
        .collect();
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "emails": emails }).to_string(),
    )
        .into_response()
}

// Forgets what the site kept, then puts the clock back, the stand-in for the services back as it
// was made, the world rankings' lists back to naming no country, the build back to the one the
// admin was built to, and lets the API read the events again, in that order, as the TypeScript
// site does: a scenario begins by having the site forget what the last one left, the time it set,
// the services it took down, the countries it listed, the deploy it said happened and what it
// refused included. What else the TypeScript site puts back with them
// (its `onReset`) is what other parts of its control can change, which come to this one with the
// rules that say them.
async fn forget(
    pool: PgPool,
    clock: SettableClock,
    reads: Option<Arc<dyn ReadsRefusable>>,
    stand_in: Option<Arc<StandInReaderCheck>>,
    listed: Option<Arc<ListedCountries>>,
    build: Arc<AdminBuild>,
) -> Response {
    if let Err(failure) = forget_everything(&pool).await {
        return Failed(failure).into_response();
    }
    clock.reset();
    if let Some(stand_in) = stand_in {
        stand_in.reset();
    }
    if let Some(listed) = listed {
        listed.reset();
    }
    build.forget_deploying_again();
    if let Some(reads) = reads {
        reads.refuse(false);
    }
    StatusCode::NO_CONTENT.into_response()
}

// What a scenario leaves behind and the next must not find: everything the site keeps, but for the
// record of which migrations were run, without which the next start would run them again, and the
// help's search index, which is a copy of files and is not made again for each scenario.
const KEPT_ACROSS_SCENARIOS: [&str; 3] = [
    "schema_migrations",
    "help_search_pages",
    "help_search_state",
];

// Left alone as well, and here on purpose where the TypeScript site is not: a table whose name
// begins with `import` is what the import from the old sites keeps, and is never emptied, by
// anything but the import (AI.md section 9). The TypeScript site's forgetting empties them with the
// rest; that is said of it in the pull request that brought this, and left for whoever looks after
// the TypeScript site.
const NEVER_TOUCHED: &str = "import";

// Whether the table called `name` is emptied when the site forgets.
fn forgotten(name: &str) -> bool {
    !KEPT_ACROSS_SCENARIOS.contains(&name) && !name.starts_with(NEVER_TOUCHED)
}

// Only a site given the token has a control to ask this of, and a site refuses a token over any
// database the specs did not make (config.rs), so the database emptied here is one the specs made.
//
// Every name is one Postgres gave, read from pg_tables, and is quoted as a name is, so nothing
// written by a caller reaches the statement. One statement, so that no table waits on another's
// foreign key. Without the cascade the TypeScript site asks for: every table the forgetting empties
// is in the statement already, so a cascade could only reach a table it leaves alone, such as one
// the import keeps, and a statement that would have to empty one of those fails instead.
async fn forget_everything(pool: &PgPool) -> Result<(), Failure> {
    let names: Vec<String> =
        sqlx::query_scalar("select tablename::text from pg_tables where schemaname = 'public'")
            .fetch_all(pool)
            .await?;
    let tables: Vec<String> = names
        .iter()
        .filter(|name| forgotten(name))
        .map(|name| format!("public.\"{}\"", name.replace('"', "\"\"")))
        .collect();
    if tables.is_empty() {
        return Ok(());
    }
    let truncate = format!("truncate {} restart identity", tables.join(", "));
    sqlx::query(AssertSqlSafe(truncate)).execute(pool).await?;
    Ok(())
}

/// The router given, with `control` laid over it: a call beneath the control's prefix that carries
/// its token, to an address and in a way the control answers, is answered by the control, and every
/// other request goes on to the router as it would have without it. Laid over the router once its
/// routes are on it, since a layer covers only the routes already there.
///
/// A call the control has nothing for is handed on even when it carries the token, so that it is
/// answered as an address that is not there is, and so that another part of the control laid
/// beneath this one, as the control of the event store is (`test_control_event_store.rs`), is
/// reached whichever order the two are laid in. That covers a call to one of its addresses in a
/// way it does not answer, which the router alone would answer as one it does not allow, and the
/// TypeScript site answers as an address that is not there.
///
/// What the control makes is sent to `mediator`, the one the site's routes send to, so that it is
/// made as a page of the site would make it.
///
/// Where the control has been given a store whose reads can be refused, the control of the event
/// store is laid beneath it, answering to the same token, and every request to the API is marked
/// beneath that, as the TypeScript site registers both for a site with the control.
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
