//! How a route of the API reads what a caller sent in a body, before the route asks anything
//! else: a body is read as the type it says it is, and one that cannot be read is refused as the
//! caller's mistake (errors.feature), answered with the status it has always been answered with
//! and logged as information, since a scanner sends dozens of them and a warning is for what
//! somebody should look at.
//!
//! A route asks for its body here, first, so that a body it cannot read is refused before the
//! route asks anything else.
//!
//! A failure is coded as it always has been, since the code is what a caller is told and is
//! the contract.
//!
//! Read with the parsers the API has always had: JSON, plain text, and a form. No page sends the
//! API either of the last two: a route sent a form finds its fields as text and no number among
//! them, and one sent plain text finds no field at all. They are read all the same, rather than
//! refused as types the API does not read, so that such a request is answered as it always has
//! been.

use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, TRANSFER_ENCODING};
use axum::http::{HeaderMap, StatusCode};
use croquetscores_application::operations::tournaments::its_competitions::test_operations::TestRequest;
use croquetscores_application::operations::tournaments::its_players::add_player::PlayerRequest;
use croquetscores_application::operations::tournaments::its_teams::add_team::TeamRequest;
use croquetscores_application::operations::tournaments::its_teams::add_team_player::TeamPlayerRequest;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_domain::events::Maybe;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use serde_json::{Map, Value};
use url::form_urlencoded;

use crate::serving::errors::{Failed, WithStatus};

/// The most a body may hold: a megabyte, the API's limit.
pub const BODY_LIMIT: usize = 1024 * 1024;

/// The most a note's body may hold, as `noteBodyLimit` has it: a description may be 750,000
/// characters as a reader counts them, and a character can take several bytes to send, an accented
/// letter typed as a letter and its accent three and one JSON escapes six. So adding and editing a
/// note take eight MiB, room for a description at its limit of any of those. The description's own
/// rule is still what refuses one too long.
pub const NOTE_BODY_LIMIT: usize = 8 * 1024 * 1024;

/// What a caller sent in `body`, with `headers`: the JSON it holds, the text, or the form's fields,
/// or nothing where no body and no type of one was sent.
///
/// # Errors
///
/// A 400 for a body that says it is JSON and is empty or is not JSON, or that ends short of the
/// length it declared, a 413 for one larger than the limit, and a 415 for a body of any other type
/// or of none named.
pub async fn said_in(headers: &HeaderMap, body: Body) -> Result<Value, Failed> {
    said_in_up_to(headers, body, BODY_LIMIT).await
}

/// What a caller sent in `body`, as [`said_in`] reads it, where it may hold up to `limit` bytes
/// rather than the API's own limit.
///
/// # Errors
///
/// As [`said_in`], a 413 for a body larger than `limit`.
pub async fn said_in_up_to(headers: &HeaderMap, body: Body, limit: usize) -> Result<Value, Failed> {
    // Judged by the headers before anything is read: a type there is no reader for is refused
    // however large the body, and with no type, a body is only taken to be none where the
    // headers say it is none.
    let Some(kind) = headers.get(CONTENT_TYPE) else {
        let declared_none = !headers.contains_key(TRANSFER_ENCODING)
            && headers
                .get(CONTENT_LENGTH)
                .is_none_or(|length| length.as_bytes() == b"0");
        if declared_none {
            return Ok(Value::Null);
        }
        return Err(unsupported());
    };
    // The type itself, without what follows it, such as the character set, in whatever case it
    // was written in.
    let essence = kind
        .to_str()
        .ok()
        .and_then(|kind| kind.split(';').next())
        .map(|essence| essence.trim().to_ascii_lowercase());
    let read: fn(&[u8]) -> Result<Value, Failed> = match essence.as_deref() {
        Some("application/json") => json_in,
        Some("text/plain") => |bytes| {
            Ok(without_null_characters(Value::String(
                String::from_utf8_lossy(bytes).into_owned(),
            )))
        },
        Some("application/x-www-form-urlencoded") => {
            |bytes| Ok(without_null_characters(form_in(bytes)))
        }
        _ => return Err(unsupported()),
    };
    read(&bytes_of(headers, body, limit).await?)
}

