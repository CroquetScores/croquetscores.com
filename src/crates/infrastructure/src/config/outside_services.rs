//! What the site is configured with, in `config.rs`: the mail server, reCAPTCHA, the search engines
//! and Advantage Golf Croquet.

use crate::config::said;
use crate::email::smtp_email_sender::SmtpSettings;
use std::collections::HashMap;
use std::hash::BuildHasher;
use url::Url;

use super::{RecaptchaKeys, quoted, whole_number};

// All four or none. Set in part, the site would quietly write its email to files on a machine
// meant to send it, and nobody would be told, so a mail server set in part stops the site
// starting instead. The password is read as it is written, since a password may end in a space;
// a blank one is still none, as every blank setting is.
pub(super) fn read_smtp<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<SmtpSettings> {
    const KEYS: [&str; 4] = ["SMTP_HOST", "SMTP_PORT", "SMTP_USER_NAME", "SMTP_PASSWORD"];
    let (given, missing): (Vec<&str>, Vec<&str>) = KEYS
        .into_iter()
        .partition(|key| said(settings, key).is_some());
    if given.is_empty() {
        return None;
    }
    if !missing.is_empty() {
        problems.push(format!(
            "{} must be set when {} {}, or none of them.",
            missing.join(", "),
            given.join(", "),
            if given.len() == 1 { "is" } else { "are" }
        ));
        return None;
    }
    let written = said(settings, "SMTP_PORT")?;
    let Some(port) = whole_number(written)
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port >= 1)
    else {
        problems.push(format!(
            "SMTP_PORT must be a whole number between 1 and 65535, not {}.",
            quoted(written)
        ));
        return None;
    };
    Some(SmtpSettings {
        host: said(settings, "SMTP_HOST")?.to_owned(),
        port,
        user_name: said(settings, "SMTP_USER_NAME")?.to_owned(),
        password: settings.get("SMTP_PASSWORD")?.clone(),
        certificate_authority: None,
    })
}

pub(super) fn read_recaptcha_keys<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
) -> Option<RecaptchaKeys> {
    Some(RecaptchaKeys {
        site_key: said(settings, "RECAPTCHA_SITE_KEY")?.to_owned(),
        secret_key: said(settings, "RECAPTCHA_SECRET_KEY")?.to_owned(),
    })
}

// Yes or no and nothing else, however it is capitalised, because a misspelling left to mean one of
// them would have to mean the one that lets the site be found, or else a site that was meant to be
// would never be.
pub(super) fn read_search_engines_welcome<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> bool {
    let key = "SEARCH_ENGINES_WELCOME";
    let Some(written) = said(settings, key) else {
        return false;
    };
    match written.to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => {
            problems.push(format!(
                "{key} must be true or false, not {}.",
                quoted(written)
            ));
            false
        }
    }
}

// Yes or no and nothing else, however it is capitalised: a misspelling left to mean one of them
// would have to mean the one that offers a major change before it was meant to be, or else one
// that was meant to be offered would quietly never be.
pub(super) fn read_advantage_golf_croquet<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> bool {
    let key = "ADVANTAGE_GOLF_CROQUET";
    let Some(written) = said(settings, key) else {
        return false;
    };
    match written.to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => {
            problems.push(format!(
                "{key} must be true or false, not {}.",
                quoted(written)
            ));
            false
        }
    }
}

pub(super) fn is_web_address(written: &str) -> bool {
    Url::parse(written).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}
