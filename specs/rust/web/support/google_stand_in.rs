//! What stands in for Google in a scenario: a server of the run's own that plays Google's part in
//! OpenID Connect, saying whatever the scenario has Google say. The TypeScript harness's is
//! `specs/web/support/googleStandIn.ts`.
//!
//! It answers where Google answers — the page a reader is sent to, the endpoint a code is
//! exchanged at, and the keys a token is checked with — and signs what it says with a key made for
//! the run. The site is told where it is, as it is told where Google is, and checks what it says
//! exactly as it would check Google: so a scenario that passes has had its token's signature,
//! issuer, audience, nonce and PKCE checked for real.
//!
//! It can be told to misbehave, one way at a time, so that a scenario can hold each of those
//! checks to a token that fails it and nothing else.
//!
//! It answers with a few lines of HTTP of its own over a socket, rather than with a server
//! framework, so that hanging up on a request is something it can do, as Node's server can.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeySize, PublicKeyComponents};
use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256, RsaKeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cucumber::given;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use super::site::random_hex;
use super::world::WebWorld;

/// The credentials the scenarios' sites are given for Google.
#[derive(Clone, Copy, Debug)]
pub struct GoogleCredentials {
    pub client_id: &'static str,
    pub client_secret: &'static str,
}

/// The credentials the scenarios' sites are given for Google.
pub const GOOGLE_CREDENTIALS_FOR_SCENARIOS: GoogleCredentials = GoogleCredentials {
    client_id: "the-scenarios-client",
    client_secret: "the scenarios' client secret",
};

/// What Google says about the reader in a scenario, one thing to a step.
#[derive(Clone, Debug, Default)]
struct GoogleSays {
    subject: Option<String>,
    email_address: Option<String>,
    verified: Option<bool>,
    /// What Google says of a name; nothing where the scenario is silent.
    name: Option<NameSaid>,
    /// The reader will say no to Google when asked.
    turned_down: bool,
    /// Google will not answer the site.
    unreachable: bool,
}

/// What Google says of the reader's name.
#[derive(Clone, Debug)]
enum NameSaid {
    Called(String),
    /// Google gives no name.
    Nameless,
}

/// How a token is signed, where it is not signed as it should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "a way the stand-in can misbehave, as the TypeScript one can, that no scenario asks for yet"
)]
pub enum Signing {
    /// With a key the stand-in does not publish.
    Unpublished,
    /// Not at all.
    None,
}

/// The nonce a token carries, where it is not the one the reader was sent with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "a way the stand-in can misbehave, as the TypeScript one can, that no scenario asks for yet"
)]
pub enum Nonce {
    /// Another one.
    Another,
    /// None.
    None,
}

/// How the stand-in answers for its keys, where it does not answer with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    dead_code,
    reason = "a way the stand-in can misbehave, as the TypeScript one can, that no scenario asks for yet"
)]
pub enum Keys {
    /// Not at all: it hangs up.
    NoAnswer,
    /// With something that is not keys.
    NotKeys,
}

/// The one way the stand-in is to misbehave, if any. What is left as `None` is said nothing of.
#[derive(Clone, Copy, Debug, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one way of misbehaving, which a scenario says on its own"
)]
pub struct Misbehaving {
    /// Signed with a key it does not publish, or not signed at all.
    pub signing: Option<Signing>,
    /// Naming another issuer than itself.
    pub another_issuer: Option<bool>,
    /// Issued to another site than the one exchanging the code.
    pub another_audience: Option<bool>,
    /// Expired before it is given.
    pub expired: Option<bool>,
    /// Carrying another nonce than the one the reader was sent with, or none.
    pub nonce: Option<Nonce>,
    /// Naming nobody.
    pub no_subject: Option<bool>,
    /// Hanging up on the exchange rather than answering it.
    pub hang_up_on_the_exchange: Option<bool>,
    /// Not answering for its keys, or answering with something else.
    pub keys: Option<Keys>,
    /// Taking a code again after it has been exchanged, as Google does not, so that the site's own
    /// guard against a way back followed twice is all there is to stop it.
    pub takes_codes_again: Option<bool>,
}

// What the scenario has Google say and how it is to behave: one scenario at a time, so one of
// each, emptied before every scenario.
static SAYS: Mutex<Option<GoogleSays>> = Mutex::new(None);
static MISBEHAVING: Mutex<Misbehaving> = Mutex::new(Misbehaving {
    signing: None,
    another_issuer: None,
    another_audience: None,
    expired: None,
    nonce: None,
    no_subject: None,
    hang_up_on_the_exchange: None,
    keys: None,
    takes_codes_again: None,
});