// The body whole, up to the limit. A length declared past the limit is refused before a byte is
// read. Where reading fails with a length declared within the limit, the body ended short of it,
// which is said as a length that does not match; with none declared, the body was sent in pieces
// and went past the limit, or the connection failed, where nobody is listening for the answer.
async fn bytes_of(headers: &HeaderMap, body: Body, limit: usize) -> Result<Bytes, Failed> {
    let declared = headers
        .get(CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok())
        .and_then(|length| length.parse::<u64>().ok());
    let too_large = || {
        unreadable(
            StatusCode::PAYLOAD_TOO_LARGE,
            "FST_ERR_CTP_BODY_TOO_LARGE",
            "Request body is too large",
        )
    };
    if declared.is_some_and(|length| length > limit as u64) {
        return Err(too_large());
    }
    to_bytes(body, limit).await.map_err(|_| match declared {
        Some(_) => unreadable(
            StatusCode::BAD_REQUEST,
            "FST_ERR_CTP_INVALID_CONTENT_LENGTH",
            "Request body size did not match Content-Length",
        ),
        None => too_large(),
    })
}

// Read as secure-json-parse reads it: a mark at the start saying the text is UTF-8 is passed over,
// and an object that would change what every object in JavaScript inherits is refused. Nothing in
// Rust inherits from it, so it is refused only so that such a request is answered as it always has
// been.
fn json_in(bytes: &[u8]) -> Result<Value, Failed> {
    if bytes.is_empty() {
        return Err(unreadable(
            StatusCode::BAD_REQUEST,
            "FST_ERR_CTP_EMPTY_JSON_BODY",
            "Body cannot be empty when content-type is set to 'application/json'",
        ));
    }
    let invalid = || {
        unreadable(
            StatusCode::BAD_REQUEST,
            "FST_ERR_CTP_INVALID_JSON_BODY",
            "Body is not valid JSON but content-type is set to 'application/json'",
        )
    };
    let text = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
    // Left out before what is refused is looked for, so that a name is judged as it will be read.
    let said = without_null_characters(serde_json::from_slice(text).map_err(|_| invalid())?);
    if reaches_the_prototype(&said) {
        return Err(invalid());
    }
    Ok(said)
}

// UTF-8's byte order mark.
const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

// `said` with every null character left out of its text, the names of its fields among it
// (errors.feature). Postgres refuses text holding one, so one that reached the database failed
// what was being written as the server failing. It is left out rather than refused, since nobody
// means one and nobody told of one could find it on screen to take it out, and it is left out here,
// where every body is read, so that no route or rule sees one. Two names that are the same once it
// is left out are one field, holding what one of them said: which is not chosen, since a reader
// who means neither of them sends neither. The event store has the same of its own
// (`batching_connection.rs`), since this crate does not use the infrastructure's.
fn without_null_characters(said: Value) -> Value {
    match said {
        Value::String(text) if text.contains('\0') => Value::String(text.replace('\0', "")),
        Value::Array(each) => Value::Array(each.into_iter().map(without_null_characters).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(name, value)| {
                    let name = if name.contains('\0') {
                        name.replace('\0', "")
                    } else {
                        name
                    };
                    (name, without_null_characters(value))
                })
                .collect(),
        ),
        other => other,
    }
}

// Whether an object anywhere in `said` has a field `__proto__`, or a field `constructor` that is
// an object with a field `prototype`, which is what secure-json-parse refuses.
fn reaches_the_prototype(said: &Value) -> bool {
    match said {
        Value::Object(fields) => {
            fields.contains_key("__proto__")
                || fields
                    .get("constructor")
                    .and_then(Value::as_object)
                    .is_some_and(|constructor| constructor.contains_key("prototype"))
                || fields.values().any(reaches_the_prototype)
        }
        Value::Array(each) => each.iter().any(reaches_the_prototype),
        _ => false,
    }
}

// Each field as text, and a field sent more than once as the list of what it was sent.
fn form_in(bytes: &[u8]) -> Value {
    let mut fields = Map::new();
    for (name, value) in form_urlencoded::parse(bytes) {
        let value = Value::String(value.into_owned());
        match fields.get_mut(name.as_ref()) {
            Some(Value::Array(sent)) => sent.push(value),
            Some(first) => *first = Value::Array(vec![first.take(), value]),
            None => {
                fields.insert(name.into_owned(), value);
            }
        }
    }
    Value::Object(fields)
}

