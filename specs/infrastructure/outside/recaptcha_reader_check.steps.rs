//! The steps of `recaptcha_reader_check.feature`, carried out against the reCAPTCHA check and a
//! fake of Google's service, in `infrastructure/support/outside/fake_recaptcha.rs`, which the check
//! is pointed at in Google's place. What that fake shares with the other fakes of outside services
//! is in `infrastructure/support/outside/fake_service.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::fake_recaptcha;

use std::time::Duration;

use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::outside::recaptcha_reader_check::{
    Judgement, LONGEST_TOKEN, RecaptchaReaderCheck,
};
use cucumber::{World, given, then, when};
use fake_recaptcha::{Answering, Asked, FakeRecaptcha};

/// How long the scenarios' check waits for the fake. Long enough that a fake answering at once on
/// the same machine is never too late, and short enough that a scenario about lateness is over
/// quickly.
const SCENARIOS_WAIT: Duration = Duration::from_millis(500);

/// What the scenarios' site sends as its secret key. It is nobody's: what matters is that whatever
/// the check was given is what Google is sent.
const SITE_SECRET_KEY: &str = "the scenarios' secret key";

/// What Google is told each form is, by what the scenarios call it. Signing in is one the site does
/// not guard, and so one no answer should be for.
///
/// # Panics
///
/// Where `form` is none the scenarios speak of.
fn action_of(form: &str) -> &'static str {
    match form {
        "registering" => "register",
        "asking for a way back in" => "forgot_password",
        "signing in" => "signIn",
        other => panic!("{other:?} is no form the scenarios speak of."),
    }
}

/// The form judged where a scenario does not say which, since it is about something else.
const ANY_FORM: &str = "registering";

#[derive(Debug, Default, World)]
struct Judging {
    fake: Option<FakeRecaptcha>,
    check: Option<RecaptchaReaderCheck>,
    judgement: Option<Judgement>,
    refusal: Option<Refused>,
}

impl Judging {
    /// The fake of reCAPTCHA.
    ///
    /// # Panics
    ///
    /// Where no fake of reCAPTCHA has been started.
    fn fake(&self) -> &FakeRecaptcha {
        self.fake.as_ref().expect("There is no fake of reCAPTCHA.")
    }