fn says() -> std::sync::MutexGuard<'static, Option<GoogleSays>> {
    SAYS.lock().expect("what Google says")
}

fn saying(change: impl FnOnce(&mut GoogleSays)) {
    change(says().get_or_insert_with(GoogleSays::default));
}

fn misbehaving() -> Misbehaving {
    *MISBEHAVING.lock().expect("how the stand-in misbehaves")
}

/// What runs before every scenario: Google says nothing, and behaves.
pub fn before() {
    *says() = Some(GoogleSays::default());
    *MISBEHAVING.lock().expect("how the stand-in misbehaves") = Misbehaving::default();
}

/// How the stand-in is to misbehave from now on, on top of how it already does. Nothing, until a
/// scenario says.
pub fn misbehave(how: Misbehaving) {
    let mut now = MISBEHAVING.lock().expect("how the stand-in misbehaves");
    *now = Misbehaving {
        signing: how.signing.or(now.signing),
        another_issuer: how.another_issuer.or(now.another_issuer),
        another_audience: how.another_audience.or(now.another_audience),
        expired: how.expired.or(now.expired),
        nonce: how.nonce.or(now.nonce),
        no_subject: how.no_subject.or(now.no_subject),
        hang_up_on_the_exchange: how.hang_up_on_the_exchange.or(now.hang_up_on_the_exchange),
        keys: how.keys.or(now.keys),
        takes_codes_again: how.takes_codes_again.or(now.takes_codes_again),
    };
}

/// Who Google says the reader is.
struct Identity {
    subject: String,
    email_address: String,
    verified: bool,
    name: Option<String>,
}

// Each thing Google says is asked for, rather than defaulted, so that a scenario leaving one out
// fails for that rather than for what a default did.
fn identity() -> Result<Identity, String> {
    let said = says().clone().unwrap_or_default();
    let subject = said.subject.ok_or("Google knows the reader as nobody.")?;
    let email_address = said.email_address.ok_or("Google gives no email address.")?;
    let verified = said.verified.ok_or("Google says nothing of verifying.")?;
    let name = match said.name.ok_or("Google says nothing of a name.")? {
        NameSaid::Called(name) => Some(name),
        NameSaid::Nameless => None,
    };
    Ok(Identity {
        subject,
        email_address,
        verified,
        name,
    })
}

#[given(expr = "Google knows the reader as {string}")]
async fn google_knows_the_reader_as(_world: &mut WebWorld, subject: String) {
    saying(|says| says.subject = Some(subject));
}

#[given(expr = "Google gives the email address {string}")]
async fn google_gives_the_email_address(_world: &mut WebWorld, address: String) {
    saying(|says| says.email_address = Some(address));
}

#[given("Google has verified the email address")]
async fn google_has_verified_the_email_address(_world: &mut WebWorld) {
    saying(|says| says.verified = Some(true));
}

#[given("Google has not verified the email address")]
async fn google_has_not_verified_the_email_address(_world: &mut WebWorld) {
    saying(|says| says.verified = Some(false));
}

#[given(expr = "Google calls the reader {string}")]
async fn google_calls_the_reader(_world: &mut WebWorld, name: String) {
    saying(|says| says.name = Some(NameSaid::Called(name)));
}

#[given("Google gives no name")]
async fn google_gives_no_name(_world: &mut WebWorld) {
    saying(|says| says.name = Some(NameSaid::Nameless));
}

#[given("the reader will turn Google down")]
async fn the_reader_will_turn_google_down(_world: &mut WebWorld) {
    saying(|says| says.turned_down = true);
}

#[given("Google cannot be reached")]
async fn google_cannot_be_reached(_world: &mut WebWorld) {
    saying(|says| says.unreachable = true);
}

/// The keys made once for the run, and the public half of the first as it is published.
struct RunKeys {
    published: RsaKeyPair,
    unpublished: RsaKeyPair,
    jwk: Value,
}

