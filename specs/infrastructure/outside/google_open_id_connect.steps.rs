//! The steps of `google_open_id_connect.feature`, carried out against Google's sign-in and a fake
//! of Google, in `infrastructure/support/outside/fake_google.rs`, which the sign-in is pointed at
//! in Google's place. What that fake shares with the other fakes of outside services is in
//! `infrastructure/support/outside/fake_service.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
use crate::fake_google;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::outside::google_open_id_connect::{
    Asking, GoogleClaims, GoogleOpenIdConnect, Returned,
};
use cucumber::{World, given, then, when};
use fake_google::{
    FakeGoogle, Keys, Misbehaving, Named, Nonce, Signing, credentials_for_scenarios,
};
use sha2::{Digest, Sha256};

/// Where the reader is sent back to. Nothing listens there: the fake only writes it into where it
/// sends the reader, and the code is read from that.
const REDIRECT_URI: &str = "http://127.0.0.1/auth/google/callback";

/// What the reader was sent to Google with, and the code they came back with.
#[derive(Debug)]
struct Sent {
    code: String,
    code_verifier: String,
    nonce: String,
}

/// The scenario's world: the fake of Google, the client asking it, and what came of asking.
#[derive(Debug, Default, World)]
struct Believing {
    google: Option<FakeGoogle>,
    client: Option<GoogleOpenIdConnect>,
    sent: Option<Sent>,
    came_back: Option<GoogleClaims>,
    refusal: Option<Refused>,
}

impl Believing {
    /// The fake of Google the scenario started.
    ///
    /// # Panics
    ///
    /// Where the scenario has not started a fake of Google.
    fn google(&self) -> &FakeGoogle {
        self.google.as_ref().expect("There is no fake of Google.")
    }

    /// The client that asks the fake of Google who came back.
    ///
    /// # Panics
    ///
    /// Where the scenario has not started a fake of Google, which the client is made for.
    fn client(&self) -> &GoogleOpenIdConnect {
        self.client.as_ref().expect("There is no fake of Google.")
    }

    /// One misbehaviour to a step, each the one thing wrong with what follows.
    ///
    /// # Panics
    ///
    /// Where the scenario has not started a fake of Google, or as `FakeGoogle::misbehaves` does:
    /// where a lock on what it was told has been poisoned by a panic while it was held.
    fn misbehave(&self, how: impl FnOnce(&mut Misbehaving)) {
        self.google().misbehaves(how);
    }

    /// Who the client finds came back from the fake of Google, or why it refused them.
    ///
    /// # Panics
    ///
    /// Where nobody has been sent to Google, or where the scenario has not started a fake of
    /// Google.
    async fn who_came_back(&self) -> Result<GoogleClaims, Refused> {
        let sent = self.sent.as_ref().expect("Nobody has been sent to Google.");
        self.client()
            .who_came_back(Returned {
                code: &sent.code,
                code_verifier: &sent.code_verifier,
                redirect_uri: REDIRECT_URI,
                nonce: &sent.nonce,
            })
            .await
    }

    // Whatever came of it is kept for the scenario rather than failing the step: most of these
    // scenarios are about how it is refused.
    /// Asks who came back from the fake of Google, and keeps the answer or the refusal.
    ///
    /// # Panics
    ///
    /// As `who_came_back` does: where nobody has been sent to Google, or where the scenario has not
    /// started a fake of Google.
    async fn ask(&mut self) {
        (self.came_back, self.refusal) = match self.who_came_back().await {
            Ok(came_back) => (Some(came_back), None),
            Err(refusal) => (None, Some(refusal)),
        };
    }

    /// Who came back, as the client found them.
    ///
    /// # Panics
    ///
    /// Where the client has not been asked, or refused who came back.
    fn came_back(&self) -> &GoogleClaims {
        self.came_back
            .as_ref()
            .unwrap_or_else(|| panic!("Nobody came back: {:?}.", self.refusal))
    }
}

/// A secret nobody could guess, made afresh each time.
fn a_secret() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Starts a fake of Google, and a client of Google's sign-in pointed at it.
///
/// # Panics
///
/// Where no port on this machine can be listened on, as `FakeGoogle::start` says, or the client
/// cannot be made with the scenarios' credentials and the fake's endpoints.
#[given(expr = "a fake of Google")]
async fn a_fake_of_google(world: &mut Believing) {
    let google = FakeGoogle::start().await;
    world.client = Some(
        GoogleOpenIdConnect::new(credentials_for_scenarios(), google.endpoints())
            .expect("Google's sign-in"),
    );
    world.google = Some(google);
}

// What Google says of the reader ------------------------------------------

/// Has Google know the reader as `subject`.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google knows the reader as {string}")]
fn google_knows_the_reader_as(world: &mut Believing, subject: String) {
    world.google().says(|says| says.subject = Some(subject));
}

