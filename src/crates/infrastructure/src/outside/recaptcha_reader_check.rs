//! Judging whether whoever sent a form is a person, with reCAPTCHA v3. Google's script runs in
//! the reader's browser and hands the form a token; this sends that token to Google with the site's
//! secret key, and Google answers with a score between 0 and 1: how likely it thinks it is that a
//! person rather than a program filled the form in.
//!
//! Nothing stands between the application and this, and nothing is meant to: reCAPTCHA is the only
//! way a reader is judged here, so the failure a caller handles is named for reCAPTCHA rather than
//! for a trait that would have only ever had one thing behind it (`recaptcha_reader_check.feature`
//! says why).

use std::time::Duration;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::refused::Refused;
use serde_json::Value;

use crate::outside::outside_answer::read_at_most;

/// Where Google answers a token.
pub const RECAPTCHA_SITE_VERIFY: &str = "https://www.google.com/recaptcha/api/siteverify";

/// How long to wait for it: long enough for Google on a slow day, and short enough that a reader
/// sending a form is not left waiting on it rather than told to try again.
pub const DEFAULT_WAIT: Duration = Duration::from_secs(3);

/// The score at and above which a reader is taken to be a person.
pub const PERSON_SCORE: f64 = 0.5;

/// The longest a token may be and still be one of Google's, in bytes. Theirs are a few thousand, and
/// this leaves room for them to grow. Google answers a request far too large with a failure, which
/// is no judgement, so a longer one is not sent: a caller that lets a reader nobody could judge
/// through would otherwise be got past by sending one.
pub const LONGEST_TOKEN: usize = 16 * 1024;

// The most of an answer that is read. One of Google's is a few hundred bytes; an answer that runs
// on past this is not one, and is not read to its end to find out.
const MOST_READ: usize = 64 * 1024;

/// What the check makes of a reader.
///
/// No judgement is not the same as not a person: it is a form that carried no token at all, from a
/// browser that did not run the script. What to do about that is the caller's to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judgement {
    /// Google thinks a person filled the form in.
    APerson,
    /// Google thinks a program did, or will not stand behind the token.
    NotAPerson,
    /// The form carried no token.
    NoJudgement,
}

// A judgement that could not be made. Named by a code, because the code is the contract: what an
// unjudged reader means, letting them through or suspending registering until Google is back, is
// the caller's to say, and the caller tells this apart from a judgement by the code.
fn unreachable(what: &str) -> Refused {
    Refused::new(
        "RecaptchaReaderCheck.Unreachable",
        format!("Google {what}, so the reader could not be judged."),
    )
}

/// The check, sending tokens to `verify_url` with the site's secret key.
pub struct RecaptchaReaderCheck {
    secret_key: String,
    verify_url: String,
    client: reqwest::Client,
}

// Written by hand so that the secret key is in no log, however the check comes to be shown.
impl std::fmt::Debug for RecaptchaReaderCheck {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RecaptchaReaderCheck")
            .field("verify_url", &self.verify_url)
            .finish_non_exhaustive()
    }
}

impl RecaptchaReaderCheck {
    /// A check sending tokens to `verify_url` with `secret_key`, waiting `wait` for an answer.
    ///
    /// # Errors
    ///
    /// The HTTP client's failure to be made.
    pub fn new(secret_key: &str, verify_url: &str, wait: Duration) -> Result<Self, Failure> {
        Ok(Self {
            secret_key: secret_key.to_owned(),
            verify_url: verify_url.to_owned(),
            // Redirects are not followed: an answer that sends the check somewhere else is not
            // Google's, and following it would send the secret key wherever it pointed.
            client: reqwest::Client::builder()
                .timeout(wait)
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        })
    }

    /// What to make of whoever sent a form carrying `token`, which has to have been minted for
    /// `action`: an answer for something else is an answer about another form, replayed here.
    ///
    /// # Errors
    ///
    /// `RecaptchaReaderCheck.Unreachable` when Google could not be reached, so that a reader nobody
    /// judged is neither let through nor turned away here.
    pub async fn judge(&self, token: Option<&str>, action: &str) -> Result<Judgement, Refused> {
        let Some(token) = token.filter(|token| !token.trim().is_empty()) else {
            return Ok(Judgement::NoJudgement);
        };

        if token.len() > LONGEST_TOKEN {
            return Ok(Judgement::NotAPerson);
        }

        let answer = self.ask(token).await?;

        // A token Google disowns, one it never minted, one gone stale, one it has already been
        // shown, is not a person rather than no judgement: the script did run, and produced
        // something Google will not stand behind.
        if answer.get("success") != Some(&Value::Bool(true)) {
            return Ok(Judgement::NotAPerson);
        }
        // An answer for another form says nothing about this one, however good its score, so it is
        // worth no more than no answer at all.
        if answer.get("action").and_then(Value::as_str) != Some(action) {
            return Ok(Judgement::NotAPerson);
        }
        // A score that is not a number is no score.
        let a_person = answer
            .get("score")
            .and_then(Value::as_f64)
            .is_some_and(|score| score >= PERSON_SCORE);
        Ok(if a_person {
            Judgement::APerson
        } else {
            Judgement::NotAPerson
        })
    }

    // Google's answer for `token`: JSON that says whether it succeeded. Anything without that is
    // not one of Google's answers, a page from a proxy say, or something that is not JSON at all.
    async fn ask(&self, token: &str) -> Result<Value, Refused> {
        let asked = || unreachable("could not be reached, or did not answer in time");
        let mut response = self
            .client
            .post(&self.verify_url)
            .form(&[("secret", self.secret_key.as_str()), ("response", token)])
            .send()
            .await
            .map_err(|_| asked())?;
        if !response.status().is_success() {
            return Err(unreachable(&format!("answered {}", response.status())));
        }
        let not_an_answer = || unreachable("answered with something other than an answer");
        let body = read_at_most(&mut response, MOST_READ)
            .await
            .ok_or_else(not_an_answer)?;
        serde_json::from_slice::<Value>(&body)
            .ok()
            .filter(|read| read.get("success").is_some())
            .ok_or_else(not_an_answer)
    }
}
