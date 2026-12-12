// The steps of google_open_id_connect.feature, carried out against Google's sign-in and a fake of
// Google, in infrastructure/support/fake_google.rs, which the sign-in is pointed at in Google's
// place. What that fake shares with the other fakes of outside services is in
// infrastructure/support/fake_service.rs. Not a harness of cargo's: cucumber reads the feature and calls them, and there are no
// tests besides (AI.md section 1).
#[path = "../infrastructure/support/fake_google.rs"]
mod fake_google;
#[path = "../infrastructure/support/fake_service.rs"]
mod fake_service;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::google_open_id_connect::{
    Asking, GoogleClaims, GoogleOpenIdConnect, Returned,
};
use cucumber::{World, given, then, when};
use fake_google::{FakeGoogle, Keys, Misbehaving, Nonce, Signing, credentials_for_scenarios};
use sha2::{Digest, Sha256};

// Where the reader is sent back to. Nothing listens there: the fake only writes it into where it
// sends the reader, and the code is read from that.
const REDIRECT_URI: &str = "http://127.0.0.1/auth/google/callback";

#[derive(Debug)]
struct Sent {
    code: String,
    code_verifier: String,
    nonce: String,
}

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

fn a_secret() -> String {
    uuid::Uuid::new_v4().to_string()
}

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

#[given(expr = "Google knows the reader as {string}")]
fn google_knows_the_reader_as(world: &mut Believing, subject: String) {
    world.google().says(|says| says.subject = Some(subject));
}

#[given(expr = "Google gives the email address {string}")]
fn google_gives_the_email_address(world: &mut Believing, email_address: String) {
    world
        .google()
        .says(|says| says.email_address = Some(email_address));
}

#[given(expr = "Google has verified the email address")]
fn google_has_verified(world: &mut Believing) {
    world.google().says(|says| says.verified = Some(true));
}

#[given(expr = "Google has not verified the email address")]
fn google_has_not_verified(world: &mut Believing) {
    world.google().says(|says| says.verified = Some(false));
}

#[given(expr = "Google calls the reader {string}")]
fn google_calls_the_reader(world: &mut Believing, name: String) {
    world.google().says(|says| says.name = Some(Some(name)));
}

#[given(expr = "Google gives no name")]
fn google_gives_no_name(world: &mut Believing) {
    world.google().says(|says| says.name = Some(None));
}

#[given(expr = "Google cannot be reached")]
fn google_cannot_be_reached(world: &mut Believing) {
    world.google().says(|says| says.unreachable = true);
}

// Sending the reader, and what they come back with ------------------------

// Sent as the site sends a reader, and brought back as Google brings them: the place the fake
// sends the reader to is asked for, and the code read from where it says to go back to.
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
    let code = back
        .query_pairs()
        .find(|(name, _)| name == "code")
        .map(|(_, code)| code.into_owned())
        .unwrap_or_else(|| panic!("Google sent the reader back to {back}."));
    world.sent = Some(Sent {
        code,
        code_verifier,
        nonce,
    });
}

#[given(expr = "the verifier the reader was sent with is lost")]
fn the_verifier_is_lost(world: &mut Believing) {
    world
        .sent
        .as_mut()
        .expect("Nobody has been sent to Google.")
        .code_verifier = a_secret();
}

// How Google misbehaves ----------------------------------------------------

#[given(expr = "Google will sign the token with a key it does not publish")]
fn signs_with_an_unpublished_key(world: &mut Believing) {
    world.misbehave(|wrong| wrong.signing = Some(Signing::Unpublished));
}

#[given(expr = "Google will not sign the token")]
fn does_not_sign(world: &mut Believing) {
    world.misbehave(|wrong| wrong.signing = Some(Signing::None));
}

#[given(expr = "Google will name another issuer in the token")]
fn names_another_issuer(world: &mut Believing) {
    world.misbehave(|wrong| wrong.another_issuer = true);
}

#[given(expr = "Google will issue the token to another site")]
fn issues_to_another_site(world: &mut Believing) {
    world.misbehave(|wrong| wrong.another_audience = true);
}

