//! The steps of `database_outage.feature`, carried out against
//! `src/crates/web/src/alerts/database_outage.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (AI.md section 1).
//!
//! Each request is sent to an example route, with the site's own stamping and placing laid over
//! it, which hands what it was given to what tells the administrator, as the answer to a failure
//! will. It is asked in process, so no socket is opened, and no database is asked for: telling the
//! administrator is what is done when there is none.
use crate::scenario_clock;

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::header::HOST;
use axum::routing::get;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_web::alerts::database_outage::{
    COULD_NOT_TELL, DatabaseOutage, Log, TellingTheAdministrator,
};
use croquetscores_web::email::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use croquetscores_web::languages::page_words::Words;
use croquetscores_web::requests::requested_at::stamp_requests;
use croquetscores_web::serving::site::place_requests;
use cucumber::{World, given, then, when};
use scenario_clock::ScenarioClock;
use tokio::sync::watch;
use tokio::time::timeout;
use tower::ServiceExt;

/// How long a request may take to be answered, and how long a wait is given to end, before the
/// scenario says it did not. Long enough for a runner slow to schedule a task that has nothing to
/// wait on to have run it, and short enough that a scenario about something held for good does not
/// hold up the run.
const AT_ONCE: Duration = Duration::from_secs(2);
/// How long what was told is given to settle before a scenario looks at what was sent or logged.
/// Far longer than it takes, so that a runner slow to schedule the task is not taken for one that
/// never settles, and still an end, so that one that never settles fails rather than hangs.
const TO_SETTLE: Duration = Duration::from_secs(10);

/// Sends nothing anywhere: it keeps what it is handed, and fails or holds on as a scenario says.
#[derive(Debug)]
struct StandInSender {
    sent: Mutex<Vec<(OutgoingEmail, ReadOnlyDate)>>,
    failing: AtomicBool,
    breaks_down: AtomicBool,
    held: watch::Sender<bool>,
}

impl Default for StandInSender {
    fn default() -> Self {
        Self {
            sent: Mutex::default(),
            failing: AtomicBool::default(),
            breaks_down: AtomicBool::default(),
            held: watch::Sender::new(false),
        }
    }
}

#[async_trait]
impl EmailSender for StandInSender {
    /// Keeps `email`, sent at `at`, once it is no longer held up, unless the scenario has said that
    /// emails fail.
    ///
    /// # Panics
    ///
    /// Where the scenario has said that the sender breaks down.
    async fn send(&self, email: OutgoingEmail, at: ReadOnlyDate) -> Result<(), Failure> {
        let mut held = self.held.subscribe();
        // An email held for good stays parked until the run ends and its runtime with it, since
        // the task holds this sender and so the watch can never close. One idle task a
        // scenario is cheaper than a world that lets go of what it held as it is dropped.
        let _ = held.wait_for(|held| !held).await;
        // A sender that goes wrong in a way it never says, as a fault in its own code would.
        assert!(
            !self.breaks_down.load(Ordering::SeqCst),
            "The stand-in sender broke down."
        );
        if self.failing.load(Ordering::SeqCst) {
            return Err("The stand-in sender was told to fail.".into());
        }
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((email, at));
        Ok(())
    }
}

/// Keeps what is logged, as a message beside the failure it was said of.
#[derive(Debug, Default)]
struct KeptLog(Mutex<Vec<(String, String)>>);

impl Log for KeptLog {
    fn error(&self, failure: &Failure, message: &str) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((message.to_owned(), failure.to_string()));
    }
}

/// What the next request is, as a scenario has said.
#[derive(Debug)]
struct NextRequest {
    stamped: bool,
    placed: bool,
    host: String,
}

/// What a scenario has said of the site and of its requests, and what came of them. What tells the
/// administrator is made at the first request, from what the scenario has said by then, and kept
/// for the rest of it, since what it counts is across every request.
#[derive(Debug, World)]
struct Outage {
    administrator: Option<String>,
    from: String,
    interval_minutes: NonZeroU32,
    writes_in_no_language: bool,
    sender: Arc<StandInSender>,
    log: Arc<KeptLog>,
    clock: ScenarioClock,
    next: Option<NextRequest>,
    telling: Option<Arc<TellingOf>>,
    done_at_once: Option<bool>,
    wait_ended: Option<bool>,
}

/// A wrapper, since what tells the administrator holds a writer and a sender that say nothing of
/// themselves.
struct TellingOf(DatabaseOutage);

impl std::fmt::Debug for TellingOf {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("what tells the administrator")
    }
}

