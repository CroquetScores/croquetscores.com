//! Never Google's script in a scenario's browser: a stand-in the scenario can see into, or nothing
//! at all. Its token says whether it was asked for before or after the reader typed anything,
//! which is what a scenario about when the token is asked for looks at, and it leaves what it was
//! asked for the token for where a scenario can read it. What the site makes of the
//! token is the site's, told by the control (control.rs).
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cucumber::given;
use playwright_rs::BrowserContext;
use playwright_rs::protocol::FulfillOptions;
use serde_json::json;

use super::super::running::control::{Method, RecaptchaSaid, call, tell_recaptcha};
use super::super::world::WebWorld;

// The action is kept in the browser's session and not on the page, since the form is sent as soon as
// the token is made, and what the page held goes with it.
const SCRIPT: &str = r#"
window.grecaptcha = {
  ready: function (then) { then(); },
  execute: function (key, said) {
    sessionStorage.setItem("the action asked for", said.action);
    var typed = document.getElementsByName("emailAddress")[0];
    return Promise.resolve(
      typed && typed.value !== ""
        ? "a token asked for once the form was filled in"
        : "a token asked for before anything was typed"
    );
  }
};"#;

/// A service the site asks.
#[derive(Clone, Copy, Debug)]
pub enum Service {
    /// Google's reCAPTCHA, which judges whether a reader is a person.
    Recaptcha,
    /// Have I Been Pwned, which says whether a password has been seen in a breach.
    HaveIBeenPwned,
}

/// Takes a service the site asks down, or brings it back.
///
/// # Panics
///
/// Where the site will not be told.
pub async fn take_down(service: Service, down: bool) {
    let service = match service {
        Service::Recaptcha => "reCAPTCHA",
        Service::HaveIBeenPwned => "Have I Been Pwned",
    };
    let answer = call(
        Method::Post,
        "/services",
        Some(json!({ "service": service, "down": down })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not be told: {}.",
        answer.status
    );
}

/// Has `context` hand the page the stand-in for Google's script, or none where `blocked` says.
///
/// # Panics
///
/// Where the browser will not route the script.
pub async fn stand_in_for_recaptcha(context: &BrowserContext, blocked: Arc<AtomicBool>) {
    context
        .route("https://www.google.com/recaptcha/**", move |route| {
            let blocked = blocked.load(Ordering::SeqCst);
            async move {
                if blocked {
                    route.abort(None).await
                } else {
                    route
                        .fulfill(
                            FulfillOptions::builder()
                                .content_type("text/javascript".to_owned())
                                .body_string(SCRIPT)
                                .build(),
                        )
                        .await
                }
            }
        })
        .await
        .expect("Google's script routed to the stand-in");
}

/// What the page last asked Google's script for a token for.
///
/// # Panics
///
/// Where the browser cannot be asked.
pub async fn action_asked_for(world: &WebWorld) -> Option<String> {
    world
        .page()
        .evaluate::<Option<String>>(r#"sessionStorage.getItem("the action asked for")"#, ())
        .await
        .expect("what the token was asked for")
}

// As the script is when the first of its files loads and the rest does not: what it was asked waits
// for ever. Done to the page that is open, so it is said once the page is.
#[given("Google's script never answers")]
async fn googles_script_never_answers(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<()>("window.grecaptcha.ready = function () {}", ())
        .await
        .expect("the stand-in kept from answering");
}

// Told so rather than left as it is, though a person is what the stand-in judges until it is told:
// the scenario is about a person being judged one.
#[given("reCAPTCHA judges the reader a person")]
async fn recaptcha_judges_the_reader_a_person(_world: &mut WebWorld) {
    tell_recaptcha(&RecaptchaSaid {
        judgement: Some("a person".to_owned()),
        down: None,
    })
    .await;
}

#[given("reCAPTCHA judges the reader not a person")]
async fn recaptcha_judges_the_reader_not_a_person(_world: &mut WebWorld) {
    tell_recaptcha(&RecaptchaSaid {
        judgement: Some("not a person".to_owned()),
        down: None,
    })
    .await;
}