// The second is never published, and signs under the same key id as the first, so that a token
// signed with it is refused for its signature rather than for naming a key nobody has.
static KEYS: LazyLock<RunKeys> = LazyLock::new(|| {
    let published = RsaKeyPair::generate(KeySize::Rsa2048).expect("a key for the run");
    let unpublished = RsaKeyPair::generate(KeySize::Rsa2048).expect("another key for the run");
    let components = PublicKeyComponents::<Vec<u8>>::from(published.public_key());
    let jwk = json!({
        "kty": "RSA",
        "n": base64url(&components.n),
        "e": base64url(&components.e),
        "kid": "scenarios",
        "alg": "RS256",
        "use": "sig",
    });
    RunKeys {
        published,
        unpublished,
        jwk,
    }
});

fn base64url(value: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(value)
}

fn signed(claims: &Value, key: Option<&RsaKeyPair>) -> String {
    let Some(key) = key else {
        return format!(
            "{}.{}.",
            base64url(json!({ "alg": "none" }).to_string().as_bytes()),
            base64url(claims.to_string().as_bytes())
        );
    };
    let unsigned = format!(
        "{}.{}",
        base64url(
            json!({ "alg": "RS256", "kid": "scenarios" })
                .to_string()
                .as_bytes()
        ),
        base64url(claims.to_string().as_bytes())
    );
    let mut signature = vec![0_u8; key.public_modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        unsigned.as_bytes(),
        &mut signature,
    )
    .expect("the token signed");
    format!("{unsigned}.{}", base64url(&signature))
}

// Who the code is for is asked of the scenario when the code is exchanged, not when it is given:
// a scenario about Google turning the site away never says who the reader is.
#[derive(Clone, Debug)]
struct Issued {
    nonce: Option<String>,
    challenge: Option<String>,
}

static CODES: LazyLock<Mutex<HashMap<String, Issued>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn codes() -> std::sync::MutexGuard<'static, HashMap<String, Issued>> {
    CODES.lock().expect("the codes given")
}