#[given(expr = "Google will issue the token already expired")]
fn issues_expired(world: &mut Believing) {
    world.misbehave(|wrong| wrong.expired = true);
}

#[given(expr = "Google will put another nonce in the token")]
fn puts_another_nonce(world: &mut Believing) {
    world.misbehave(|wrong| wrong.nonce = Some(Nonce::Another));
}

#[given(expr = "Google will put no nonce in the token")]
fn puts_no_nonce(world: &mut Believing) {
    world.misbehave(|wrong| wrong.nonce = Some(Nonce::None));
}

#[given(expr = "Google will name no subject in the token")]
fn names_no_subject(world: &mut Believing) {
    world.misbehave(|wrong| wrong.no_subject = true);
}

#[given(expr = "Google will send the exchange elsewhere")]
fn sends_the_exchange_elsewhere(world: &mut Believing) {
    world.misbehave(|wrong| wrong.send_the_exchange_elsewhere = true);
}

#[given(expr = "Google will publish the key it signs with as one for something other than signing")]
fn publishes_the_key_as_not_for_signing(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::NotForSigning));
}

#[given(expr = "Google will publish a key that cannot be read beside its own")]
fn publishes_an_unreadable_key(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::WithOneUnreadable));
}

// Not a misbehaviour: Google does it every few weeks.
#[given(expr = "Google has changed the key it signs with")]
fn google_has_changed_its_key(world: &mut Believing) {
    world.google().says(|says| says.changed_its_key = true);
}

#[given(expr = "Google will hang up on the exchange")]
fn hangs_up_on_the_exchange(world: &mut Believing) {
    world.misbehave(|wrong| wrong.hang_up_on_the_exchange = true);
}

#[given(expr = "Google will not answer for its keys")]
fn does_not_answer_for_its_keys(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::NoAnswer));
}

#[given(expr = "Google will answer for its keys with something that is not keys")]
fn answers_with_something_that_is_not_keys(world: &mut Believing) {
    world.misbehave(|wrong| wrong.keys = Some(Keys::SomethingElse));
}

// Asking who came back ----------------------------------------------------

#[when(expr = "who came back from Google is asked")]
#[when(expr = "who came back from Google is asked again with the same code")]
async fn who_came_back_is_asked(world: &mut Believing) {
    world.ask().await;
}

// Something the scenario builds on, so a refusal here is a scenario that is wrong about what it
// stands on, and fails the step.
#[given(expr = "who came back from Google has been asked")]
async fn who_came_back_has_been_asked(world: &mut Believing) {
    world
        .who_came_back()
        .await
        .expect("The reader did not come back.");
}

#[then(expr = "the reader is known to Google as {string}")]
fn the_reader_is_known_as(world: &mut Believing, subject: String) {
    assert_eq!(world.came_back().subject, subject);
}

#[then(expr = "the reader's email address is {string}")]
fn the_readers_email_address_is(world: &mut Believing, email_address: String) {
    assert_eq!(world.came_back().email_address, email_address);
}

#[then(expr = "the reader's email address is said to be verified")]
fn the_email_address_is_verified(world: &mut Believing) {
    assert!(world.came_back().email_address_verified);
}

#[then(expr = "the reader's email address is said not to be verified")]
fn the_email_address_is_not_verified(world: &mut Believing) {
    assert!(!world.came_back().email_address_verified);
}

#[then(expr = "the reader is called {string}")]
fn the_reader_is_called(world: &mut Believing, name: String) {
    assert_eq!(world.came_back().name.as_deref(), Some(name.as_str()));
}

#[then(expr = "the reader has no name")]
fn the_reader_has_no_name(world: &mut Believing) {
    assert_eq!(world.came_back().name, None);
}

#[then(expr = "Google was asked for its keys {int} time")]
fn google_was_asked_for_its_keys(world: &mut Believing, times: usize) {
    assert_eq!(world.google().asked_for_its_keys(), times);
}

#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Believing, code: String) {
    let refusal = world
        .refusal
        .as_ref()
        .unwrap_or_else(|| panic!("It was not refused: {:?}.", world.came_back));
    assert_eq!(refusal.code(), code, "{refusal}");
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    Believing::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/google_open_id_connect.feature"
        ))
        .await;
}
