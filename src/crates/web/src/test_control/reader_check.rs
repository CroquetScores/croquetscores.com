//! What judges whoever is registering or asking for a way back in, and says whether a password has been breached, for a site
//! with the test control (`test_control/reader_check.feature`): never Google, and never Have I Been
//! Pwned, which a spec run has no business asking, but whatever the scenario says.
//!
//! Part of the test control, and guarded as it is: made by the composition root only for a site
//! given a token (server.rs), and told only by the control's own routes, which answer only to the
//! token (`test_control.rs`). A site given no token has none, and asks the services themselves.

use std::fmt;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_domain::refused::Refused;
use serde_json::Value;

use super::answering::{body_of, refused};
use crate::readers::reader_check::{GuardedForm, Judgement, ReaderCheck};

/// A key of the scenarios' own, so that a page asks for Google's script as it would with
/// reCAPTCHA's, and a scenario can tell the stand-in is what judges.
pub const STAND_IN_SITE_KEY: &str = "the scenarios' reCAPTCHA site key";

/// The services a scenario can take down, which a site under test would otherwise ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    /// Google's reCAPTCHA, which judges a reader.
    Recaptcha,
    /// Have I Been Pwned, which says whether a password has been breached.
    HaveIBeenPwned,
}

/// What refuses to be read as a service the site asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAService;

impl fmt::Display for NotAService {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a service the site asks")
    }
}

impl std::error::Error for NotAService {}

impl FromStr for Service {
    type Err = NotAService;

    /// The service called `name`, as a scenario names it. A service the site does not ask is
    /// refused.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "reCAPTCHA" => Ok(Self::Recaptcha),
            "Have I Been Pwned" => Ok(Self::HaveIBeenPwned),
            _ => Err(NotAService),
        }
    }
}

/// A token the stand-in was asked to judge, and the form it came with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenAsked {
    /// The token, as the page sent it.
    pub token: String,
    /// The form it was judged for.
    pub form: GuardedForm,
}

// What a scenario has said, and what the stand-in was asked.
#[derive(Debug)]
struct Told {
    judgement: Judgement,
    recaptcha_down: bool,
    have_i_been_pwned_down: bool,
    tokens: Vec<TokenAsked>,
}

impl Default for Told {
    // A person, and both services up, until a scenario says otherwise.
    fn default() -> Self {
        Self {
            judgement: Judgement::APerson,
            recaptcha_down: false,
            have_i_been_pwned_down: false,
            tokens: Vec::new(),
        }
    }
}

/// The stand-in for reCAPTCHA and Have I Been Pwned on a site with the test control.
///
/// Shared between the site, which asks it, and the control, which tells it, so what it is told is
/// held behind a lock.
#[derive(Debug, Default)]
pub struct StandInReaderCheck {
    told: Mutex<Told>,
}

impl StandInReaderCheck {
    /// Judges every reader from now on as `judgement` says.
    pub fn tell(&self, judgement: Judgement) {
        self.lock().judgement = judgement;
    }

    /// Takes `service` down, so that it cannot be reached, or brings it back.
    pub fn take_down(&self, service: Service, down: bool) {
        let mut told = self.lock();
        match service {
            Service::Recaptcha => told.recaptcha_down = down,
            Service::HaveIBeenPwned => told.have_i_been_pwned_down = down,
        }
    }

    /// The tokens the stand-in was asked to judge, in the order it was asked.
    #[must_use]
    pub fn tokens(&self) -> Vec<TokenAsked> {
        self.lock().tokens.clone()
    }

    /// Puts the stand-in back as it was made, as the site does when it forgets what it kept.
    pub fn reset(&self) {
        *self.lock() = Told::default();
    }