/// What the stand-in answers: a status, headers and a body, or nothing, when it hangs up, as a
/// service that hangs up does.
enum Answer {
    Said {
        status: u16,
        headers: Vec<(&'static str, String)>,
        body: String,
    },
    HangUp,
}

fn json_answer(status: u16, body: &Value) -> Answer {
    Answer::Said {
        status,
        headers: vec![("content-type", "application/json".to_owned())],
        body: body.to_string(),
    }
}

/// An id nobody could guess, written as a UUID is.
fn random_id() -> String {
    let hex = random_hex(16);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

const HOUR_SECONDS: u64 = 60 * 60;

/// A code for whoever the scenario has Google say the reader is, made without the site having sent
/// anybody.
pub fn a_code_nobody_was_sent_for() -> String {
    let code = random_id();
    codes().insert(
        code.clone(),
        Issued {
            nonce: None,
            challenge: None,
        },
    );
    code
}

// A good token, with the one thing about it changed that the scenario has it misbehave by, and
// nothing else.
fn token_for(issued: &Issued, itself: &str) -> Result<String, String> {
    let who = identity()?;
    let wrong = misbehaving();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a moment after 1970")
        .as_secs();
    let nonce = match wrong.nonce {
        Some(Nonce::Another) => Some(random_id()),
        Some(Nonce::None) => None,
        None => issued.nonce.clone(),
    };
    let expired = wrong.expired == Some(true);
    let mut claims = Map::new();
    claims.insert(
        "iss".to_owned(),
        json!(if wrong.another_issuer == Some(true) {
            "https://somebody-else.example"
        } else {
            itself
        }),
    );
    claims.insert(
        "aud".to_owned(),
        json!(if wrong.another_audience == Some(true) {
            "another-sites-client"
        } else {
            GOOGLE_CREDENTIALS_FOR_SCENARIOS.client_id
        }),
    );
    if wrong.no_subject != Some(true) {
        claims.insert("sub".to_owned(), json!(who.subject));
    }
    claims.insert(
        "iat".to_owned(),
        json!(if expired { now - 2 * HOUR_SECONDS } else { now }),
    );
    claims.insert(
        "exp".to_owned(),
        json!(if expired {
            now - HOUR_SECONDS
        } else {
            now + 5 * 60
        }),
    );
    claims.insert("email".to_owned(), json!(who.email_address));
    claims.insert("email_verified".to_owned(), json!(who.verified));
    if let Some(name) = who.name {
        claims.insert("name".to_owned(), json!(name));
    }
    if let Some(nonce) = nonce {
        claims.insert("nonce".to_owned(), json!(nonce));
    }
    let keys = &*KEYS;
    Ok(signed(
        &Value::Object(claims),
        match wrong.signing {
            Some(Signing::None) => None,
            Some(Signing::Unpublished) => Some(&keys.unpublished),
            None => Some(&keys.published),
        },
    ))
}

/// A request as the stand-in reads it.
struct Request {
    method: String,
    target: String,
    body: String,
}

// Read to the end of its head, then for as long as its head says its body is.
async fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut read = Vec::new();
    let mut buffer = [0_u8; 4096];
    let head_ends = loop {
        if let Some(at) = read.windows(4).position(|end| end == b"\r\n\r\n") {
            break at + 4;
        }
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return None,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    };
    let head = String::from_utf8_lossy(&read[..head_ends]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_owned();
    let target = first.next()?.to_owned();
    let length: usize = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0);
    while read.len() < head_ends + length {
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    }
    let end = read.len().min(head_ends + length);
    Some(Request {
        method,
        target,
        body: String::from_utf8_lossy(&read[head_ends..end]).into_owned(),
    })
}

// What `name` is set to in an address's query, as `URLSearchParams.set` sets it: in place of the
// first it had, with the rest of the same name gone, or at the end where it had none.
fn set_in_query(url: &mut url::Url, name: &str, value: &str) {
    let mut pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    match pairs.iter().position(|(each, _)| each == name) {
        Some(at) => {
            value.clone_into(&mut pairs[at].1);
            let mut seen = 0;
            pairs.retain(|(each, _)| {
                if each == name {
                    seen += 1;
                    seen == 1
                } else {
                    true
                }
            });
        }
        None => pairs.push((name.to_owned(), value.to_owned())),
    }
    url.query_pairs_mut().clear().extend_pairs(pairs);
}

// Each name's first value, as `URLSearchParams.get` reads it.
fn first_of(pairs: impl Iterator<Item = (String, String)>) -> HashMap<String, String> {
    let mut first = HashMap::new();
    for (name, value) in pairs {
        first.entry(name).or_insert(value);
    }
    first
}

fn answer(request: &Request, at: &str) -> Result<Answer, String> {
    let url = url::Url::parse(&format!("{at}{}", request.target))
        .map_err(|failure| format!("{}: {failure}", request.target))?;
    let query = first_of(url.query_pairs().into_owned());
    let wrong = misbehaving();

    if url.path() == "/keys" {
        return Ok(match wrong.keys {
            Some(Keys::NoAnswer) => Answer::HangUp,
            Some(Keys::NotKeys) => json_answer(200, &json!({ "these": "are not keys" })),
            None => json_answer(200, &json!({ "keys": [KEYS.jwk.clone()] })),
        });
    }

    if url.path() == "/authorize" {
        let mut back = url::Url::parse(query.get("redirect_uri").map_or("", String::as_str))
            .map_err(|failure| format!("Invalid URL: {failure}"))?;
        set_in_query(
            &mut back,
            "state",
            query.get("state").map_or("", String::as_str),
        );
        let turned_down = says().as_ref().is_some_and(|said| said.turned_down);
        if turned_down {
            set_in_query(&mut back, "error", "access_denied");
        } else {
            let code = random_id();
            codes().insert(
                code.clone(),
                Issued {
                    nonce: query.get("nonce").cloned(),
                    challenge: query.get("code_challenge").cloned(),
                },
            );
            set_in_query(&mut back, "code", &code);
        }
        return Ok(Answer::Said {
            status: 302,
            headers: vec![("location", back.to_string())],
            body: String::new(),
        });
    }

    if url.path() == "/token" && request.method == "POST" {
        if wrong.hang_up_on_the_exchange == Some(true) {
            return Ok(Answer::HangUp);
        }
        // Google being away, as the site sees it: the back channel fails.
        if says().as_ref().is_some_and(|said| said.unreachable) {
            return Ok(json_answer(503, &json!({})));
        }

        let form = first_of(url::form_urlencoded::parse(request.body.as_bytes()).into_owned());
        let field = |name: &str| form.get(name).map(String::as_str);
        let code = field("code").unwrap_or_default();
        let issued = codes().get(code).cloned();
        // A code is good once, as Google's is, unless the scenario says not.
        if wrong.takes_codes_again != Some(true) {
            codes().remove(code);
        }
        let verifier = field("code_verifier").unwrap_or_default();
        let good = issued.as_ref().filter(|issued| {
            field("client_id") == Some(GOOGLE_CREDENTIALS_FOR_SCENARIOS.client_id)
                && field("client_secret") == Some(GOOGLE_CREDENTIALS_FOR_SCENARIOS.client_secret)
                && issued.challenge.as_deref()
                    == Some(base64url(digest(&SHA256, verifier.as_bytes()).as_ref()).as_str())
        });
        let Some(issued) = good else {
            return Ok(json_answer(400, &json!({ "error": "invalid_grant" })));
        };
        return Ok(json_answer(
            200,
            &json!({
                "access_token": random_id(),
                "token_type": "Bearer",
                "expires_in": 3600,
                "id_token": token_for(issued, at)?,
            }),
        ));
    }

    Ok(json_answer(404, &json!({})))
}

fn reason_of(status: u16) -> &'static str {
    match status {
        200 => "OK",
        302 => "Found",
        400 => "Bad Request",
        404 => "Not Found",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    }
}

