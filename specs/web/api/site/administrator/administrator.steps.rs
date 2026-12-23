//! What an administrator asks of the website's own interface for the keys, the log, the
//! tournaments in unlisted countries and database access (`administrator.feature`), asked as the
//! admin's pages ask: a plain request with the session the administrator holds, and the key the
//! scenario chose to send where it is about a key being no use.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{answered, key_made, told};
use crate::support::asking::http::client;
use crate::support::running::control::session_for;
use crate::support::world::WebWorld;

// The administrator the feature's background makes, who is asked for a key's id whoever the
// caller of the change is: a caller who may not read the list could not otherwise say which key
// it means.
const THE_ADMINISTRATOR: &str = "admin@example.com";

#[then("the website accepts it")]
async fn the_website_accepts_it(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.status, 204, "{}", answer.body);
}

// What a site whose database access is off says to anybody it does not know to be an
// administrator, which is answered before who they are is asked.
#[then("the website says the site is down for maintenance")]
async fn the_website_says_the_site_is_down_for_maintenance(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.status, 503, "{}", answer.body);
    assert_eq!(
        answer.field("error"),
        Some(&json!("Database.Maintenance")),
        "{}",
        answer.body
    );
}

// What a refusal for a broken rule lists, where the website's interface says each as `broken`,
// with the rule's code.
#[then(expr = "the website names the broken rule {string}")]
async fn the_website_names_the_broken_rule(world: &mut WebWorld, code: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 422, "{}", answer.body);
    let broken = answer
        .field("broken")
        .and_then(Value::as_array)
        .expect("The website listed no broken rules.");
    assert!(
        broken
            .iter()
            .any(|each| each["code"] == Value::String(code.clone())),
        "The website did not name {code}: {}",
        Value::Array(broken.clone())
    );
}

// ---- Keys

fn keys_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "keys")
}

fn key_labelled(world: &WebWorld, label: &str) -> Value {
    keys_of(world)
        .into_iter()
        .find(|each| each["label"] == label)
        .unwrap_or_else(|| panic!("No key is labelled \"{label}\"."))
}

#[when("the website's list of keys is asked for")]
async fn the_websites_list_of_keys_is_asked_for(world: &mut WebWorld) {
    asked_as_caller(world, "/api/site/api-keys").await;
}

#[then(expr = "the list of keys holds a key labelled {string}")]
async fn the_list_of_keys_holds_a_key_labelled(world: &mut WebWorld, label: String) {
    key_labelled(world, &label);
}

#[then("the list of keys is empty")]
async fn the_list_of_keys_is_empty(world: &mut WebWorld) {
    let keys = keys_of(world);
    assert!(keys.is_empty(), "{}", Value::Array(keys));
}

#[then("the list of keys does not hold the key itself")]
async fn the_list_of_keys_does_not_hold_the_key_itself(world: &mut WebWorld) {
    assert!(
        !answered(world).body.to_string().contains(&key_made(world)),
        "The list held the key."
    );
}

#[then(expr = "the key labelled {string} is {word} {word}'s")]
async fn the_key_labelled_is_owned_by(
    world: &mut WebWorld,
    label: String,
    first: String,
    last: String,
) {
    assert_eq!(
        key_labelled(world, &label)["owner"],
        Value::String(format!("{first} {last}"))
    );
}

#[then(regex = r#"^the key labelled "([^"]*)" (may|may not) (read|write)$"#)]
async fn the_key_labelled_may(world: &mut WebWorld, label: String, may: String, what: String) {
    let key = key_labelled(world, &label);
    let field = if what == "read" {
        "mayRead"
    } else {
        "mayWrite"
    };
    assert_eq!(key[field], Value::Bool(may == "may"), "{key}");
}

#[then(regex = r#"^the key labelled "([^"]*)" may make (\d+) requests a (minute|day)$"#)]
async fn the_key_labelled_may_make_requests(
    world: &mut WebWorld,
    label: String,
    count: u64,
    per: String,
) {
    let key = key_labelled(world, &label);
    let field = if per == "minute" {
        "perMinute"
    } else {
        "perDay"
    };
    assert_eq!(key[field], json!(count), "{key}");
}

/// What the administrator is about to say the limits are, kept beside the world rather than on
/// it, which every scenario in `specs/web` shares.
#[derive(Debug, Default)]
struct Limits {
    per_minute: Option<u64>,
    per_day: Option<u64>,
}

