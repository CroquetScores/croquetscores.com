//! Never Google's script in a scenario's browser: a stand-in the scenario can see into, or nothing
//! at all. Its token says whether it was asked for before or after the reader typed anything,
//! which is what a scenario about when the token is asked for looks at. What the site makes of the
//! token is the site's, told by the control (control.rs). The TypeScript harness's was
//! `specs/web/support/recaptcha.ts`.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cucumber::given;
use playwright_rs::BrowserContext;
use playwright_rs::protocol::FulfillOptions;
use serde_json::json;

use super::control::{Method, RecaptchaSaid, call, tell_recaptcha};
use super::world::WebWorld;

const SCRIPT: &str = r#"
window.grecaptcha = {
  ready: function (then) { then(); },
  execute: function () {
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

#[given("reCAPTCHA judges the reader not a person")]
async fn recaptcha_judges_the_reader_not_a_person(_world: &mut WebWorld) {
    tell_recaptcha(&RecaptchaSaid {
        judgement: Some("not a person".to_owned()),
        down: None,
    })
    .await;
}
