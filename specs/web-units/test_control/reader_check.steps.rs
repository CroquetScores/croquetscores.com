//! The steps of `test_control/reader_check.feature`, carried out against the test control's
//! stand-in for reCAPTCHA and Have I Been Pwned
//! (`src/crates/web/src/test_control/reader_check.rs`), asked alone, and against the application
//! as the composition root builds it (`src/crates/web/src/serving/server.rs`), over Postgres, for
//! which the site judges its readers and asks about passwords with, and whether its control tells
//! that one. Not a harness of cargo's: cucumber reads the feature and calls these, and there are no
//! tests besides (`AI.md` section 1).
//!
//! The site is asked in process, as `test_control.steps.rs` asks it, so that no socket is opened,
//! and built as the site runs, since the stand-in is what it is built with.
use crate::application;

use std::sync::Arc;

use application::Built;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_web::readers::reader_check::{GuardedForm, Judgement, ReaderCheck};
use croquetscores_web::serving::server::Application;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use croquetscores_web::test_control::reader_check::{
    STAND_IN_SITE_KEY, Service, StandInReaderCheck, TokenAsked,
};
use cucumber::{World, given, then, when};
use serde_json::json;

/// More than any answer here could be.
const BODY_LIMIT: usize = 1024 * 1024;

/// A site, or the stand-in asked alone, and what the scenario had judged and asked.
#[derive(Debug, Default, World)]
struct ReaderCheckSite {
    /// What the site is told besides what every scenario's is.
    settings: Vec<(String, String)>,
    built: Option<Built<SiteEvents>>,
    /// The token the site was given, which a call to its control carries.
    token: Option<String>,
    stand_in: Option<Arc<StandInReaderCheck>>,
    judged: Option<Result<Judgement, Refused>>,
    /// The tokens the control told of.
    tokens_told: Option<serde_json::Value>,
    asked: Option<Result<bool, Failure>>,
}

impl ReaderCheckSite {
    /// The site the scenario started.
    ///
    /// # Panics
    ///
    /// Where the site was not started.
    fn site(&self) -> &Application {
        self.built
            .as_ref()
            .expect("The site was not started.")
            .application()
    }

    /// The stand-in the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no stand-in.
    fn stand_in(&self) -> &StandInReaderCheck {
        self.stand_in.as_ref().expect("There is no stand-in.")
    }

    fn settings(&self) -> Vec<(&str, &str)> {
        self.settings
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect()
    }