    // A lock poisoned by a panic elsewhere still holds whole values, since none is written halfway,
    // so it is read rather than passed on as a second panic, as the control's clock is.
    fn lock(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl ReaderCheck for StandInReaderCheck {
    // Every token is kept, a blank one and one asked while reCAPTCHA is down included, since a
    // scenario asks what the page sent and not what was judged. A form carrying no token, or a
    // blank one, is not judged here exactly as it is not by reCAPTCHA, whose own check never asks
    // Google about one, so that holds whether or not it is down. Taken down, it is refused with
    // reCAPTCHA's own code, so that the page tells it from a judgement as it tells reCAPTCHA's.
    async fn judge(&self, form: GuardedForm, token: Option<&str>) -> Result<Judgement, Refused> {
        let mut told = self.lock();
        if let Some(token) = token {
            told.tokens.push(TokenAsked {
                token: token.to_owned(),
                form,
            });
        }
        if token.is_none_or(|token| token.trim().is_empty()) {
            return Ok(Judgement::NoJudgement);
        }
        if told.recaptcha_down {
            return Err(Refused::new(
                "RecaptchaReaderCheck.Unreachable",
                "The scenario has taken reCAPTCHA down.",
            ));
        }
        Ok(told.judgement)
    }

    fn site_key(&self) -> Option<&str> {
        Some(STAND_IN_SITE_KEY)
    }
}

#[async_trait]
impl BreachedPasswords for StandInReaderCheck {
    // Never Have I Been Pwned, so nothing is breached, unless the scenario has taken it down.
    async fn is_breached(&self, _password: &str) -> Result<bool, Failure> {
        if self.lock().have_i_been_pwned_down {
            return Err(Box::new(Refused::new(
                "BreachedPasswords.Unreachable",
                "The scenario has taken Have I Been Pwned down.",
            )));
        }
        Ok(false)
    }
}

/// The control's routes that tell the stand-in, and ask what it was asked, beneath the control's
/// prefix, which the control puts among its own (`test_control.rs`), so that they answer only to
/// its token.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub(crate) fn routes(stand_in: &Arc<StandInReaderCheck>) -> Router {
    let (taken_down, told, asked) = (
        Arc::clone(stand_in),
        Arc::clone(stand_in),
        Arc::clone(stand_in),
    );
    Router::new()
        .route(
            "/__test/services",
            post(move |request: Request| take_down(Arc::clone(&taken_down), request)),
        )
        .route(
            "/__test/recaptcha",
            post(move |request: Request| tell(Arc::clone(&told), request)),
        )
        .route(
            "/__test/recaptcha/tokens",
            get(move || {
                let tokens = tokens(&asked);
                async move { tokens }
            }),
        )
}

// reCAPTCHA told how to judge, as `{"judgement": "not a person"}` says: a person or not a person,
// and nothing else, which is refused. A body that says no judgement at all is answered as done and
// changes nothing. A body not sent as JSON is refused, as taking a service down refuses one, so
// that a caller who meant to say a judgement is not told it was heard. That includes a call with
// no body at all: nothing it could have meant is lost by refusing it.
async fn tell(stand_in: Arc<StandInReaderCheck>, request: Request) -> Response {
    let Some(said) = body_of(request).await else {
        return refused("TestControl.NotAJudgement");
    };
    let Some(judgement) = said.get("judgement") else {
        return StatusCode::OK.into_response();
    };
    let judgement = match judgement.as_str() {
        Some("a person") => Judgement::APerson,
        Some("not a person") => Judgement::NotAPerson,
        _ => return refused("TestControl.NotAJudgement"),
    };
    stand_in.tell(judgement);
    StatusCode::OK.into_response()
}

// Every token, a blank one and one asked while reCAPTCHA was down included, since a scenario asks
// what the page sent, and not only what was judged. Beside them, in the same order, what Google
// would have been told the form of each was.
fn tokens(stand_in: &StandInReaderCheck) -> Response {
    let (tokens, actions): (Vec<_>, Vec<_>) = stand_in
        .tokens()
        .into_iter()
        .map(|asked| (asked.token, asked.form.action()))
        .unzip();
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::json!({ "tokens": tokens, "actions": actions }).to_string(),
    )
        .into_response()
}

// A service taken down, or brought back, as `{"service": "reCAPTCHA", "down": true}` says, as a
// scenario about the site being unable to reach it says. A service the site does not ask, or a
// body that does not say whether it is down, is refused; so is a body not sent as JSON: either
// way nothing is taken down.
async fn take_down(stand_in: Arc<StandInReaderCheck>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let service = said
        .get("service")
        .and_then(Value::as_str)
        .and_then(|name| name.parse::<Service>().ok());
    let down = said.get("down").and_then(Value::as_bool);
    let (Some(service), Some(down)) = (service, down) else {
        return refused("TestControl.NotAService");
    };
    stand_in.take_down(service, down);
    StatusCode::OK.into_response()
}