async fn serve(mut stream: TcpStream, at: String) {
    let Some(request) = read_request(&mut stream).await else {
        return;
    };
    // What went wrong in answering is said back, as the TypeScript harness says it, so that the
    // site's refusal and the log name it.
    let said = answer(&request, &at).unwrap_or_else(|failure| Answer::Said {
        status: 500,
        headers: Vec::new(),
        body: failure,
    });
    let Answer::Said {
        status,
        headers,
        body,
    } = said
    else {
        // Dropped, as Node's socket is destroyed: the connection closes with nothing said.
        return;
    };
    let headers: String = headers
        .iter()
        .flat_map(|(name, value)| [name, ": ", value.as_str(), "\r\n"])
        .collect();
    let head = format!(
        "HTTP/1.1 {status} {}\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n",
        reason_of(status),
        body.len()
    );
    // A site that has hung up on the answer is no failure of the stand-in's.
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// The stand-in while it runs: where it answers, and what it is doing.
struct StandingIn {
    at: String,
    listening: JoinHandle<()>,
    answering: std::sync::Arc<Mutex<Vec<JoinHandle<()>>>>,
}

static STANDING_IN: Mutex<Option<StandingIn>> = Mutex::new(None);

/// Starts the stand-in for the run, if it is not started, and says where it answers, with no
/// slash after.
///
/// # Panics
///
/// Where this machine gives no port to listen on.
pub async fn start_stand_in_google() -> String {
    if let Some(standing_in) = STANDING_IN.lock().expect("the stand-in").as_ref() {
        return standing_in.at.clone();
    }
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port for the stand-in for Google");
    let at = format!(
        "http://{}",
        listener.local_addr().expect("the stand-in's address")
    );
    // Made now rather than when the first token is asked for, which would keep the site waiting.
    LazyLock::force(&KEYS);
    let answering = std::sync::Arc::new(Mutex::new(Vec::new()));
    let listening = tokio::spawn({
        let at = at.clone();
        let answering = std::sync::Arc::clone(&answering);
        async move {
            while let Ok((stream, _)) = listener.accept().await {
                let task = tokio::spawn(serve(stream, at.clone()));
                let mut answering = answering.lock().expect("the stand-in's connections");
                answering.retain(|each: &JoinHandle<()>| !each.is_finished());
                answering.push(task);
            }
        }
    });
    let mut standing_in = STANDING_IN.lock().expect("the stand-in");
    if let Some(already) = standing_in.as_ref() {
        // Started meanwhile by another caller, whose stand-in is the run's.
        listening.abort();
        return already.at.clone();
    }
    *standing_in = Some(StandingIn {
        at: at.clone(),
        listening,
        answering,
    });
    at
}

/// Stops the stand-in, with the run.
pub async fn stop_stand_in_google() {
    let stopping = STANDING_IN.lock().expect("the stand-in").take();
    let Some(stopping) = stopping else {
        return;
    };
    stopping.listening.abort();
    let answering = std::mem::take(&mut *stopping.answering.lock().expect("its connections"));
    for each in answering {
        each.abort();
    }
}

/// Starts the stand-in, as the run's site asks for it (site.rs): [`start_stand_in_google`].
pub async fn start() -> String {
    start_stand_in_google().await
}

/// Stops the stand-in, as the run's site asks for it (site.rs): [`stop_stand_in_google`].
pub async fn stop() {
    stop_stand_in_google().await;
}
