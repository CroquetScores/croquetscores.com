//! Whether the site may use its database, as an administrator sets it and as the scenarios say it
//! is: told to the site through its control, which writes the switch the site keeps outside its
//! database, and read back from it. The TypeScript harness's was
//! `specs/web/support/databaseAccess.ts`.
use std::future::Future;
use std::time::{Duration, Instant};

use cucumber::{given, then};
use serde::Deserialize;
use serde_json::{Value, json};

use super::control::{Method, ask, call};
use super::world::WebWorld;

/// Tells the switch what `body` says.
///
/// # Panics
///
/// Where the site will not take it.
async fn said(body: Value) {
    let answer = call(Method::Post, "/database-access", Some(body)).await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}

/// A number of minutes as the scenario wrote it, sent as JavaScript's `Number` would send it: a
/// whole number without a fraction, so that the site reads what the TypeScript harness sends.
fn minutes_of(written: &str) -> Value {
    let minutes: f64 = written
        .parse()
        .unwrap_or_else(|_| panic!("{written} is not a number of minutes."));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "only a whole number well within range is written without its fraction"
    )]
    if minutes.fract() == 0.0 && minutes.abs() < 1e15 {
        json!(minutes as i64)
    } else {
        json!(minutes)
    }
}

#[given(regex = r"^database access is turned off for (-?[\d.]+) minutes$")]
async fn database_access_is_turned_off_for_minutes(_world: &mut WebWorld, minutes: String) {
    said(json!({ "off": true, "minutes": minutes_of(&minutes) })).await;
}

#[given(
    regex = r#"^database access is turned off for (-?[\d.]+) minutes with the words "([^"]*)"$"#
)]
async fn database_access_is_turned_off_for_minutes_with_the_words(
    _world: &mut WebWorld,
    minutes: String,
    words: String,
) {
    said(json!({ "off": true, "minutes": minutes_of(&minutes), "words": words })).await;
}

#[given(
    regex = r"^database access is turned off for (\d+) minutes with (\d+) characters of words$"
)]
async fn database_access_is_turned_off_for_minutes_with_characters_of_words(
    _world: &mut WebWorld,
    minutes: String,
    count: usize,
) {
    said(json!({
        "off": true,
        "minutes": minutes_of(&minutes),
        "words": "w".repeat(count),
    }))
    .await;
}

#[given(regex = r"^the expected return is moved to (-?[\d.]+) minutes from now$")]
async fn the_expected_return_is_moved_to_minutes_from_now(_world: &mut WebWorld, minutes: String) {
    said(json!({ "move": true, "minutes": minutes_of(&minutes) })).await;
}

#[given(
    regex = r#"^the expected return is moved to (-?[\d.]+) minutes from now with the words "([^"]*)"$"#
)]
async fn the_expected_return_is_moved_to_minutes_from_now_with_the_words(
    _world: &mut WebWorld,
    minutes: String,
    words: String,
) {
    said(json!({ "move": true, "minutes": minutes_of(&minutes), "words": words })).await;
}

#[given("database access is turned on")]
async fn database_access_is_turned_on(_world: &mut WebWorld) {
    said(json!({ "off": false })).await;
}

/// What the switch says: whether access is off, and the words readers are told, where it has any.
#[derive(Debug, Deserialize)]
struct State {
    off: bool,
    words: Option<String>,
}

async fn state_of() -> State {
    ask("/database-access").await.json()
}

// Asked again for a while, since the site reads the switch once in a second.
async fn eventually_is(off: bool) {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        if state_of().await.off == off {
            return;
        }
        if Instant::now() > until {
            assert_eq!(state_of().await.off, off, "Database access is not as said.");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[then(regex = r"^database access is (on|off)$")]
async fn database_access_is(_world: &mut WebWorld, which: String) {
    eventually_is(which == "off").await;
}

// What a reader is told is what the switch was given to say, kept with it. Asked again for a
// while, as the switch is read, until `check` finds nothing wrong or the time is up, when what it
// found wrong is the failure.
async fn retried<F, Fut>(check: F)
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        match check().await {
            Ok(()) => return,
            Err(failure) => {
                assert!(Instant::now() <= until, "{failure}");
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[then(expr = "readers are told {string}")]
async fn readers_are_told(_world: &mut WebWorld, words: String) {
    retried(|| async {
        let state = state_of().await;
        if state.words.as_deref() == Some(words.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "Readers are told {:?}, not {words:?}.",
                state.words
            ))
        }
    })
    .await;
}

#[then("readers are told the usual sentence")]
async fn readers_are_told_the_usual_sentence(_world: &mut WebWorld) {
    retried(|| async {
        let state = state_of().await;
        if !state.off {
            Err("Database access is on.".to_owned())
        } else if state.words.is_some() {
            Err(format!("Readers are told {:?}.", state.words))
        } else {
            Ok(())
        }
    })
    .await;
}

/// Access is on again when a scenario is over, whatever it did, so that the next scenario finds
/// the site as it left it. Whatever the site answers is beside the point, as it is in the
/// TypeScript harness: the scenario's own verdict is not overturned by it.
pub async fn after() {
    let _ = call(
        Method::Post,
        "/database-access",
        Some(json!({ "off": false })),
    )
    .await;
}