#[given(regex = r"^the limits to set are (\d+) requests a (minute|day)$")]
async fn the_limits_to_set_are(world: &mut WebWorld, count: u64, per: String) {
    let limits = world.kept_mut::<Limits>();
    if per == "minute" {
        limits.per_minute = Some(count);
    } else {
        limits.per_day = Some(count);
    }
}

// The id of a key as the administrator's list gives it, which is how the website's interface
// names a key, since an id has a slash in it.
async fn id_of_key_labelled(world: &WebWorld, label: &str) -> String {
    let session = session_for(THE_ADMINISTRATOR).await;
    let answer = client()
        .get(format!("{}/api/site/api-keys", world.base_url))
        .header("cookie", format!("session={session}"))
        .send()
        .await
        .expect("the list of keys answered");
    assert_eq!(
        answer.status().as_u16(),
        200,
        "The administrator could not list keys."
    );
    let text = answer.text().await.unwrap_or_default();
    let listed: Value = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("The list of keys is not JSON ({failure}): {text}"));
    listed["keys"]
        .as_array()
        .and_then(|keys| keys.iter().find(|each| each["label"] == label))
        .and_then(|found| found["id"].as_str())
        .unwrap_or_else(|| panic!("No key is labelled \"{label}\"."))
        .to_owned()
}

async fn change_limits_of(world: &mut WebWorld, key_id: &str) {
    let mut body = Map::new();
    body.insert("keyId".to_owned(), json!(key_id));
    // A limit not said is left out of what is sent, as JSON leaves out what is undefined.
    let limits = world.kept_mut::<Limits>();
    if let Some(per_minute) = limits.per_minute {
        body.insert("perMinute".to_owned(), json!(per_minute));
    }
    if let Some(per_day) = limits.per_day {
        body.insert("perDay".to_owned(), json!(per_day));
    }
    told(
        world,
        Method::POST,
        "/api/site/api-keys/limits",
        Some(Value::Object(body)),
    )
    .await;
}

#[given(expr = "the limits of the key labelled {string} are changed")]
#[when(expr = "the limits of the key labelled {string} are changed")]
async fn the_limits_of_the_key_labelled_are_changed(world: &mut WebWorld, label: String) {
    let id = id_of_key_labelled(world, &label).await;
    change_limits_of(world, &id).await;
}

// A well-formed id of a key that was never made.
#[when("the limits of a key nobody made are changed")]
async fn the_limits_of_a_key_nobody_made_are_changed(world: &mut WebWorld) {
    change_limits_of(world, "api-key/6b1c4f0e-2d57-4c1e-9a53-0c1f6a7d8e90").await;
}

// ---- The log

fn entries_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "entries")
}

fn entry_called(world: &WebWorld, message: &str) -> Value {
    entries_of(world)
        .into_iter()
        .find(|each| each["message"] == message)
        .unwrap_or_else(|| panic!("The log does not list \"{message}\"."))
}