fn unsupported() -> Failed {
    unreadable(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "FST_ERR_CTP_INVALID_MEDIA_TYPE",
        "Unsupported Media Type",
    )
}

// Coded as it always has been, which is also what the mapping logs it as information by
// (errors.rs).
fn unreadable(status: StatusCode, code: &'static str, message: &str) -> Failed {
    Failed(Box::new(WithStatus::new(status, message).coded(code)))
}

/// What a caller sent under `field`, where it is text, and nothing typed where it is not: a value
/// of any other kind was not typed into anything, and is refused as nothing typed would be rather
/// than failing on the way in.
#[must_use]
pub fn text_of(body: &Value, field: &str) -> String {
    body.get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The text sent under `field`, and nothing where none was, which a block's update takes as leaving
/// its tie break as it was, as `optionalTextOf` reads it.
#[must_use]
pub fn optional_text_of(body: &Value, field: &str) -> Option<String> {
    body.get(field).and_then(Value::as_str).map(str::to_owned)
}

/// What a caller sent under `field`, where it is a number, and not a number where it is not, which
/// the application refuses as it refuses any number that breaks its rules.
#[must_use]
pub fn number_of(body: &Value, field: &str) -> f64 {
    body.get(field).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// The numbers sent under `field`, each as [`number_of`] reads one, and none where no list was
/// sent, as `numbersOf` reads them.
#[must_use]
pub fn numbers_of(body: &Value, field: &str) -> Vec<f64> {
    body.get(field)
        .and_then(Value::as_array)
        .map_or_default(|each| {
            each.iter()
                .map(|value| value.as_f64().unwrap_or(f64::NAN))
                .collect()
        })
}

/// A count of a carry forward, as `countOf` reads it: nothing where nothing was typed, the number
/// typed where it is text, as a dialog's field sends it, and no number where it is anything else,
/// so that it is refused as not whole. Only digits, with a sign and a fraction, are read as a
/// number, so that "1e2" and "0x10" are not kept as counts nobody typed.
#[must_use]
pub fn count_of(body: &Value, field: &str) -> Option<f64> {
    match body.get(field) {
        None | Some(Value::Null) => None,
        Some(Value::Number(number)) => Some(number.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(typed)) => {
            let typed = typed.trim();
            (!typed.is_empty()).then(|| written_number(typed))
        }
        Some(_) => Some(f64::NAN),
    }
}

/// What a caller sent under `field`, where it is a yes or a no, and not said where it is anything
/// else, as `yesOrNoOf` reads it.
#[must_use]
pub fn yes_or_no_of(body: &Value, field: &str) -> Option<bool> {
    body.get(field).and_then(Value::as_bool)
}

/// The most hoops a game is played to, as a dialog sends it, read as `maximumHoopsOf` reads it:
/// left out is the usual for the sport, null is no most, a number is that number, and text is read
/// as one where it is only digits. Anything else is no number, so that it is refused rather than
/// taken as none.
#[must_use]
pub fn maximum_hoops_of(body: &Value) -> Maybe<f64> {
    match body.get("maximumHoops") {
        None => Maybe::Absent,
        Some(Value::Null) => Maybe::Null,
        Some(Value::Number(number)) => Maybe::Value(number.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(text)) => Maybe::Value(written_number(text.trim())),
        Some(_) => Maybe::Value(f64::NAN),
    }
}

// Text that is only digits, with a sign and a fraction where it has them, as the number it says,
// and no number where it is anything else.
fn written_number(text: &str) -> f64 {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
    let all_digits =
        |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if all_digits(whole) && all_digits(fraction) {
        text.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// How a competition is played and counted, as its dialog sends it, each said or not, read as
/// `rulesOf` reads it. Nothing where none is, which an update takes as leaving them as they were.
#[must_use]
pub fn rules_of(body: &Value) -> Option<CompetitionRulesSaid> {
    let rules = CompetitionRulesSaid {
        handicap: yes_or_no_of(body, "handicap"),
        draws_allowed: yes_or_no_of(body, "drawsAllowed"),
        world_rankings: yes_or_no_of(body, "worldRankings"),
        maximum_hoops: maximum_hoops_of(body),
        advantage: yes_or_no_of(body, "advantage"),
    };
    let unsaid = rules.handicap.is_none()
        && rules.draws_allowed.is_none()
        && rules.world_rankings.is_none()
        && matches!(rules.maximum_hoops, Maybe::Absent)
        && rules.advantage.is_none();
    (!unsaid).then_some(rules)
}

/// What a player is to be, as the player dialog and an app send it: what is left empty is not said,
/// as `playerFrom` reads it.
#[must_use]
pub fn player_from(body: &Value) -> PlayerRequest {
    let unless_empty = |field: &str| Some(text_of(body, field)).filter(|text| !text.is_empty());
    PlayerRequest {
        name: text_of(body, "name"),
        representing: unless_empty("representing"),
        handicap: unless_empty("handicap"),
        flag: unless_empty("flag"),
        world_ranking_name: unless_empty("worldRankingName"),
        world_ranking_player_id: world_ranking_player_id_of(body),
    }
}

/// The world ranking player a world ranking name was chosen as, as a dialog sends it: nothing where
/// it sent none, or sent it empty, since a name typed is no world ranking player in particular.
#[must_use]
pub fn world_ranking_player_id_of(body: &Value) -> Option<String> {
    Some(text_of(body, "worldRankingPlayerId")).filter(|text| !text.is_empty())
}

/// What a team is to be, as the team dialog and an app send it: its flag is not said where it is
/// left empty, as `teamFrom` reads it.
#[must_use]
pub fn team_from(body: &Value) -> TeamRequest {
    TeamRequest {
        name: text_of(body, "name"),
        short_name: text_of(body, "shortName"),
        flag: Some(text_of(body, "flag")).filter(|text| !text.is_empty()),
    }
}

/// What a player in a team is to be, as the team player dialog and an app send them: their world
/// ranking name is not said where it is left empty, as `teamPlayerFrom` reads it.
#[must_use]
pub fn team_player_from(body: &Value) -> TeamPlayerRequest {
    TeamPlayerRequest {
        name: text_of(body, "name"),
        world_ranking_name: Some(text_of(body, "worldRankingName")).filter(|text| !text.is_empty()),
        world_ranking_player_id: world_ranking_player_id_of(body),
    }
}

/// What a test is to be, as the test dialog and an app send it and `testFrom` reads it: its teams
/// by the part of their ids after `team/`, nothing where none was chosen, and its rules as a
/// competition's are.
#[must_use]
pub fn test_from(body: &Value) -> TestRequest {
    let team = |field: &str| {
        Some(text_of(body, field))
            .filter(|said| !said.is_empty())
            .map(|said| format!("team/{said}"))
    };
    TestRequest {
        first_team: team("firstTeam"),
        second_team: team("secondTeam"),
        starts: text_of(body, "starts"),
        finishes: text_of(body, "finishes"),
        expected_matches: number_of(body, "expectedMatches"),
        best_of: number_of(body, "bestOf"),
        group: Some(text_of(body, "group")),
        rules: rules_of(body),
    }
}

/// What a tournament is to be, as the forms that create one and change one send it: a region or a
/// subtitle left empty is none, and a choice that is not a yes or a no is not said, as
/// `tournamentFrom` reads it.
#[must_use]
pub fn tournament_from(body: &Value) -> TournamentRequest {
    let unless_empty = |field: &str| Some(text_of(body, field)).filter(|text| !text.is_empty());
    let yes_or_no = |field: &str| body.get(field).and_then(Value::as_bool);
    TournamentRequest {
        name: text_of(body, "name"),
        starts: text_of(body, "starts"),
        finishes: text_of(body, "finishes"),
        format: text_of(body, "format"),
        sport: text_of(body, "sport"),
        country: text_of(body, "country"),
        region: unless_empty("region"),
        subtitle: unless_empty("subtitle"),
        level_tests_drawn: yes_or_no("levelTestsDrawn"),
        national: yes_or_no("national"),
        international: yes_or_no("international"),
    }
}