    /// A call to the site's control, carrying its token, which has to be answered as done, and
    /// what it answered with.
    ///
    /// # Panics
    ///
    /// Where the site was not started or was given no token, where the control does not answer the
    /// call as done, or where its answer cannot be read.
    async fn control(
        &mut self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> serde_json::Value {
        let token = self.token.clone().expect("The site was given no token.");
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(TEST_CONTROL_HEADER, token);
        let body = match body {
            Some(body) => {
                request = request.header(CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let answer = self
            .built
            .as_mut()
            .expect("The site was not started.")
            .ask(request.body(body).expect("a request"))
            .await;
        assert!(answer.status().is_success(), "{answer:?}");
        let body = to_bytes(answer.into_body(), BODY_LIMIT)
            .await
            .expect("the answer's body");
        serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null)
    }

    /// What the reader was judged, or what the judging was refused with.
    ///
    /// # Panics
    ///
    /// Where nothing was judged.
    fn judged(&self) -> Result<&Judgement, &Refused> {
        self.judged.as_ref().expect("Nothing was judged.").as_ref()
    }

    /// What a password was told to be, or what the asking failed with.
    ///
    /// # Panics
    ///
    /// Where no password was asked about.
    fn asked(&self) -> Result<&bool, &Failure> {
        self.asked
            .as_ref()
            .expect("No password was asked about.")
            .as_ref()
    }

    /// The token the stand-in kept `nth` of, counting from nothing.
    ///
    /// # Panics
    ///
    /// Where the scenario made no stand-in, or it kept no token `nth`.
    fn told(&self, nth: usize) -> TokenAsked {
        let tokens = self.stand_in().tokens();
        tokens
            .get(nth)
            .cloned()
            .unwrap_or_else(|| panic!("Token {} was not kept, of {tokens:?}.", nth + 1))
    }
}

/// The form a scenario names.
///
/// # Panics
///
/// Where `name` is no form the site guards.
fn form_called(name: &str) -> GuardedForm {
    match name {
        "registering" => GuardedForm::Registering,
        "asking for a way back in" => GuardedForm::AskingForAWayBackIn,
        other => panic!("{other:?} is no form the site guards."),
    }
}

/// The service a scenario names, which has to be one the stand-in can take down.
///
/// # Panics
///
/// Where `name` is not a service the site asks.
fn service(name: &str) -> Service {
    name.parse::<Service>()
        .unwrap_or_else(|_| panic!("{name:?} is not a service the site asks."))
}

#[given(expr = "the reCAPTCHA site key {string}")]
fn the_recaptcha_site_key(world: &mut ReaderCheckSite, key: String) {
    world.settings.push(("RECAPTCHA_SITE_KEY".to_owned(), key));
}

#[given(expr = "the reCAPTCHA secret key {string}")]
fn the_recaptcha_secret_key(world: &mut ReaderCheckSite, key: String) {
    world
        .settings
        .push(("RECAPTCHA_SECRET_KEY".to_owned(), key));
}

/// Starts the site as it runs, told the scenario's settings, with no test control.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site's settings are refused, or the site
/// cannot be built from them.
#[given("a site given no token")]
async fn a_site_given_no_token(world: &mut ReaderCheckSite) {
    world.built = Some(Built::stand_up_as_the_site_told(&world.settings()).await);
}

/// Starts the site as it runs, told the scenario's settings, with its test control given `token`.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site's settings are refused, or the site
/// cannot be built from them or given its operations.
#[given(expr = "a site given the token {string}")]
async fn a_site_given_the_token(world: &mut ReaderCheckSite, token: String) {
    let built = Built::stand_up_as_the_site_given_the_token_told(&token, &world.settings()).await;
    world.built = Some(built);
    world.token = Some(token);
}

/// Has the site's control take the service `name` down.
///
/// # Panics
///
/// As `control` does: where the site was not started or was given no token, or where the control
/// does not answer as done.
#[given(expr = "{string} is taken down through the control")]
async fn is_taken_down_through_the_control(world: &mut ReaderCheckSite, name: String) {
    let body = json!({ "service": name, "down": true });
    world
        .control(Method::POST, "/__test/services", Some(body))
        .await;
}

/// Has the site's control tell its reCAPTCHA stand-in to judge every reader as `judgement`.
///
/// # Panics
///
/// As `control` does: where the site was not started or was given no token, or where the control
/// does not answer as done.
#[given(expr = "reCAPTCHA is told to judge {string} through the control")]
async fn recaptcha_is_told_to_judge_through_the_control(
    world: &mut ReaderCheckSite,
    judgement: String,
) {
    let body = json!({ "judgement": judgement });
    world
        .control(Method::POST, "/__test/recaptcha", Some(body))
        .await;
}

/// Asks the site's control for the tokens its reCAPTCHA stand-in has judged, and keeps what it
/// tells.
///
/// # Panics
///
/// As `control` does: where the site was not started or was given no token, or where the control
/// does not answer as done.
#[when("the tokens reCAPTCHA has judged are asked for through the control")]
async fn the_tokens_are_asked_for_through_the_control(world: &mut ReaderCheckSite) {
    let told = world
        .control(Method::GET, "/__test/recaptcha/tokens", None)
        .await;
    world.tokens_told = Some(told);
}

/// Checks the first token the control told of is `token`.
///
/// # Panics
///
/// Where no tokens were asked for, or the first told is not `token`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first token told is {string}")]
fn the_first_token_told_is(world: &mut ReaderCheckSite, token: String) {
    let told = world
        .tokens_told
        .as_ref()
        .expect("No tokens were asked for.");
    assert_eq!(told["tokens"][0], json!(token), "{told}");
}

/// Has the site's control put back everything it was told and kept.
///
/// # Panics
///
/// As `control` does: where the site was not started or was given no token, or where the control
/// does not answer as done.
#[given("the site is told to forget what it kept")]
async fn the_site_is_told_to_forget_what_it_kept(world: &mut ReaderCheckSite) {
    world.control(Method::POST, "/__test/reset", None).await;
}

/// Makes a stand-in for reCAPTCHA and Have I Been Pwned, to be asked alone.
#[given("the stand-in")]
fn the_stand_in(world: &mut ReaderCheckSite) {
    world.stand_in = Some(Arc::new(StandInReaderCheck::default()));
}

/// Tells the stand-in to judge every reader as `judgement`.
///
/// # Panics
///
/// Where `judgement` is not one the stand-in can be told, or the scenario made no stand-in.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the stand-in is told to judge {string}")]
fn the_stand_in_is_told_to_judge(world: &mut ReaderCheckSite, judgement: String) {
    let judgement = match judgement.as_str() {
        "a person" => Judgement::APerson,
        "not a person" => Judgement::NotAPerson,
        other => panic!("{other:?} is not a judgement the stand-in can be told."),
    };
    world.stand_in().tell(judgement);
}

/// Takes the stand-in's service `name` down.
///
/// # Panics
///
/// Where the scenario made no stand-in, or `name` is not a service the site asks.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is taken down")]
fn is_taken_down(world: &mut ReaderCheckSite, name: String) {
    world.stand_in().take_down(service(&name), true);
}

/// Brings the stand-in's service `name` back up.
///
/// # Panics
///
/// Where the scenario made no stand-in, or `name` is not a service the site asks.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is brought back")]
fn is_brought_back(world: &mut ReaderCheckSite, name: String) {
    world.stand_in().take_down(service(&name), false);
}

/// Puts the stand-in back as it was made, forgetting what it was told and kept.
///
/// # Panics
///
/// Where the scenario made no stand-in.
#[when("the stand-in is put back")]
fn the_stand_in_is_put_back(world: &mut ReaderCheckSite) {
    world.stand_in().reset();
}

/// Has the stand-in judge a form carrying `token`, and keeps what it judged.
///
/// # Panics
///
/// Where the scenario made no stand-in.
#[given(expr = "the token {string} is judged")]
#[when(expr = "the token {string} is judged")]
async fn the_token_is_judged(world: &mut ReaderCheckSite, token: String) {
    world.judged = Some(
        world
            .stand_in()
            .judge(GuardedForm::Registering, Some(&token))
            .await,
    );
}

/// Has the stand-in judge `form` carrying `token`, and keeps what it judged.
///
/// # Panics
///
/// Where the scenario made no stand-in, or `form` is no form the site guards.
#[when(regex = r#"^the token "([^"]*)" is judged for (.+)$"#)]
async fn the_token_is_judged_for(world: &mut ReaderCheckSite, token: String, form: String) {
    let form = form_called(&form);
    world.judged = Some(world.stand_in().judge(form, Some(&token)).await);
}

/// Checks the first token the stand-in kept was judged for `form`.
///
/// # Panics
///
/// Where the scenario made no stand-in, or it kept no token, or kept it for another form, or `form`
/// is no form the site guards.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the first token kept was judged for (.+)$")]
fn the_first_token_kept_was_judged_for(world: &mut ReaderCheckSite, form: String) {
    assert_eq!(world.told(0).form, form_called(&form));
}

/// Has the stand-in judge a form carrying no token, and keeps what it judged.
///
/// # Panics
///
/// Where the scenario made no stand-in.
#[when("a form carrying no token is judged")]
async fn a_form_carrying_no_token_is_judged(world: &mut ReaderCheckSite) {
    world.judged = Some(world.stand_in().judge(GuardedForm::Registering, None).await);
}

/// Has the site judge a form carrying `token`, with whatever it judges readers with, and keeps what
/// it judged.
///
/// # Panics
///
/// Where the site was not started.
#[given(expr = "the site judges a form carrying the token {string}")]
#[when(expr = "the site judges a form carrying the token {string}")]
async fn the_site_judges_a_form_carrying_the_token(world: &mut ReaderCheckSite, token: String) {
    world.judged = Some(
        world
            .site()
            .reader_check
            .judge(GuardedForm::Registering, Some(&token))
            .await,
    );
}

/// Has the site judge a form carrying no token, and keeps what it judged.
///
/// # Panics
///
/// Where the site was not started.
#[when("the site judges a form carrying no token")]
async fn the_site_judges_a_form_carrying_no_token(world: &mut ReaderCheckSite) {
    world.judged = Some(
        world
            .site()
            .reader_check
            .judge(GuardedForm::Registering, None)
            .await,
    );
}

/// Asks the stand-in whether `password` has been breached, and keeps the answer.
///
/// # Panics
///
/// Where the scenario made no stand-in.
#[when(expr = "the password {string} is asked about")]
async fn the_password_is_asked_about(world: &mut ReaderCheckSite, password: String) {
    world.asked = Some(world.stand_in().is_breached(&password).await);
}

/// Has the site ask whether `password` has been breached, with whatever it asks about passwords
/// with, and keeps the answer.
///
/// # Panics
///
/// Where the site was not started.
#[when(expr = "the site asks whether the password {string} has been breached")]
async fn the_site_asks_whether_the_password_has_been_breached(
    world: &mut ReaderCheckSite,
    password: String,
) {
    world.asked = Some(world.site().breached_passwords.is_breached(&password).await);
}

/// Checks the site shows readers the stand-in's own reCAPTCHA site key.
///
/// # Panics
///
/// Where the site was not started, or shows another key or none.
#[then("the site shows the scenarios' own reCAPTCHA key")]
fn the_site_shows_the_scenarios_own_recaptcha_key(world: &mut ReaderCheckSite) {
    assert_eq!(
        world.site().reader_check.site_key(),
        Some(STAND_IN_SITE_KEY)
    );
}

/// Checks the site shows readers the reCAPTCHA site key `key`.
///
/// # Panics
///
/// Where the site was not started, or shows another key or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site shows the reCAPTCHA key {string}")]
fn the_site_shows_the_recaptcha_key(world: &mut ReaderCheckSite, key: String) {
    assert_eq!(world.site().reader_check.site_key(), Some(key.as_str()));
}

/// Checks the site shows readers no reCAPTCHA site key.
///
/// # Panics
///
/// Where the site was not started, or shows a key.
#[then("the site shows no reCAPTCHA key")]
fn the_site_shows_no_recaptcha_key(world: &mut ReaderCheckSite) {
    assert_eq!(world.site().reader_check.site_key(), None);
}

/// Checks the reader was judged a person.
///
/// # Panics
///
/// Where nothing was judged, or the reader was judged otherwise or the judging was refused.
#[then("the reader is judged a person")]
fn the_reader_is_judged_a_person(world: &mut ReaderCheckSite) {
    assert_eq!(
        world.judged().ok(),
        Some(&Judgement::APerson),
        "{:?}",
        world.judged()
    );
}

/// Checks the reader was judged not to be a person.
///
/// # Panics
///
/// Where nothing was judged, or the reader was judged otherwise or the judging was refused.
#[then("the reader is judged not a person")]
fn the_reader_is_judged_not_a_person(world: &mut ReaderCheckSite) {
    assert_eq!(
        world.judged().ok(),
        Some(&Judgement::NotAPerson),
        "{:?}",
        world.judged()
    );
}

/// Checks the judging gave no judgement either way, though it was not refused.
///
/// # Panics
///
/// Where nothing was judged, or the reader was judged either way or the judging was refused.
#[then("there is no judgement")]
fn there_is_no_judgement(world: &mut ReaderCheckSite) {
    assert_eq!(
        world.judged().ok(),
        Some(&Judgement::NoJudgement),
        "{:?}",
        world.judged()
    );
}

/// Checks the judging was refused, with the code `code`.
///
/// # Panics
///
/// Where nothing was judged, or the reader was judged, or the refusal's code is not `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the judging is refused with {string}")]
fn the_judging_is_refused_with(world: &mut ReaderCheckSite, code: String) {
    let refused = world.judged().expect_err("The reader was judged.");
    assert_eq!(refused.code(), code);
}

/// Checks asking about the password was refused, with the code `code`.
///
/// # Panics
///
/// Where no password was asked about, or the asking was not refused, or failed some other way, or
/// the refusal's code is not `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the asking is refused with {string}")]
fn the_asking_is_refused_with(world: &mut ReaderCheckSite, code: String) {
    let failure = world.asked().expect_err("The password was asked about.");
    let refused = failure
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("{failure} is not a refusal."));
    assert_eq!(refused.code(), code);
}

/// Checks the password was told not to have been breached.
///
/// # Panics
///
/// Where no password was asked about, or it was told to have been breached, or the asking failed.
#[then("the password is told not to have been breached")]
fn the_password_is_told_not_to_have_been_breached(world: &mut ReaderCheckSite) {
    let asked = world.asked();
    assert!(matches!(asked, Ok(false)), "{asked:?}");
}

/// Checks the first token the stand-in kept is `token`.
///
/// # Panics
///
/// Where the scenario made no stand-in, or it kept no token, or the first is not `token`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first token kept is {string}")]
fn the_first_token_kept_is(world: &mut ReaderCheckSite, token: String) {
    assert_eq!(world.told(0).token, token);
}

/// Checks the second token the stand-in kept is `token`.
///
/// # Panics
///
/// Where the scenario made no stand-in, or it kept fewer than two tokens, or the second is not
/// `token`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second token kept is {string}")]
fn the_second_token_kept_is(world: &mut ReaderCheckSite, token: String) {
    assert_eq!(world.told(1).token, token);
}

/// Checks the stand-in kept no token.
///
/// # Panics
///
/// Where the scenario made no stand-in, or it kept a token.
#[then("no token is kept")]
fn no_token_is_kept(world: &mut ReaderCheckSite) {
    assert_eq!(world.stand_in().tokens(), Vec::<TokenAsked>::new());
}

/// What the runner carries out of these steps: `test_control/reader_check.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/test_control/reader_check.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, which is dropped once its scenario is over,
                // whether it passed or not.
                let writer = ReaderCheckSite::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(built) = world.and_then(|world| world.built.take()) {
                                built.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
