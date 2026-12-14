//! The script that turns the site's database access on and off (`database_access_cli.feature`).
//!
//! It uses the switch and nothing else: no database, so that it works whether the database is there
//! or not. What it is given and what it says are what the TypeScript site's script is given and
//! says, so that an administrator who knows one knows the other.

use croquetscores_application::database_access::{
    DatabaseAccess, DatabaseAccessCode, DatabaseAccessRefused, MOST_MINUTES_OFF, MOST_WORDS,
};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::trim;

use crate::maintenance::Exit;

/// What the script did, and what it says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseAccessOutcome {
    /// How the script ended.
    pub exit: Exit,
    /// What it said.
    pub said: String,
}

fn usage() -> String {
    format!(
        "Usage:
  db:access off --minutes <minutes> [--text <words>]
                                         turn database access off
  db:access change --from-now <minutes> [--text <words>]
                                         move the expected return, from now
  db:access on                           turn database access on
The minutes are a whole number from 1 to {MOST_MINUTES_OFF}. The
words are what readers are told in place of the usual sentence, up to
{MOST_WORDS} characters, and are the whole of what follows --text."
    )
}

fn failed(said: impl Into<String>) -> DatabaseAccessOutcome {
    DatabaseAccessOutcome {
        exit: Exit::Failure,
        said: said.into(),
    }
}

// What follows the command: the value of its one flag, where it was given one, and the words. Read
// the same way by the script that rebuilds the read models (rebuild_read_models_cli.rs), which takes
// its minutes as this takes them, so that the same words do the same in either.
pub(crate) struct Flags {
    pub(crate) value: Option<String>,
    pub(crate) text: Option<String>,
}

// Each flag the command takes, given once, with a value after it. Anything else is refused, so
// that a flag that does nothing is never taken for one that did. The words are the whole of what
// follows --text, so that they need no quoting, and are last.
pub(crate) fn flags_of(words: &[String], allowed: &str) -> Option<Flags> {
    let mut value = None;
    let mut given = false;
    let mut index = 0;
    while index < words.len() {
        if words[index] == "--text" {
            return Some(Flags {
                value,
                text: Some(words[index + 1..].join(" ")),
            });
        }
        if words[index] != allowed || given {
            return None;
        }
        // The flag with nothing after it is a flag given and no value, which is the same as the
        // flag not being given: the minutes are needed.
        given = true;
        value = words.get(index + 1).cloned();
        index += 2;
    }
    Some(Flags { value, text: None })
}

// What is not a number is not a whole number, which is the switch's to say
// (file_database_access.feature), so the rules are in one place. Read as the TypeScript site reads
// a number from text, so that the same words do the same in either site's script: no number at all
// where it is blank.
pub(crate) fn minutes_of(text: &str) -> f64 {
    let text = trim(text);
    if text.is_empty() {
        return f64::NAN;
    }
    number_of(text)
}

// A number as the TypeScript site reads one from text that is not blank: a whole number in
// hexadecimal, octal or binary after 0x, 0o or 0b with no sign, or a decimal with a sign, a point
// and an exponent where it has them. What Rust's own reading takes besides, as "inf" and "nan", is
// infinite or no number, which the switch refuses as not whole just as it does what the TypeScript
// site reads as no number, so it is not looked for.
fn number_of(text: &str) -> f64 {
    let lowered = text.get(..2).map(str::to_ascii_lowercase);
    let radix = match lowered.as_deref() {
        Some("0x") => Some(16),
        Some("0o") => Some(8),
        Some("0b") => Some(2),
        _ => None,
    };
    if let Some(radix) = radix {
        let digits = &text[2..];
        if digits.is_empty() {
            return f64::NAN;
        }
        // Added up as the number the computer holds. Past 2^53 that can come out a little
        // differently from the TypeScript site's, which is refused as more than a day either way.
        return digits
            .chars()
            .try_fold(0.0_f64, |sum, each| {
                each.to_digit(radix)
                    .map(|digit| sum * f64::from(radix) + f64::from(digit))
            })
            .unwrap_or(f64::NAN);
    }
    text.parse().unwrap_or(f64::NAN)
}

/// What is said to an administrator of what the switch refused. Each code by name, so that a new
/// one is not said as another.
#[must_use]
pub fn refusal_said(code: DatabaseAccessCode) -> String {
    match code {
        DatabaseAccessCode::MinutesNotWhole => "The minutes must be a whole number.".to_owned(),
        DatabaseAccessCode::MinutesOutOfRange => {
            format!("The minutes must be from 1 to {MOST_MINUTES_OFF}.")
        }
        DatabaseAccessCode::WordsTooLong => {
            format!("The words must be no more than {MOST_WORDS} characters.")
        }
        DatabaseAccessCode::NotOff => "Database access is not off.".to_owned(),
        DatabaseAccessCode::AlreadyOff => "Database access is off already.".to_owned(),
    }
}

/// The script's work, with the arguments as the command line gives them
/// (`database_access_cli.feature`).
///
/// # Errors
///
/// Where the switch could not be changed for any reason but that it refused, as a file that could
/// not be written.
pub async fn run_database_access(
    args: &[String],
    access: &dyn DatabaseAccess,
    now: &(dyn Fn() -> ReadOnlyDate + Send + Sync),
) -> Result<DatabaseAccessOutcome, Failure> {
    let (command, rest) = args
        .split_first()
        .map_or(("", &[][..]), |(command, rest)| (command.as_str(), rest));

    if command == "on" {
        if !rest.is_empty() {
            return Ok(failed(usage()));
        }
        access.turn_on().await?;
        return Ok(DatabaseAccessOutcome {
            exit: Exit::Success,
            said: "Database access is on.".to_owned(),
        });
    }

    let off = match command {
        "off" => true,
        "change" => false,
        _ => return Ok(failed(usage())),
    };
    let Some(flags) = flags_of(rest, if off { "--minutes" } else { "--from-now" }) else {
        return Ok(failed(usage()));
    };
    let Some(value) = flags.value else {
        return Ok(failed(if off {
            "The minutes are needed: --minutes <minutes>."
        } else {
            "The minutes from now are needed: --from-now <minutes>."
        }));
    };

    let minutes = minutes_of(&value);
    let changed = if off {
        access.turn_off(minutes, now(), flags.text.as_deref()).await
    } else {
        access
            .move_return(minutes, now(), flags.text.as_deref())
            .await
    };
    if let Err(failure) = changed {
        let Some(refused) = failure.downcast_ref::<DatabaseAccessRefused>() else {
            return Err(failure);
        };
        return Ok(failed(refusal_said(refused.code())));
    }
    // Whole and from 1 to the most, or the switch would have refused it, so it is said as the
    // whole number it is, as the TypeScript site says it.
    Ok(DatabaseAccessOutcome {
        exit: Exit::Success,
        said: if off {
            format!("Database access is off for {minutes} minutes.")
        } else {
            format!("{minutes} minutes are now expected.")
        },
    })
}