    /// The check is asked, and whatever comes back, a judgement or a refusal, is kept for the
    /// scenario to look at, so that a refusal fails the step that is about it rather than the step
    /// that asked.
    ///
    /// # Panics
    ///
    /// Where no fake of reCAPTCHA, with the check in front of it, has been started.
    async fn judge(&mut self, token: Option<&str>, form: &str) {
        let check = self.check.as_ref().expect("There is no fake of reCAPTCHA.");
        match check.judge(token, action_of(form)).await {
            Ok(judgement) => self.judgement = Some(judgement),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    /// Holds that the check judged the token as `judgement`.
    ///
    /// # Panics
    ///
    /// Where the judging was refused, or the judgement was another.
    fn judged_as(&self, judgement: Judgement) {
        assert!(
            self.refusal.is_none(),
            "The judging was refused: {:?}.",
            self.refusal
        );
        assert_eq!(self.judgement, Some(judgement));
    }

    /// What the one request asked. Asked more than once, or not at all, is not a request a scenario
    /// can say anything about, so it is a failure rather than a pass.
    ///
    /// # Panics
    ///
    /// Where reCAPTCHA was not asked exactly once, or no fake of it has been started, or the lock
    /// on what the fake was told has been poisoned by a panic while it was held.
    fn the_one_asked(&self) -> Asked {
        let mut asked = self.fake().asked();
        assert_eq!(asked.len(), 1, "reCAPTCHA was asked {} times.", asked.len());
        asked.remove(0)
    }
}

// The fake, and the check in front of it ----------------------------------

/// Starts a fake of reCAPTCHA on a port of its own, and the check in front of it, pointed at the
/// fake in Google's place.
///
/// # Panics
///
/// Where no port can be had on the machine's own address, as `FakeRecaptcha::start` says, or where
/// the check's HTTP client cannot be made.
#[given(expr = "a fake of reCAPTCHA")]
async fn a_fake_of_recaptcha(world: &mut Judging) {
    let fake = FakeRecaptcha::start().await;
    world.check = Some(
        RecaptchaReaderCheck::new(SITE_SECRET_KEY, &fake.verify_url(), SCENARIOS_WAIT)
            .expect("a check"),
    );
    world.fake = Some(fake);
}

// What it answers ----------------------------------------------------------

/// Has the fake score `token` at `score`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA scores the token {string} at {float}")]
fn recaptcha_scores(world: &mut Judging, token: String, score: f64) {
    world.fake().scores(token, score);
}

/// Has the fake say the answer was for `form`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or `form` is none the scenarios speak of, or where
/// a lock on what the fake was told has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^reCAPTCHA says the answer was for (.+)$")]
fn the_answer_was_for(world: &mut Judging, form: String) {
    world.fake().says_the_answer_was_for(action_of(&form));
}

/// Has the fake refuse `token`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA will not accept the token {string}")]
fn recaptcha_will_not_accept(world: &mut Judging, token: String) {
    world.fake().will_not_accept(token);
}

// Late by several times the wait rather than just over it, so that the scenario does not turn on
// how promptly a timer fires on a busy machine.
/// Has the fake answer only after several times the check's wait.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA answers only after the check has stopped waiting")]
fn answers_late(world: &mut Judging) {
    world.fake().answers(Answering::Late(SCENARIOS_WAIT * 4));
}

/// Has the fake answer with a failure.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA answers with a failure")]
fn answers_with_a_failure(world: &mut Judging) {
    world.fake().answers(Answering::Failure);
}

/// Has the fake answer with something that is not one of reCAPTCHA's answers.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA answers with something that is not one of its answers")]
fn answers_with_something_else(world: &mut Judging) {
    world.fake().answers(Answering::SomethingElse);
}

/// Has the fake answer with a page rather than an answer.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA answers with a page rather than an answer")]
fn answers_with_a_page(world: &mut Judging) {
    world.fake().answers(Answering::Page);
}

// The judging ---------------------------------------------------------------

/// Has the check judge `token`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA, with the check in front of it, has been started.
#[when(expr = "{string} is judged")]
async fn is_judged(world: &mut Judging, token: String) {
    world.judge(Some(&token), ANY_FORM).await;
}

/// Has the check judge `token`, sent with `form`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA, with the check in front of it, has been started, or `form` is none
/// the scenarios speak of.
#[when(regex = r#"^"([^"]*)" is judged for (.+)$"#)]
async fn is_judged_for(world: &mut Judging, token: String, form: String) {
    world.judge(Some(&token), &form).await;
}

/// Has the fake score the longest token the check takes for one of Google's at `score`.
///
/// # Panics
///
/// Where no fake of reCAPTCHA has been started, or where a lock on what the fake was told has been
/// poisoned by a panic while it was held.
#[given(expr = "reCAPTCHA scores the longest token that could be Google's at {float}")]
fn recaptcha_scores_the_longest_token(world: &mut Judging, score: f64) {
    world.fake().scores("t".repeat(LONGEST_TOKEN), score);
}

/// Has the check judge the longest token it takes for one of Google's.
///
/// # Panics
///
/// Where no fake of reCAPTCHA, with the check in front of it, has been started.
#[when(expr = "the longest token that could be Google's is judged")]
async fn the_longest_token_is_judged(world: &mut Judging) {
    world
        .judge(Some(&"t".repeat(LONGEST_TOKEN)), ANY_FORM)
        .await;
}

/// Has the check judge a token one longer than it takes for one of Google's.
///
/// # Panics
///
/// Where no fake of reCAPTCHA, with the check in front of it, has been started.
#[when(expr = "a token too long to be Google's is judged")]
async fn a_token_too_long_is_judged(world: &mut Judging) {
    world
        .judge(Some(&"t".repeat(LONGEST_TOKEN + 1)), ANY_FORM)
        .await;
}

/// Checks reCAPTCHA was asked nothing.
///
/// # Panics
///
/// Where it was asked, or no fake of it has been started, or a lock on what it was told has been
/// poisoned.
#[then(expr = "reCAPTCHA was sent nothing")]
fn was_sent_nothing(world: &mut Judging) {
    assert_eq!(world.fake().asked().len(), 0);
}

/// Has the check judge a reader who sent no token.
///
/// # Panics
///
/// Where no fake of reCAPTCHA, with the check in front of it, has been started.
#[when(expr = "no token is judged")]
async fn no_token_is_judged(world: &mut Judging) {
    world.judge(None, ANY_FORM).await;
}

// What was made of the reader ---------------------------------------------

/// Checks the reader was judged as `judged` says: a person, or not a person.
///
/// # Panics
///
/// Where the judging was refused, or the reader was judged otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the reader is judged (a person|not a person)$")]
fn the_reader_is_judged(world: &mut Judging, judged: String) {
    world.judged_as(if judged == "a person" {
        Judgement::APerson
    } else {
        Judgement::NotAPerson
    });
}

/// Checks the check made no judgement of the reader.
///
/// # Panics
///
/// Where the judging was refused, or the reader was judged a person or not a person.
#[then(expr = "the reader has no judgement")]
fn the_reader_has_no_judgement(world: &mut Judging) {
    world.judged_as(Judgement::NoJudgement);
}

/// Checks the judging was refused with `code`.
///
/// # Panics
///
/// Where the judging was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the judging is refused with {string}")]
fn the_judging_is_refused(world: &mut Judging, code: String) {
    let refusal = world
        .refusal
        .as_ref()
        .unwrap_or_else(|| panic!("The judging was not refused: {:?}.", world.judgement));
    assert_eq!(refusal.code(), code);
}

// What Google was sent -----------------------------------------------------

/// Checks reCAPTCHA was sent the site's secret key.
///
/// # Panics
///
/// As `Judging::the_one_asked` does: where reCAPTCHA was not asked exactly once, no fake of it has
/// been started, or a lock on what it was told has been poisoned. Otherwise where it was sent
/// another key.
#[then(expr = "reCAPTCHA was sent the site's secret key")]
fn was_sent_the_secret_key(world: &mut Judging) {
    assert_eq!(world.the_one_asked().secret, SITE_SECRET_KEY);
}

/// Checks reCAPTCHA was sent `token`.
///
/// # Panics
///
/// As `Judging::the_one_asked` does: where reCAPTCHA was not asked exactly once, no fake of it has
/// been started, or a lock on what it was told has been poisoned. Otherwise where it was sent
/// another token.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "reCAPTCHA was sent the token {string}")]
fn was_sent_the_token(world: &mut Judging, token: String) {
    assert_eq!(world.the_one_asked().token, token);
}

/// What the runner carries out of these steps: `recaptcha_reader_check.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/outside/recaptcha_reader_check.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = Judging::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