impl Default for Outage {
    fn default() -> Self {
        Self {
            administrator: None,
            from: String::new(),
            interval_minutes: NonZeroU32::new(30).expect("a whole number of minutes"),
            writes_in_no_language: false,
            sender: Arc::default(),
            log: Arc::default(),
            clock: ScenarioClock::default(),
            next: None,
            telling: None,
            done_at_once: None,
            wait_ended: None,
        }
    }
}

impl Outage {
    fn telling(&mut self) -> Arc<TellingOf> {
        if let Some(telling) = &self.telling {
            return Arc::clone(telling);
        }
        // English first, which the writer falls back to, and German, so that an email written in
        // any language but English would be seen to be.
        let offered = if self.writes_in_no_language {
            Vec::new()
        } else {
            vec![ENGLISH.clone(), GERMAN.clone()]
        };
        let writer = WebEmailWriter::new(
            offered,
            SendingEmails {
                from_name: "Croquet Scores".to_owned(),
            },
        );
        let telling = Arc::new(TellingOf(DatabaseOutage::new(TellingTheAdministrator {
            administrator: self.administrator.clone(),
            from: self.from.clone(),
            interval_minutes: self.interval_minutes,
            writer: Arc::new(writer),
            sender: Arc::clone(&self.sender) as Arc<dyn EmailSender>,
        })));
        self.telling = Some(Arc::clone(&telling));
        telling
    }

    /// The request the scenario has said of.
    ///
    /// # Panics
    ///
    /// Where the scenario has said of no request.
    fn next(&mut self) -> &mut NextRequest {
        self.next
            .as_mut()
            .expect("The scenario has said of no request.")
    }

    /// Waits for what was told to settle.
    ///
    /// # Panics
    ///
    /// Where what was told does not settle within `TO_SETTLE`.
    async fn settled(&mut self) {
        let telling = self.telling();
        timeout(TO_SETTLE, telling.0.settled())
            .await
            .expect("What was told did not settle.");
    }

    /// Every email sent to `address`, and when, once what was told has settled.
    ///
    /// # Panics
    ///
    /// As `settled` does: where what was told does not settle within `TO_SETTLE`.
    async fn sent_to(&mut self, address: &str) -> Vec<(OutgoingEmail, ReadOnlyDate)> {
        self.settled().await;
        self.sender
            .sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|(email, _)| email.to == address)
            .cloned()
            .collect()
    }

    /// The first email sent to `address`, and when, once what was told has settled.
    ///
    /// # Panics
    ///
    /// Where what was told does not settle within `TO_SETTLE`, or where nothing was sent to
    /// `address`.
    async fn the_email_to(&mut self, address: &str) -> (OutgoingEmail, ReadOnlyDate) {
        self.sent_to(address)
            .await
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("{address} was sent nothing."))
    }
}

// The site ------------------------------------------------------------------------------------

#[given(expr = "the site's administrator's email address is {string}")]
fn administrator_is(world: &mut Outage, address: String) {
    world.administrator = Some(address);
}

#[given("the site has no administrator")]
fn no_administrator(world: &mut Outage) {
    world.administrator = None;
}

#[given(expr = "the site's emails are sent from {string}")]
fn sent_from(world: &mut Outage, address: String) {
    world.from = address;
}

/// Has the site wait `minutes` minutes between emails about the database.
///
/// # Panics
///
/// Where `minutes` is zero.
#[given(expr = "the site waits {int} minutes between emails about the database")]
fn waits(world: &mut Outage, minutes: u32) {
    world.interval_minutes = NonZeroU32::new(minutes).expect("A wait of some minutes.");
}

#[given("the email writer has no languages to write in")]
fn writer_without_languages(world: &mut Outage) {
    world.writes_in_no_language = true;
}

#[given("the email sender breaks down")]
fn sender_breaks_down(world: &mut Outage) {
    world.sender.breaks_down.store(true, Ordering::SeqCst);
}

#[given("emails cannot be sent")]
fn emails_fail(world: &mut Outage) {
    world.sender.failing.store(true, Ordering::SeqCst);
}

// After what is being sent has failed: a send still under way would otherwise find the sender
// mended, and the try the scenario is about would not have failed at all.
/// Has emails sent again, once what is being sent has settled.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`.
#[given("emails can be sent again")]
async fn emails_mended(world: &mut Outage) {
    world.settled().await;
    world.sender.failing.store(false, Ordering::SeqCst);
}

#[given("emails are held up")]
fn emails_held(world: &mut Outage) {
    world.sender.held.send_replace(true);
}

#[given("emails are let go")]
fn emails_let_go(world: &mut Outage) {
    world.sender.held.send_replace(false);
}