/// How the log is to be read, kept beside the world as the limits are: in a range of time, narrowed,
/// and from before or after the entry saying what `from` says.
#[derive(Debug)]
struct LogAsked {
    starts: Option<String>,
    ends: Option<String>,
    severity: Option<String>,
    text: Option<String>,
    from: Option<(&'static str, String)>,
}

/// A range that every entry is in, whatever moment a scenario gives it, where the scenario names
/// none, since the log is refused without one.
impl Default for LogAsked {
    fn default() -> Self {
        Self {
            starts: Some("2026-01-01T00:00".to_owned()),
            ends: Some("2099-12-31T23:59".to_owned()),
            severity: None,
            text: None,
            from: None,
        }
    }
}

#[given(regex = r#"^the log is to be read (from|to) (?:"([^"]*)" in Sydney|no time)$"#)]
async fn the_log_is_to_be_read_in_a_range(world: &mut WebWorld, end: String, written: String) {
    let written = Some(written).filter(|written| !written.is_empty());
    let asked = world.kept_mut::<LogAsked>();
    if end == "from" {
        asked.starts = written;
    } else {
        asked.ends = written;
    }
}

#[given(expr = "the log is to be read at the severity {string}")]
async fn the_log_is_to_be_read_at_the_severity(world: &mut WebWorld, severity: String) {
    world.kept_mut::<LogAsked>().severity = Some(severity);
}

#[given(expr = "the log is to be read for entries mentioning {string}")]
async fn the_log_is_to_be_read_for_entries_mentioning(world: &mut WebWorld, text: String) {
    world.kept_mut::<LogAsked>().text = Some(text);
}

#[given(regex = r#"^the log is to be read (before|after) the entry "([^"]*)"$"#)]
async fn the_log_is_to_be_read_from_an_entry(world: &mut WebWorld, way: String, message: String) {
    let way = if way == "before" { "before" } else { "after" };
    world.kept_mut::<LogAsked>().from = Some((way, message));
}

#[when("the website's log is read")]
async fn the_websites_log_is_read(world: &mut WebWorld) {
    // The entry a page starts from is named by its id, which the log says as it lists it, so the
    // log is read whole first to find it.
    let from = world.kept_mut::<LogAsked>().from.clone();
    let from = match from {
        Some((way, message)) => {
            asked_as_caller(
                world,
                "/api/site/logs?from=2026-01-01T00:00&to=2099-12-31T23:59&severity=Trace",
            )
            .await;
            let id = entry_called(world, &message)["id"]
                .as_str()
                .expect("An entry has an id.")
                .to_owned();
            Some((way, id))
        }
        None => None,
    };
    let asked = world.kept_mut::<LogAsked>();
    let mut narrowed = url::form_urlencoded::Serializer::new(String::new());
    if let Some(starts) = &asked.starts {
        narrowed.append_pair("from", starts);
    }
    if let Some(ends) = &asked.ends {
        narrowed.append_pair("to", ends);
    }
    if let Some(severity) = &asked.severity {
        narrowed.append_pair("severity", severity);
    }
    if let Some(text) = &asked.text {
        narrowed.append_pair("text", text);
    }
    if let Some((way, id)) = &from {
        narrowed.append_pair(way, id);
    }
    let path = format!("/api/site/logs?{}", narrowed.finish());
    asked_as_caller(world, &path).await;
}

#[then(expr = "the log lists {int} entries")]
async fn the_log_lists_so_many_entries(world: &mut WebWorld, count: usize) {
    assert_eq!(entries_of(world).len(), count);
}

#[then(regex = r"^the log says there are (no )?(older|newer) entries$")]
async fn the_log_says_there_are(world: &mut WebWorld, none: String, which: String) {
    let said = answered(world).field(&which).and_then(Value::as_bool);
    assert_eq!(
        said,
        Some(none.is_empty()),
        "The log says {which}: {said:?}."
    );
}

#[then(expr = "the log lists the entry {string}")]
async fn the_log_lists_the_entry(world: &mut WebWorld, message: String) {
    entry_called(world, &message);
}

#[then(expr = "the log does not list the entry {string}")]
async fn the_log_does_not_list_the_entry(world: &mut WebWorld, message: String) {
    assert!(
        !entries_of(world)
            .iter()
            .any(|each| each["message"] == message.as_str()),
        "The log lists \"{message}\"."
    );
}

#[then(expr = "the log says the entry {string} was at the severity {string}")]
async fn the_log_says_the_entry_was_at_the_severity(
    world: &mut WebWorld,
    message: String,
    severity: String,
) {
    assert_eq!(
        entry_called(world, &message)["severity"],
        Value::String(severity)
    );
}

// Compared as moments, since how the site writes the milliseconds is not what the scenario is
// about.
#[then(expr = "the log says the entry {string} was written at {string}")]
async fn the_log_says_the_entry_was_written_at(
    world: &mut WebWorld,
    message: String,
    moment: String,
) {
    let entry = entry_called(world, &message);
    let written: jiff::Timestamp = entry["writtenAt"]
        .as_str()
        .and_then(|said| said.parse().ok())
        .unwrap_or_else(|| panic!("The entry says no moment it was written: {entry}"));
    let expected: jiff::Timestamp = moment.parse().expect("the moment the scenario names");
    assert_eq!(written, expected);
}

#[then(expr = "the log lists the entry {string} before the entry {string}")]
async fn the_log_lists_the_entry_before_the_entry(
    world: &mut WebWorld,
    first: String,
    second: String,
) {
    let messages: Vec<String> = entries_of(world)
        .iter()
        .map(|each| each["message"].as_str().unwrap_or_default().to_owned())
        .collect();
    let one = messages.iter().position(|each| *each == first);
    let other = messages.iter().position(|each| *each == second);
    let (Some(one), Some(other)) = (one, other) else {
        panic!("Both were not listed: {}", messages.join(", "));
    };
    assert!(one < other, "\"{first}\" is not before \"{second}\".");
}

// ---- The tournaments in unlisted countries

fn tournaments_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "tournaments")
}

