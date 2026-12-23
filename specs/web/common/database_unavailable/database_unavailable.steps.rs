//! The steps of `database_unavailable.feature`: the site while its database cannot be reached.
//! The database is the run's own, taken away and given back as a database is lost, and the site
//! is asked with plain requests, since what is read is what it sends and not how a browser draws
//! it.
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use regex::Regex;

use crate::support::asking::plain_requests::{PlainMethod, Plainly, answered_of, ask_plainly};
use crate::support::running::control::{emails_for, session_for};
use crate::support::running::site::{
    give_the_database_back, logged_since, mark_the_log, random_hex, site_told,
    take_the_database_away,
};
use crate::support::world::WebWorld;

// Said literally, so that a changed wording fails the scenarios that say it.
const TRY_AGAIN_LATER: &str =
    "The site cannot reach what it needs just now. Please try again later.";

/// What a scenario has said of itself.
struct Scene {
    /// Where in the site's log the scenario's outage began.
    log_from: usize,
    /// Where the site is told its emails are to be written.
    folder: Option<PathBuf>,
}

// Made the first time a scenario asks for it, which is where its log begins until the database is
// taken away.
impl Default for Scene {
    fn default() -> Self {
        Self {
            log_from: mark_the_log(),
            folder: None,
        }
    }
}

/// The folders made for the run's scenarios, taken away once the run is over.
static MADE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The database is given back after every scenario, whatever it did, so that the next finds the
/// site as it left it.
pub async fn after() {
    give_the_database_back().await;
}

/// Takes away the folders the run's scenarios had their emails written to.
pub fn after_all() {
    for folder in MADE.lock().expect("the folders made").drain(..) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

// The database ------------------------------------------------------------------------------------

#[given("the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut WebWorld) {
    world.kept_mut::<Scene>().log_from = mark_the_log();
    take_the_database_away().await;
}

#[given("the database can be reached again")]
#[when("the database can be reached again")]
async fn the_database_can_be_reached_again(_world: &mut WebWorld) {
    give_the_database_back().await;
}

// Who is asking -----------------------------------------------------------------------------------

// A session the control starts for the account, which the reader's browser holds as the cookie:
// signing in is not what this is about, and a page is the one to say anything about it.
#[given(expr = "the reader is signed in as {string}")]
async fn the_reader_is_signed_in_as(world: &mut WebWorld, address: String) {
    world.api_session = Some(session_for(&address).await);
}

#[then("the reader is not signed in")]
async fn the_reader_is_not_signed_in(world: &mut WebWorld) {
    assert_eq!(world.api_session, None, "The reader holds a session.");
}

// Asked of a page only a signed-in reader can open, since the page's own words do not say who is
// asking.
#[then(expr = "the reader is still signed in as {string}")]
async fn the_reader_is_still_signed_in_as(world: &mut WebWorld, address: String) {
    ask_plainly(world, "/account/profile", Plainly::default()).await;
    let answered = answered_of(world);
    assert_eq!(
        answered.status,
        200,
        "{address} is not signed in: {}",
        answered.body.chars().take(200).collect::<String>()
    );
}

#[given(expr = "{string} signs in with the password {string}")]
#[when(expr = "{string} signs in with the password {string}")]
async fn signs_in_with_the_password(world: &mut WebWorld, address: String, password: String) {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("emailAddress", &address)
        .append_pair("password", &password)
        .finish();
    ask_plainly(
        world,
        "/account/sign-in",
        Plainly {
            method: PlainMethod::Post,
            body: Some(body),
            form: true,
        },
    )
    .await;
    // What the browser would do with what it was given.
    let given = answered_of(world)
        .set_cookies()
        .into_iter()
        .find(|cookie| cookie.starts_with("session="));
    if let Some(given) = given {
        let pair = given.split(';').next().unwrap_or_default();
        world.api_session = pair.strip_prefix("session=").map(str::to_owned);
    }
}

