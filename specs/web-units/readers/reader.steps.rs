//! The steps of `reader.feature`, carried out against `src/crates/web/src/readers/reader.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
use crate::scenario_reader;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap, HeaderValue};
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;
use croquetscores_web::readers::reader::{
    NobodySignedIn, Reader, ReaderNotFound, SignedInReader, has_password, is_administrator,
    know_the_reader, reader_known, reader_of, signed_in,
};
use cucumber::{World, given, then, when};
use tower::ServiceExt;

use scenario_reader::{ReaderTheScenariosSet, signed_in as signed_in_cookies, somebody};

/// What the way of telling that says something back says, as a renewed session would.
const SAID_BACK: &str = "session=renewed";
/// What the page that sets a cookie of its own sets, as choosing a theme would.
const ITS_OWN: &str = "theme=dark";
/// What the page that takes away the session cookie sets, as signing out would.
const TAKEN_AWAY: &str = "session=; Max-Age=0";

/// The ways of telling a scenario can give the site.
#[derive(Debug, Clone, Copy, Default)]
enum WayOfTelling {
    #[default]
    TheScenarios,
    Nothing,
    Administrator,
    Counting,
    SayingBack,
    Unreachable,
    Failing,
}

/// What a page found its reader to be, or what the answer said of the reader where no page was
/// shown.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a fact of the reader the page or the answer tells on its own"
)]
#[derive(Debug, Clone)]
struct Seen {
    account: Option<AccountId>,
    signed_in: bool,
    has_password: bool,
    is_administrator: bool,
    known: bool,
}

impl Seen {
    fn of(extensions: &Extensions) -> Self {
        Self {
            account: reader_of(extensions),
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            is_administrator: is_administrator(extensions),
            known: reader_known(extensions),
        }
    }
}

/// How the site is told who is reading, the reader's cookies, and what the page and the answer
/// found the reader to be.
#[derive(Debug, Default, World)]
struct Asking {
    telling: WayOfTelling,
    signed_in: bool,
    without_password: bool,
    asked: Arc<AtomicUsize>,
    page: Arc<Mutex<Option<Seen>>>,
    answer: Option<Response>,
}

/// Says the reader is an administrator, which the way the scenarios set cannot.
struct SaysAdministrator;

#[async_trait]
impl Reader for SaysAdministrator {
    async fn reader_of(
        &self,
        _asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        Ok(Some(SignedInReader {
            account: AccountId::mint(),
            has_password: true,
            is_administrator: true,
        }))
    }
}

/// Counts how often it is asked, and says nobody is signed in.
struct Counting(Arc<AtomicUsize>);

#[async_trait]
impl Reader for Counting {
    async fn reader_of(
        &self,
        _asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    }
}

/// Says something back to the browser, as reading a session that is renewed each time does.
struct SayingBack;

#[async_trait]
impl Reader for SayingBack {
    async fn reader_of(
        &self,
        _asked: &Parts,
        said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        said_back.insert(SET_COOKIE, HeaderValue::from_static(SAID_BACK));
        Ok(None)
    }
}