/// Has Google give the email address `email_address`.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google gives the email address {string}")]
fn google_gives_the_email_address(world: &mut Believing, email_address: String) {
    world
        .google()
        .says(|says| says.email_address = Some(email_address));
}

/// Has Google say it has verified the email address.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google has verified the email address")]
fn google_has_verified(world: &mut Believing) {
    world.google().says(|says| says.verified = Some(true));
}

/// Has Google say it has not verified the email address.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google has not verified the email address")]
fn google_has_not_verified(world: &mut Believing) {
    world.google().says(|says| says.verified = Some(false));
}

/// Has Google call the reader `name`.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google calls the reader {string}")]
fn google_calls_the_reader(world: &mut Believing, name: String) {
    world
        .google()
        .says(|says| says.name = Some(Named::As(name)));
}

/// Has Google give no name for the reader.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google gives no name")]
fn google_gives_no_name(world: &mut Believing) {
    world
        .google()
        .says(|says| says.name = Some(Named::Nameless));
}

/// Has Google not answer at all.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google cannot be reached")]
fn google_cannot_be_reached(world: &mut Believing) {
    world.google().says(|says| says.unreachable = true);
}

// Sending the reader, and what they come back with ------------------------

/// Sent as the site sends a reader, and brought back as Google brings them: the place the fake
/// sends the reader to is asked for, and the code read from where it says to go back to.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google; where the client will not say where to send
/// the reader; where Google's page cannot be asked for; or where Google sends the reader nowhere,
/// or back to a place with no code.
#[given(expr = "the reader has been sent to Google")]
#[given(expr = "the reader has been sent to Google again")]
async fn the_reader_has_been_sent(world: &mut Believing) {
    let (code_verifier, nonce) = (a_secret(), a_secret());
    let where_to = world
        .client()
        .where_to_send(Asking {
            redirect_uri: REDIRECT_URI,
            state: &a_secret(),
            nonce: &nonce,
            code_challenge: &URL_SAFE_NO_PAD.encode(Sha256::digest(code_verifier.as_bytes())),
        })
        .expect("somewhere to send the reader");
    let response = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a browser")
        .get(where_to)
        .send()
        .await
        .expect("Google's page");
    let back = response
        .headers()
        .get("location")
        .and_then(|back| back.to_str().ok())
        .and_then(|back| reqwest::Url::parse(back).ok())
        .expect("Google sent the reader nowhere.");
    let (_, code) = back
        .query_pairs()
        .find(|(name, _)| name == "code")
        .unwrap_or_else(|| panic!("Google sent the reader back to {back}."));
    let code = code.into_owned();
    world.sent = Some(Sent {
        code,
        code_verifier,
        nonce,
    });
}

/// Has the verifier the reader was sent with be another, as though it was lost.
///
/// # Panics
///
/// Where nobody has been sent to Google.
#[given(expr = "the verifier the reader was sent with is lost")]
fn the_verifier_is_lost(world: &mut Believing) {
    world
        .sent
        .as_mut()
        .expect("Nobody has been sent to Google.")
        .code_verifier = a_secret();
}

// How Google misbehaves ----------------------------------------------------

/// Has Google sign the token with a key it does not publish.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will sign the token with a key it does not publish")]
fn signs_with_an_unpublished_key(world: &mut Believing) {
    world.misbehave(|wrong| wrong.signing = Some(Signing::Unpublished));
}

/// Has Google leave the token unsigned.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will not sign the token")]
fn does_not_sign(world: &mut Believing) {
    world.misbehave(|wrong| wrong.signing = Some(Signing::None));
}

/// Has Google name another issuer in the token.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will name another issuer in the token")]
fn names_another_issuer(world: &mut Believing) {
    world.misbehave(|wrong| wrong.another_issuer = true);
}

/// Has Google issue the token to another site.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will issue the token to another site")]
fn issues_to_another_site(world: &mut Believing) {
    world.misbehave(|wrong| wrong.another_audience = true);
}

/// Has Google issue the token already expired.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will issue the token already expired")]
fn issues_expired(world: &mut Believing) {
    world.misbehave(|wrong| wrong.expired = true);
}

/// Has Google put another nonce in the token.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will put another nonce in the token")]
fn puts_another_nonce(world: &mut Believing) {
    world.misbehave(|wrong| wrong.nonce = Some(Nonce::Another));
}

/// Has Google put no nonce in the token.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will put no nonce in the token")]
fn puts_no_nonce(world: &mut Believing) {
    world.misbehave(|wrong| wrong.nonce = Some(Nonce::None));
}

/// Has Google name no subject in the token.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will name no subject in the token")]
fn names_no_subject(world: &mut Believing) {
    world.misbehave(|wrong| wrong.no_subject = true);
}