#[when("the website's list of tournaments in unlisted countries is asked for")]
async fn the_websites_list_of_tournaments_in_unlisted_countries_is_asked_for(world: &mut WebWorld) {
    asked_as_caller(world, "/api/site/countries").await;
}

#[then(expr = "that list holds the tournament {string}")]
async fn that_list_holds_the_tournament(world: &mut WebWorld, name: String) {
    assert!(
        tournaments_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "The list does not hold \"{name}\"."
    );
}

#[then(expr = "that list does not hold the tournament {string}")]
async fn that_list_does_not_hold_the_tournament(world: &mut WebWorld, name: String) {
    assert!(
        !tournaments_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "The list holds \"{name}\"."
    );
}

#[then(expr = "the country of the tournament {string} is said to be {string}")]
async fn the_country_of_the_tournament_is_said_to_be(
    world: &mut WebWorld,
    name: String,
    country: String,
) {
    let found = tournaments_of(world)
        .into_iter()
        .find(|each| each["name"] == name.as_str())
        .unwrap_or_else(|| panic!("The list does not hold \"{name}\"."));
    assert_eq!(found["countryName"], Value::String(country));
}

// ---- Database access

#[when("the status of database access is asked of the website")]
async fn the_status_of_database_access_is_asked_of_the_website(world: &mut WebWorld) {
    asked_as_caller(world, "/api/site/database-access").await;
}

#[then(regex = r"^the website says database access is (on|off)$")]
async fn the_website_says_database_access_is(world: &mut WebWorld, which: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        answer.field("off"),
        Some(&Value::Bool(which == "off")),
        "{}",
        answer.body
    );
}

#[then(expr = "the website says {int} minutes are expected")]
async fn the_website_says_minutes_are_expected(world: &mut WebWorld, minutes: i64) {
    let answer = answered(world);
    assert_eq!(
        answer.field("minutes"),
        Some(&json!(minutes)),
        "{}",
        answer.body
    );
}

#[then(expr = "the website says the words readers are told are {string}")]
async fn the_website_says_the_words_readers_are_told_are(world: &mut WebWorld, words: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("words"),
        Some(&Value::String(words)),
        "{}",
        answer.body
    );
}

#[then("the website says no words are told to readers")]
async fn the_website_says_no_words_are_told_to_readers(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.field("words"), None, "{}", answer.body);
}

/// What the administrator is about to say, kept beside the world as the limits are. Words not
/// said are left out of what is sent, which is not the same as words said empty.
#[derive(Debug, Default)]
struct Said {
    /// As the scenario wrote it, a number that may not be whole, read as JavaScript's `Number`
    /// reads it.
    minutes: Option<f64>,
    words: Option<String>,
}

#[given(regex = r"^the minutes to say are (-?[\d.]+)$")]
async fn the_minutes_to_say_are(world: &mut WebWorld, minutes: String) {
    world.kept_mut::<Said>().minutes = Some(minutes.parse().unwrap_or(f64::NAN));
}

#[given(expr = "the words to say are {string}")]
async fn the_words_to_say_are(world: &mut WebWorld, words: String) {
    world.kept_mut::<Said>().words = Some(words);
}

#[given(expr = "the words to say are {int} characters long")]
async fn the_words_to_say_are_characters_long(world: &mut WebWorld, count: usize) {
    world.kept_mut::<Said>().words = Some("w".repeat(count));
}

/// A number as JSON writes it: whole where it is whole, and `null` where it is not a number at
/// all, as `JSON.stringify` writes `NaN`.
fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9e15 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "it is whole, and well within what an i64 holds, so nothing is lost"
        )]
        let whole = value as i64;
        json!(whole)
    } else {
        serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
    }
}

async fn say_to_the_website(world: &mut WebWorld, what: &str) {
    let said = world.kept_mut::<Said>();
    let mut body = Map::new();
    if let Some(minutes) = said.minutes {
        body.insert("minutes".to_owned(), number(minutes));
    }
    if let Some(words) = &said.words {
        body.insert("words".to_owned(), json!(words));
    }
    told(
        world,
        Method::POST,
        &format!("/api/site/database-access/{what}"),
        Some(Value::Object(body)),
    )
    .await;
}

#[when(regex = r"^database access is (turned off|turned on) through the website$")]
async fn database_access_is_turned_through_the_website(world: &mut WebWorld, change: String) {
    say_to_the_website(world, if change == "turned off" { "off" } else { "on" }).await;
}

#[when("the expected return is moved through the website")]
async fn the_expected_return_is_moved_through_the_website(world: &mut WebWorld) {
    say_to_the_website(world, "change").await;
}