/// Fails with the refusal `code`, as reading a session does where the database is out of reach.
struct Failing(&'static str);

#[async_trait]
impl Reader for Failing {
    async fn reader_of(
        &self,
        _asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        Err(Box::new(Refused::new(
            self.0,
            "The spec's way of telling failed.",
        )))
    }
}

fn the_way(world: &Asking) -> Arc<dyn Reader> {
    match world.telling {
        WayOfTelling::TheScenarios => Arc::new(ReaderTheScenariosSet),
        WayOfTelling::Nothing => Arc::new(NobodySignedIn),
        WayOfTelling::Administrator => Arc::new(SaysAdministrator),
        WayOfTelling::Counting => Arc::new(Counting(Arc::clone(&world.asked))),
        WayOfTelling::SayingBack => Arc::new(SayingBack),
        WayOfTelling::Unreachable => Arc::new(Failing(DATABASE_UNREACHABLE)),
        WayOfTelling::Failing => Arc::new(Failing("Spec.Failed")),
    }
}

/// A router with the one thing under test and the pages the scenarios ask for, rather than the
/// whole site: who the reader is does not depend on what a page holds. Each page keeps what it
/// found its reader to be, and the second asks twice. It is asked in process, so no socket is
/// opened.
async fn asked(world: &mut Asking, address: &str) {
    let once = Arc::clone(&world.page);
    let twice = Arc::clone(&world.page);
    let pages = Router::new()
        .route(
            "/",
            get(move |request: Request| async move {
                *once.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(Seen::of(request.extensions()));
            }),
        )
        .route(
            "/sets-its-own-cookie",
            get(|| async { [(SET_COOKIE, HeaderValue::from_static(ITS_OWN))] }),
        )
        .route(
            "/takes-the-session-away",
            get(|| async { [(SET_COOKIE, HeaderValue::from_static(TAKEN_AWAY))] }),
        )
        .route(
            "/asks-twice",
            get(move |request: Request| async move {
                let _first = Seen::of(request.extensions());
                *twice.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(Seen::of(request.extensions()));
            }),
        );
    let router = know_the_reader(pages, the_way(world));
    let mut request = Request::get(address);
    if world.signed_in {
        request = request.header(COOKIE, signed_in_cookies(world.without_password));
    }
    let request = request
        .body(Body::empty())
        .expect("The request could not be made.");
    let answer = router
        .oneshot(request)
        .await
        .expect("A router does not fail to answer.");
    world.answer = Some(answer);
}

/// What the site answered the reader's request with.
///
/// # Panics
///
/// Where nothing has been asked for.
fn answer(world: &Asking) -> &Response {
    world.answer.as_ref().expect("Nothing has been asked for.")
}

fn page(world: &Asking) -> Option<Seen> {
    world
        .page
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// What the page found its reader to be, or, where no page was shown, what the answer says of
/// the reader for whatever answers the failure.
///
/// # Panics
///
/// Where no page was shown and nothing has been asked for.
fn seen(world: &Asking) -> Seen {
    page(world).unwrap_or_else(|| Seen::of(answer(world).extensions()))
}

#[given(expr = "the site is told who is reading by what the scenarios set")]
fn told_by_what_the_scenarios_set(world: &mut Asking) {
    world.telling = WayOfTelling::TheScenarios;
}

#[given(expr = "the site is told who is reading by nothing")]
fn told_by_nothing(world: &mut Asking) {
    world.telling = WayOfTelling::Nothing;
}

#[given(
    expr = "the site is told who is reading by a way of telling that says the reader is an administrator"
)]
fn told_by_one_saying_administrator(world: &mut Asking) {
    world.telling = WayOfTelling::Administrator;
}

#[given(
    expr = "the site is told who is reading by a way of telling that counts how often it is asked"
)]
fn told_by_one_counting(world: &mut Asking) {
    world.telling = WayOfTelling::Counting;
}

#[given(
    expr = "the site is told who is reading by a way of telling that says something back to the browser"
)]
fn told_by_one_saying_back(world: &mut Asking) {
    world.telling = WayOfTelling::SayingBack;
}

#[given(
    expr = "the site is told who is reading by a way of telling that cannot reach the database"
)]
fn told_by_one_unreachable(world: &mut Asking) {
    world.telling = WayOfTelling::Unreachable;
}

#[given(expr = "the site is told who is reading by a way of telling that fails")]
fn told_by_one_failing(world: &mut Asking) {
    world.telling = WayOfTelling::Failing;
}

#[given(expr = "the reader is signed in")]
fn the_reader_is_signed_in(world: &mut Asking) {
    world.signed_in = true;
}

#[given(expr = "the reader's account is said to have no password")]
fn the_readers_account_has_no_password(world: &mut Asking) {
    world.without_password = true;
}

#[when(expr = "a reader asks for a page")]
async fn a_reader_asks_for_a_page(world: &mut Asking) {
    asked(world, "/").await;
}

#[when(expr = "a reader asks for a page that sets a cookie of its own")]
async fn a_reader_asks_for_a_page_setting_its_own_cookie(world: &mut Asking) {
    asked(world, "/sets-its-own-cookie").await;
}

#[when(expr = "a reader asks for a page that takes away the session cookie")]
async fn a_reader_asks_for_a_page_taking_the_session_away(world: &mut Asking) {
    asked(world, "/takes-the-session-away").await;
}

#[when(expr = "a reader asks for a page that asks who its reader is twice")]
async fn a_reader_asks_for_a_page_asking_twice(world: &mut Asking) {
    asked(world, "/asks-twice").await;
}

/// Checks the answer says the reader is signed in to the scenarios' own account.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer says another account or none.
#[then(expr = "the answer says the reader is signed in to the scenarios' own account")]
fn the_answer_says_the_scenarios_account(world: &mut Asking) {
    assert_eq!(reader_of(answer(world).extensions()), Some(somebody()));
}

/// Checks the reader was found not to be signed in.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is signed in.
#[then(expr = "the reader is not signed in")]
fn not_signed_in(world: &mut Asking) {
    assert!(!seen(world).signed_in, "The reader is signed in.");
}

/// Checks the reader was found to be signed in.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is not signed in.
#[then(expr = "the reader is signed in")]
fn is_signed_in(world: &mut Asking) {
    assert!(seen(world).signed_in, "The reader is not signed in.");
}