// Any message a signed-in reader may send is a command, which has to be recorded to be done.
#[when("a message for the people who hold the site's passwords is sent")]
async fn a_message_for_the_people_who_hold_the_sites_passwords_is_sent(world: &mut WebWorld) {
    ask_plainly(
        world,
        "/api/site/emergency-access",
        Plainly {
            method: PlainMethod::Post,
            body: Some(
                serde_json::json!({ "message": "Somebody has come to take over." }).to_string(),
            ),
            form: false,
        },
    )
    .await;
}

// What the page and the answer say ----------------------------------------------------------------

#[then("the page says to try again later")]
async fn the_page_says_to_try_again_later(world: &mut WebWorld) {
    assert!(
        answered_of(world).body.contains(TRY_AGAIN_LATER),
        "The page does not say to try again later."
    );
}

#[then("the page has the site's heading")]
async fn the_page_has_the_sites_heading(world: &mut WebWorld) {
    assert!(
        answered_of(world).body.contains(r#"class="site-name""#),
        "The page has no heading of the site's."
    );
}

#[then("the page has a way back to the home page")]
async fn the_page_has_a_way_back_to_the_home_page(world: &mut WebWorld) {
    assert!(
        answered_of(world).body.contains(r#"<a href="/">"#),
        "The page has no way back to the home page."
    );
}

static MAIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<main[\s\S]*</main>").expect("the pattern"));
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").expect("the pattern"));

// Read from the markup, since what is asked is what the site sent: each piece of text in the
// page's content, between the tags around it, has to be a phrase the test locale marked.
#[then("every word on the page is in the test locale")]
async fn every_word_on_the_page_is_in_the_test_locale(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    let content = MAIN
        .find(body)
        .map_or(body.as_str(), |found| found.as_str());
    let parted = TAG.replace_all(content, "\n");
    let pieces: Vec<&str> = parted
        .split('\n')
        .map(str::trim)
        .filter(|piece| !piece.is_empty())
        .collect();
    assert!(!pieces.is_empty(), "The page's content has no words in it.");
    for piece in pieces {
        assert!(
            piece.starts_with('⟦') && piece.ends_with('⟧'),
            "\"{piece}\" is not in the test locale."
        );
    }
}

#[then("the answer says how long to wait before asking again")]
async fn the_answer_says_how_long_to_wait_before_asking_again(world: &mut WebWorld) {
    let said = answered_of(world).header("retry-after").unwrap_or_default();
    assert!(
        !said.is_empty() && said.chars().all(|each| each.is_ascii_digit()),
        "The answer says to wait {said:?}."
    );
}

// Where the database is, which the site is told as it starts, is never told to whoever asks. The
// database is named for what it is: the run's own.
#[then("the answer does not name the database's address")]
async fn the_answer_does_not_name_the_databases_address(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(!body.contains("zzz_delete_me_spec_"), "{body}");
    assert!(
        !Regex::new(r"postgres(ql)?://")
            .expect("the pattern")
            .is_match(body),
        "{body}"
    );
    assert!(
        !Regex::new(r"\b5432\b").expect("the pattern").is_match(body),
        "{body}"
    );
}

#[then("the account menu does not offer the ways in")]
async fn the_account_menu_does_not_offer_the_ways_in(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(!body.contains(r#"href="/account/sign-in""#), "{body}");
    assert!(!body.contains(r#"href="/account/register""#), "{body}");
}

#[then("the tournaments are answered")]
async fn the_tournaments_are_answered(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
}

// What the site says it did -----------------------------------------------------------------------

#[then(expr = "the log says {string}")]
async fn the_log_says(world: &mut WebWorld, code: String) {
    settled().await;
    let from = world.kept_mut::<Scene>().log_from;
    assert!(
        logged_since(from).iter().any(|line| line.contains(&code)),
        "The log does not say {code}."
    );
}

#[then("nothing is queued to be sent")]
async fn nothing_is_queued_to_be_sent(_world: &mut WebWorld) {
    let queued = emails_for("administrator@example.com").await;
    assert!(queued.is_empty(), "{queued:?}");
}

// The administrator -------------------------------------------------------------------------------

// The administrator is told without the reader waiting for it, so what is read of what was sent,
// or logged, waits a moment for it.
async fn settled() {
    tokio::time::sleep(Duration::from_millis(500)).await;
}

// Where the site writes its emails: a folder made for the scenario, which the site is told as a
// deployment is told where its email goes. A scenario in which they cannot be sent puts a file
// where the folder is.
async fn folder_of(world: &mut WebWorld) -> PathBuf {
    let scene = world.kept_mut::<Scene>();
    if let Some(folder) = &scene.folder {
        return folder.clone();
    }
    let parent = std::env::temp_dir().join(format!("croquet-emails-{}", random_hex(6)));
    let folder = parent.join("sent");
    tokio::fs::create_dir_all(&folder)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", folder.display()));
    MADE.lock().expect("the folders made").push(parent);
    scene.folder = Some(folder.clone());
    folder
}

fn named(folder: &Path) -> &str {
    folder.to_str().expect("a folder named in plain text")
}

#[given(expr = "the site's administrator's email address is {string}")]
async fn the_sites_administrators_email_address_is(world: &mut WebWorld, address: String) {
    let folder = folder_of(world).await;
    world.base_url = site_told(&[
        ("ADMINISTRATOR_EMAIL_ADDRESS", &address),
        ("TEST_EMAIL_FOLDER", named(&folder)),
    ])
    .await
    .base_url;
}

#[given("emails cannot be sent")]
async fn emails_cannot_be_sent(world: &mut WebWorld) {
    let folder = folder_of(world).await;
    let _ = tokio::fs::remove_dir_all(&folder).await;
    tokio::fs::write(&folder, "not a folder")
        .await
        .unwrap_or_else(|failure| panic!("{} could not be written: {failure}", folder.display()));
}

// After what is being sent has failed: a send still under way would otherwise find the folder
// mended, and the try the scenario is about would not have failed at all.
#[given("emails can be sent again")]
async fn emails_can_be_sent_again(world: &mut WebWorld) {
    settled().await;
    let folder = folder_of(world).await;
    // A file where the folder was, or the folder itself: whichever is there goes.
    let _ = tokio::fs::remove_file(&folder).await;
    let _ = tokio::fs::remove_dir_all(&folder).await;
    tokio::fs::create_dir(&folder)
        .await
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", folder.display()));
}

// A site that is stopped while it is still writing the email it was told to send never finishes
// it, so the scenario would count one email fewer than the site meant to send. The restart waits
// for what has been sent so far to be on disk first. It is used after an email has been sent, so
// there is always one to wait for.
#[given("the site is restarted")]
async fn the_site_is_restarted(world: &mut WebWorld) {
    until_sent_to(world, "administrator@example.com", 1).await;
    settled().await;
    world.base_url = site_told(&[]).await.base_url;
}

#[given("the database unreachable email interval is blank")]
async fn the_database_unreachable_email_interval_is_blank(world: &mut WebWorld) {
    world.base_url = site_told(&[("DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES", "")])
        .await
        .base_url;
}

#[given(expr = "the database unreachable email interval is {int} minutes")]
async fn the_database_unreachable_email_interval_is_minutes(world: &mut WebWorld, minutes: u32) {
    world.base_url = site_told(&[(
        "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES",
        &minutes.to_string(),
    )])
    .await
    .base_url;
}

/// What was sent, as the site wrote it: a file to each email, naming who it is to and what it is
/// about.
#[derive(Debug)]
struct Sent {
    subject: String,
    body: String,
}

static TO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<dd id="to">([^<]*)</dd>"#).expect("the pattern"));
static SUBJECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<dd id="subject">([^<]*)</dd>"#).expect("the pattern"));

async fn sent_to(world: &mut WebWorld, address: &str) -> Vec<Sent> {
    settled().await;
    let folder = folder_of(world).await;
    let Ok(mut entries) = tokio::fs::read_dir(&folder).await else {
        return Vec::new();
    };
    let mut names = Vec::new();
    while let Ok(Some(entry)) = entries.next_entry().await {
        names.push(entry.file_name());
    }
    names.sort();
    let mut sent = Vec::new();
    for name in names {
        let file = tokio::fs::read_to_string(folder.join(&name))
            .await
            .unwrap_or_else(|failure| panic!("{} could not be read: {failure}", name.display()));
        let to = TO.captures(&file).map(|found| found[1].to_owned());
        let subject = SUBJECT
            .captures(&file)
            .map_or_else(String::new, |found| found[1].to_owned());
        if to.as_deref() == Some(address) {
            sent.push(Sent {
                subject,
                body: file,
            });
        }
    }
    sent
}

// A count of what was sent cannot be read after a fixed wait: the site sends in the background,
// and on a busy machine the second email can be later than that wait. So where emails are
// expected, wait for them to arrive, up to a limit, and only then read the count that is asserted.
// The fixed wait that follows is still what catches an email that should not have been sent,
// since there is nothing to wait for in that case.
async fn until_sent_to(world: &mut WebWorld, address: &str, count: usize) {
    let until = Instant::now() + Duration::from_secs(10);
    while sent_to(world, address).await.len() < count && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[then(expr = "an email is sent to {string}")]
async fn an_email_is_sent_to(world: &mut WebWorld, address: String) {
    assert!(
        !sent_to(world, &address).await.is_empty(),
        "{address} was sent nothing."
    );
}

async fn so_many_sent_to(world: &mut WebWorld, count: usize, address: &str) {
    until_sent_to(world, address, count).await;
    assert_eq!(sent_to(world, address).await.len(), count);
}

#[then(expr = "{int} email is sent to {string}")]
async fn email_is_sent_to(world: &mut WebWorld, count: usize, address: String) {
    so_many_sent_to(world, count, &address).await;
}

#[then(expr = "{int} emails are sent to {string}")]
async fn emails_are_sent_to(world: &mut WebWorld, count: usize, address: String) {
    so_many_sent_to(world, count, &address).await;
}

#[then("no email is sent")]
async fn no_email_is_sent(world: &mut WebWorld) {
    let sent = sent_to(world, "administrator@example.com").await;
    assert!(sent.is_empty(), "{sent:?}");
}

#[then(expr = "the email sent to {string} says the database cannot be reached")]
async fn the_email_sent_to_says_the_database_cannot_be_reached(
    world: &mut WebWorld,
    address: String,
) {
    let sent = sent_to(world, &address).await;
    let email = sent
        .first()
        .unwrap_or_else(|| panic!("{address} was sent nothing."));
    assert!(
        email.subject.to_lowercase().contains("database"),
        "The email is about {}.",
        email.subject
    );
}

// The moment is named to the minute, since the site's clock goes on running from the moment it
// was set and what is said is not to the millisecond.
#[then(expr = "the email sent to {string} names the moment {string}")]
async fn the_email_sent_to_names_the_moment(world: &mut WebWorld, address: String, moment: String) {
    let sent = sent_to(world, &address).await;
    let email = sent
        .first()
        .unwrap_or_else(|| panic!("{address} was sent nothing."));
    let moment: jiff::Timestamp = moment
        .parse()
        .unwrap_or_else(|failure| panic!("{moment} is no moment: {failure}"));
    let to_the_minute = moment.strftime("%Y-%m-%dT%H:%M").to_string();
    assert!(
        email.body.contains(&to_the_minute),
        "The email does not name the moment."
    );
}