// The requests ----------------------------------------------------------------------------------

/// Says the next request was stamped at `moment`, addressed to croquetscores.com and placed on its
/// website.
///
/// # Panics
///
/// Where a moment in the feature cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a request stamped at {string}")]
fn request_stamped(world: &mut Outage, moment: String) {
    world.clock.reads(&moment);
    world.next = Some(NextRequest {
        stamped: true,
        placed: true,
        host: "croquetscores.com".to_owned(),
    });
}

#[given("a request that was never stamped")]
fn request_unstamped(world: &mut Outage) {
    world.next = Some(NextRequest {
        stamped: false,
        placed: true,
        host: "croquetscores.com".to_owned(),
    });
}

/// Says the next request was addressed to `host`.
///
/// # Panics
///
/// Where the scenario has said of no request.
#[given(expr = "it was addressed to {string}")]
fn addressed_to(world: &mut Outage, host: String) {
    world.next().host = host;
}

/// Says the next request was never placed on a website.
///
/// # Panics
///
/// Where the scenario has said of no request.
#[given("it was never placed on a website")]
fn never_placed(world: &mut Outage) {
    world.next().placed = false;
}

// Sent on a task of its own, and given only so long to be answered, so that a telling that waited
// for an email held up for good is a scenario that fails rather than one that never ends.
/// Sends the next request to a page that tells the administrator, and says whether it was
/// answered at once.
///
/// # Panics
///
/// Where the scenario has said of no request, or where the host it was addressed to cannot be
/// written in a request.
#[given("it tells the administrator")]
#[when("it tells the administrator")]
async fn it_tells(world: &mut Outage) {
    let telling = world.telling();
    let log = Arc::clone(&world.log);
    let page = Router::new().route(
        "/",
        get(move |request: Request| async move {
            telling.0.tell(request.extensions(), log);
            "the site is unavailable"
        }),
    );
    let next = world.next();
    let (stamped, placed, host) = (next.stamped, next.placed, next.host.clone());
    let router = if stamped {
        stamp_requests(page, world.clock.clock())
    } else {
        page
    };
    let router = if placed {
        place_requests(router, &[])
    } else {
        router
    };
    let request = Request::builder()
        .uri("/")
        .header(HOST, host)
        .body(Body::empty())
        .expect("a request");
    // Timed as well as cut short, since a telling that held up the thread the request was
    // answered on may hold up the timer with it, and the timeout, woken late, would find the
    // request answered.
    let started = Instant::now();
    let answered = tokio::spawn(router.oneshot(request));
    // Answered, and not merely ended: a request whose telling panicked has ended too.
    let answered = matches!(timeout(AT_ONCE, answered).await, Ok(Ok(Ok(_))));
    world.done_at_once = Some(answered && started.elapsed() < AT_ONCE);
}

#[when("what was told is waited for")]
async fn waited_for(world: &mut Outage) {
    let telling = world.telling();
    world.wait_ended = Some(timeout(AT_ONCE, telling.0.settled()).await.is_ok());
}

// What was sent ---------------------------------------------------------------------------------

/// Checks that `count` emails were sent to `address`.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, or where any other number was sent to
/// `address`.
#[then(expr = "{int} email is sent to {string}")]
#[then(expr = "{int} emails are sent to {string}")]
async fn count_sent(world: &mut Outage, count: usize, address: String) {
    assert_eq!(world.sent_to(&address).await.len(), count);
}

/// Checks that no email was sent.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, or where an email was sent.
#[then("no email is sent")]
async fn none_sent(world: &mut Outage) {
    world.settled().await;
    let sent = world
        .sender
        .sent
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len();
    assert_eq!(sent, 0);
}

// By the subject of the kind of email that says so, in whichever language the writer offers, so
// that the language is left to the scenario about it, rather than by a word in it.
/// Checks that the email sent to `address` says the database cannot be reached.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the subject of the first email sent to it is not, in English or German, the one that says
/// so.
#[then(expr = "the email sent to {string} says the database cannot be reached")]
async fn says_unreachable(world: &mut Outage, address: String) {
    let (email, _) = world.the_email_to(&address).await;
    let of_the_kind = [&*ENGLISH, &*GERMAN].map(|language| subject_in(&language.words));
    assert!(
        of_the_kind.contains(&email.subject),
        "The subject is {:?}.",
        email.subject
    );
}

/// Checks that the email sent to `address` is from `from`.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the first email sent to it is not from `from`.
#[then(expr = "the email sent to {string} is from {string}")]
async fn is_from(world: &mut Outage, address: String, from: String) {
    let (email, _) = world.the_email_to(&address).await;
    assert_eq!(email.from, from);
}