/// Checks the reader was found to be signed in to no account.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is signed in to an account.
#[then(expr = "the reader is signed in to no account")]
fn signed_in_to_no_account(world: &mut Asking) {
    assert_eq!(seen(world).account, None);
}

/// Checks the reader was found to be signed in to the scenarios' own account.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is signed in to another account or none.
#[then(expr = "the reader is signed in to the scenarios' own account")]
fn signed_in_to_the_scenarios_account(world: &mut Asking) {
    assert_eq!(seen(world).account, Some(somebody()));
}

/// Checks the site found out who the reader is.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is not known.
#[then(expr = "the reader is known")]
fn the_reader_is_known(world: &mut Asking) {
    assert!(seen(world).known, "The reader is not known.");
}

/// Checks the site did not find out who the reader is.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is known.
#[then(expr = "the reader is not known")]
fn the_reader_is_not_known(world: &mut Asking) {
    assert!(!seen(world).known, "The reader is known.");
}

/// Checks the reader's account was found to have a password.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader has no password.
#[then(expr = "the reader has a password")]
fn the_reader_has_a_password(world: &mut Asking) {
    assert!(seen(world).has_password, "The reader has no password.");
}

/// Checks the reader's account was found to have no password.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader has a password.
#[then(expr = "the reader has no password")]
fn the_reader_has_no_password(world: &mut Asking) {
    assert!(!seen(world).has_password, "The reader has a password.");
}

/// Checks the reader was found to be an administrator.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is not an administrator.
#[then(expr = "the reader is an administrator")]
fn the_reader_is_an_administrator(world: &mut Asking) {
    assert!(
        seen(world).is_administrator,
        "The reader is not an administrator."
    );
}

/// Checks the reader was found not to be an administrator.
///
/// # Panics
///
/// Where nothing has been asked for, or the reader is an administrator.
#[then(expr = "the reader is not an administrator")]
fn the_reader_is_not_an_administrator(world: &mut Asking) {
    assert!(
        !seen(world).is_administrator,
        "The reader is an administrator."
    );
}

/// Checks the way of telling was asked who the reader is once, however often the page asked.
///
/// # Panics
///
/// Where it was asked other than once.
#[then(expr = "the way of telling was asked once")]
fn asked_once(world: &mut Asking) {
    assert_eq!(world.asked.load(Ordering::SeqCst), 1);
}

/// Whether the answer sets the cookie `cookie`, among every cookie it sets.
///
/// # Panics
///
/// Where nothing has been asked for.
fn sets(world: &Asking, cookie: &str) -> bool {
    answer(world)
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .any(|set| set == cookie)
}

/// Checks the answer sets the cookie the way of telling said back.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer does not set it.
#[then(expr = "the answer carries what the way of telling said back")]
fn the_answer_carries_what_was_said_back(world: &mut Asking) {
    assert!(sets(world, SAID_BACK), "The answer does not say it back.");
}

/// Checks the answer sets the cookie the page set of its own.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer does not set it.
#[then(expr = "the answer carries the page's own cookie")]
fn the_answer_carries_the_pages_own_cookie(world: &mut Asking) {
    assert!(
        sets(world, ITS_OWN),
        "The answer does not carry the page's own."
    );
}

/// Checks the answer sets what the way of telling said back and then the page's taking away of the
/// session cookie, and nothing else.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer sets other cookies or sets them in another
/// order.
#[then(expr = "the page's taking away of the session cookie comes last")]
fn the_taking_away_comes_last(world: &mut Asking) {
    let set: Vec<_> = answer(world).headers().get_all(SET_COOKIE).iter().collect();
    assert_eq!(set, [SAID_BACK, TAKEN_AWAY]);
}

/// Checks the page was not shown.
///
/// # Panics
///
/// Where the page was shown.
#[then(expr = "the page is not shown")]
fn the_page_is_not_shown(world: &mut Asking) {
    assert!(page(world).is_none(), "The page was shown.");
}

/// Checks the answer hands on the failure the way of telling failed with, as a refusal with the
/// code `code`.
///
/// # Panics
///
/// Where nothing has been asked for, or no failure was handed on, or the one handed on is not a
/// refusal with the code `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the failure handed on is {string}")]
fn the_failure_handed_on_is(world: &mut Asking, code: String) {
    let ReaderNotFound(failure) = answer(world)
        .extensions()
        .get::<ReaderNotFound>()
        .expect("No failure was handed on.");
    let refused = failure
        .downcast_ref::<Refused>()
        .expect("The failure handed on is not a refusal.");
    assert_eq!(refused.code(), code);
}

/// What the runner carries out of these steps: `reader.feature`, by a world that needs no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Asking>("specs/web-units/readers/reader.feature")
}