/// Has Google send the exchange of the code elsewhere.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will send the exchange elsewhere")]
fn sends_the_exchange_elsewhere(world: &mut Believing) {
    world.misbehave(|wrong| wrong.send_the_exchange_elsewhere = true);
}

/// Has Google publish the key it signs with as one for something other than signing.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will publish the key it signs with as one for something other than signing")]
fn publishes_the_key_as_not_for_signing(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::NotForSigning));
}

/// Has Google publish a key that cannot be read beside its own.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will publish a key that cannot be read beside its own")]
fn publishes_an_unreadable_key(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::WithOneUnreadable));
}

// Not a misbehaviour: Google does it every few weeks.
/// Has Google change the key it signs with.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held.
#[given(expr = "Google has changed the key it signs with")]
fn google_has_changed_its_key(world: &mut Believing) {
    world.google().says(|says| says.changed_its_key = true);
}

/// Has Google hang up on the exchange of the code.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will hang up on the exchange")]
fn hangs_up_on_the_exchange(world: &mut Believing) {
    world.misbehave(|wrong| wrong.hang_up_on_the_exchange = true);
}

/// Has Google not answer when asked for its keys.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will not answer for its keys")]
fn does_not_answer_for_its_keys(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::NoAnswer));
}

/// Has Google answer for its keys with something that is not keys.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held, as `Believing::misbehave` says.
#[given(expr = "Google will answer for its keys with something that is not keys")]
fn answers_with_something_that_is_not_keys(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::SomethingElse));
}

// Asking who came back ----------------------------------------------------

/// Asks who came back from Google, and keeps the answer or the refusal.
///
/// # Panics
///
/// Where nobody has been sent to Google, or the scenario has not started a fake of Google, as
/// `Believing::ask` says.
#[when(expr = "who came back from Google is asked")]
#[when(expr = "who came back from Google is asked again with the same code")]
async fn who_came_back_is_asked(world: &mut Believing) {
    world.ask().await;
}

// Something the scenario builds on, so a refusal here is a scenario that is wrong about what it
// stands on, and fails the step.
/// Asks who came back from Google.
///
/// # Panics
///
/// Where nobody has been sent to Google, or the scenario has not started a fake of Google, as
/// `Believing::who_came_back` says; or where who came back is refused.
#[given(expr = "who came back from Google has been asked")]
async fn who_came_back_has_been_asked(world: &mut Believing) {
    world
        .who_came_back()
        .await
        .expect("The reader did not come back.");
}

/// Checks Google knows the reader who came back as `subject`.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where they are known as another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reader is known to Google as {string}")]
fn the_reader_is_known_as(world: &mut Believing, subject: String) {
    assert_eq!(world.came_back().subject, subject);
}

/// Checks the email address of the reader who came back is `email_address`.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where it is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reader's email address is {string}")]
fn the_readers_email_address_is(world: &mut Believing, email_address: String) {
    assert_eq!(world.came_back().email_address, email_address);
}

/// Checks the email address of the reader who came back is said to be verified.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where it is not.
#[then(expr = "the reader's email address is said to be verified")]
fn the_email_address_is_verified(world: &mut Believing) {
    assert!(world.came_back().email_address_verified);
}

/// Checks the email address of the reader who came back is said not to be verified.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where it is.
#[then(expr = "the reader's email address is said not to be verified")]
fn the_email_address_is_not_verified(world: &mut Believing) {
    assert!(!world.came_back().email_address_verified);
}

/// Checks the reader who came back is called `name`.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where they are called something else, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reader is called {string}")]
fn the_reader_is_called(world: &mut Believing, name: String) {
    assert_eq!(world.came_back().name.as_deref(), Some(name.as_str()));
}

/// Checks the reader who came back has no name.
///
/// # Panics
///
/// Where the client has not been asked who came back, or refused them, as `Believing::came_back`
/// says; or where they have one.
#[then(expr = "the reader has no name")]
fn the_reader_has_no_name(world: &mut Believing) {
    assert_eq!(world.came_back().name, None);
}

/// Checks the fake of Google was asked for its keys `times` times.
///
/// # Panics
///
/// Where the scenario has not started a fake of Google, or a lock on what it was told has been
/// poisoned by a panic while it was held; or where it was asked another number of times.
#[then(expr = "Google was asked for its keys {int} time")]
fn google_was_asked_for_its_keys(world: &mut Believing, times: usize) {
    assert_eq!(world.google().asked_for_its_keys(), times);
}

/// Checks who came back was refused with `code`.
///
/// # Panics
///
/// Where who came back was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Believing, code: String) {
    let refusal = world
        .refusal
        .as_ref()
        .unwrap_or_else(|| panic!("It was not refused: {:?}.", world.came_back));
    assert_eq!(refusal.code(), code, "{refusal}");
}

/// What the runner carries out of these steps: `google_open_id_connect.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/outside/google_open_id_connect.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = Believing::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