/// Checks that the email sent to `address` names `moment`.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the first email sent to it does not name `moment`.
#[then(expr = "the email sent to {string} names the moment {string}")]
async fn names_moment(world: &mut Outage, address: String, moment: String) {
    let (email, _) = world.the_email_to(&address).await;
    assert!(
        email.body.contains(&moment),
        "The body does not name {moment}."
    );
}

/// Checks that the email sent to `address` names an interval of `minutes` minutes.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the first email sent to it does not name an interval of `minutes` minutes.
#[then(expr = "the email sent to {string} names an interval of {int} minutes")]
async fn names_interval(world: &mut Outage, address: String, minutes: u32) {
    let (email, _) = world.the_email_to(&address).await;
    assert!(
        email.body.contains(&format!("{minutes} minutes")),
        "The body does not name {minutes} minutes."
    );
}

/// Checks that the email sent to `address` was sent at `moment`.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the first email sent to it was sent at another moment.
#[then(expr = "the email sent to {string} was sent at {string}")]
async fn sent_at(world: &mut Outage, address: String, moment: String) {
    let (_, at) = world.the_email_to(&address).await;
    assert_eq!(at.to_iso_string(), moment);
}

/// The subject of the email that says the database cannot be reached, in the words given, as the
/// site serving croquetscores.com fills it in.
///
/// # Panics
///
/// Where `words` has none for the subject of the email that says the database cannot be
/// reached.
fn subject_in(words: &Words) -> String {
    words
        .get("Email.DatabaseUnreachable.subject")
        .expect("Every language offered says the database cannot be reached.")
        .replace("{siteName}", "Croquet Scores")
}

// German has words of its own for the subject, so a subject in any other language the writer
// offers is not the English one.
/// Checks that the email sent to `address` is in English, by its subject.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the subject of the first email sent to it is not the English one.
#[then(expr = "the email sent to {string} is in English")]
async fn in_english(world: &mut Outage, address: String) {
    let (email, _) = world.the_email_to(&address).await;
    assert_eq!(email.subject, subject_in(&ENGLISH.words));
}

/// Checks that the subject of the email sent to `address` calls the site `name`.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, where nothing was sent to `address`, or
/// where the subject of the first email sent to it does not call the site `name`.
#[then(expr = "the email sent to {string} calls the site {string}")]
async fn calls_the_site(world: &mut Outage, address: String, name: String) {
    let (email, _) = world.the_email_to(&address).await;
    assert!(
        email.subject.contains(&name),
        "The subject is {:?}.",
        email.subject
    );
}

// What was logged -------------------------------------------------------------------------------

/// Checks that the one thing logged is that the administrator could not be told.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, or where anything else, or nothing,
/// was logged.
#[then("an error is logged")]
async fn error_logged(world: &mut Outage) {
    world.settled().await;
    let logged = world.log.0.lock().unwrap_or_else(PoisonError::into_inner);
    let messages: Vec<&str> = logged.iter().map(|(message, _)| message.as_str()).collect();
    assert_eq!(messages, [COULD_NOT_TELL]);
}

/// Checks that nothing was logged.
///
/// # Panics
///
/// Where what was told does not settle within `TO_SETTLE`, or where something was logged.
#[then("nothing is logged")]
async fn nothing_logged(world: &mut Outage) {
    world.settled().await;
    let logged = world.log.0.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(logged.is_empty(), "{logged:?} was logged.");
}

// Waiting ---------------------------------------------------------------------------------------

/// Checks that the request was answered within `AT_ONCE`.
///
/// # Panics
///
/// Where no request has been sent, or where it was not answered within `AT_ONCE`.
#[then("the request is done with at once")]
fn done_at_once(world: &mut Outage) {
    assert_eq!(world.done_at_once, Some(true));
}

/// Checks that the wait for what was told had not ended within `AT_ONCE`.
///
/// # Panics
///
/// Where nothing was waited for, or where the wait ended.
#[then("the wait has not ended")]
fn wait_not_ended(world: &mut Outage) {
    assert_eq!(world.wait_ended, Some(false));
}

/// Checks that the wait for what was told ended within `AT_ONCE`.
///
/// # Panics
///
/// Where nothing was waited for, or where the wait did not end within `AT_ONCE`.
#[then("the wait has ended")]
fn wait_ended(world: &mut Outage) {
    assert_eq!(world.wait_ended, Some(true));
}

/// What the runner carries out of these steps: `database_outage.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/alerts/database_outage.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = Outage::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
