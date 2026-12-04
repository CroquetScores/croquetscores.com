// A fake of Google's part in OpenID Connect, on a port of its own. It answers where Google
// answers: the page a reader is sent to, the endpoint a code is exchanged at, and the keys a token
// is checked with. It says whatever a scenario has Google say and signs it with a key made for the
// run. The site is pointed at it and checks what it says exactly as it would check Google, so a
// scenario that passes has had its token's signature, issuer, audience, nonce and PKCE checked for
// real.
//
// It signs its tokens itself, with the cryptography library and not with the library the site
// checks them with, so that a token is not believed only because one library agrees with itself.
//
// It can be told to misbehave, one way at a time, so that a scenario can hold each of those checks
// to a token that fails it and nothing else.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_infrastructure::google_open_id_connect::{GoogleCredentials, GoogleEndpoints};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// What the scenarios' site is known to Google by. It is nobody's: what matters is that whatever
/// the site was given is what the fake is sent.
pub const CLIENT_ID: &str = "the-scenarios-client";
pub const CLIENT_SECRET: &str = "the scenarios' client secret";

pub fn credentials_for_scenarios() -> GoogleCredentials {
    GoogleCredentials {
        client_id: CLIENT_ID.to_owned(),
        client_secret: CLIENT_SECRET.to_owned(),
    }
}

/// How a token is signed, where it is not signed as Google signs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signing {
    /// With a key the fake does not publish.
    Unpublished,
    /// Not at all.
    None,
}

/// What nonce a token carries, where it is not the one the reader was sent with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nonce {
    Another,
    None,
}

/// What is answered for the keys, where it is not the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keys {
    NoAnswer,
    SomethingElse,
    /// The keys, the one tokens are signed with said to be for something other than signing.
    NotForSigning,
    /// The keys, and beside them one that cannot be read as a key.
    WithOneUnreadable,
}

/// The ways the fake is to misbehave. None, until a scenario says.
#[derive(Debug, Clone, Copy, Default)]
pub struct Misbehaving {
    pub signing: Option<Signing>,
    /// Naming another issuer than itself.
    pub another_issuer: bool,
    /// Issued to another site than the one exchanging the code.
    pub another_audience: bool,
    /// Expired before it is given.
    pub expired: bool,
    pub nonce: Option<Nonce>,
    /// Naming nobody.
    pub no_subject: bool,
    /// Hanging up on the exchange rather than answering it.
    pub hang_up_on_the_exchange: bool,
    /// Sending the exchange elsewhere rather than answering it.
    pub send_the_exchange_elsewhere: bool,
    pub keys: Option<Keys>,
}

/// What a scenario has Google say of the reader, and of itself. Each thing is asked for when a
/// token is made, rather than defaulted, so that a scenario leaving one out fails for that rather
/// than for what a default did.
#[derive(Debug, Clone, Default)]
pub struct Says {
    pub subject: Option<String>,
    pub email_address: Option<String>,
    pub verified: Option<bool>,
    /// Nothing where the scenario is silent, and nothing inside where Google gives no name.
    pub name: Option<Option<String>>,
    /// Google being away, as the site sees it: the back channel fails.
    pub unreachable: bool,
    /// Google has changed the key it signs with, as it does every few weeks: tokens are signed
    /// with the new key, under a name of its own, and both are published.
    pub changed_its_key: bool,
}

// What a code was given with: the nonce to write into its token, and the challenge its verifier
// has to answer.
#[derive(Debug)]
struct Issued {
    nonce: Option<String>,
    challenge: Option<String>,
}

#[derive(Debug, Default)]
struct Told {
    says: Says,
    misbehaving: Misbehaving,
    codes: HashMap<String, Issued>,
    asked_for_its_keys: usize,
}

// Keys made once for the run: making one is slow enough to notice, and a scenario is not about
// which key it is. The second is never published, and signs under the same name as the first, so
// that a token signed with it is refused for its signature rather than for naming a key nobody has.
// The third is the one Google changes to, published under a name of its own once it has.
struct SigningKeys {
    published: KeyPair,
    unpublished: KeyPair,
    changed_to: KeyPair,
}

const KEY_NAME: &str = "scenarios";
const CHANGED_KEY_NAME: &str = "scenarios-changed";

fn the_keys() -> &'static SigningKeys {
    static KEYS: OnceLock<SigningKeys> = OnceLock::new();
    KEYS.get_or_init(|| SigningKeys {
        published: KeyPair::generate(KeySize::Rsa2048).expect("a key"),
        unpublished: KeyPair::generate(KeySize::Rsa2048).expect("a key"),
        changed_to: KeyPair::generate(KeySize::Rsa2048).expect("a key"),
    })
}

fn base64url(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

// A key as Google publishes its own, under `name` and for `used_for`.
fn published(key: &KeyPair, name: &str, used_for: &str) -> Value {
    let public = key.public_key();
    json!({
        "kty": "RSA",
        "kid": name,
        "alg": "RS256",
        "use": used_for,
        "n": base64url(public.modulus().big_endian_without_leading_zero()),
        "e": base64url(public.exponent().big_endian_without_leading_zero()),
    })
}

fn signed(claims: &Value, key: &KeyPair, name: &str) -> String {
    let heading = json!({ "alg": "RS256", "kid": name, "typ": "JWT" });
    let signing = format!(
        "{}.{}",
        base64url(heading.to_string()),
        base64url(claims.to_string())
    );
    let mut signature = vec![0; key.public_modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        signing.as_bytes(),
        &mut signature,
    )
    .expect("a signature");
    format!("{signing}.{}", base64url(signature))
}

// A token saying it is not signed, as the specification writes one: no signature after the last
// full stop.
fn unsigned(claims: &Value) -> String {
    let heading = json!({ "alg": "none", "typ": "JWT" });
    format!(
        "{}.{}.",
        base64url(heading.to_string()),
        base64url(claims.to_string())
    )
}

fn a_secret() -> String {
    uuid::Uuid::new_v4().to_string()
}

const HOUR_SECONDS: u64 = 60 * 60;

// What is sent back: an answer, or nothing, the connection dropped as a service that hangs up
// drops it.
enum Answer {
    Said(String),
    HangUp,
}

fn said(status: &str, headers: &str, body: &str) -> Answer {
    Answer::Said(format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    ))
}

fn said_json(status: &str, body: &Value) -> Answer {
    said(
        status,
        "Content-Type: application/json\r\n",
        &body.to_string(),
    )
}

fn pairs_of(encoded: &str) -> HashMap<String, String> {
    reqwest::Url::parse(&format!("http://fake/?{encoded}"))
        .expect("a form")
        .query_pairs()
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect()
}

#[derive(Debug)]
pub struct FakeGoogle {
    at: String,
    told: Arc<Mutex<Told>>,
    listening: JoinHandle<()>,
}

impl FakeGoogle {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let at = format!("http://127.0.0.1:{port}");
        let told: Arc<Mutex<Told>> = Arc::default();
        let (answering, issuer) = (Arc::clone(&told), at.clone());
        let listening = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let (told, issuer) = (Arc::clone(&answering), issuer.clone());
                tokio::spawn(async move {
                    let Some((method, target, body)) = asked(&mut stream).await else {
                        return;
                    };
                    let answer = answer(&told, &issuer, &method, &target, &body);
                    if let Answer::Said(answer) = answer {
                        let _ = stream.write_all(answer.as_bytes()).await;
                    }
                });
            }
        });
        Self {
            at,
            told,
            listening,
        }
    }

    /// Where the fake answers, for the site to be pointed at.
    pub fn endpoints(&self) -> GoogleEndpoints {
        GoogleEndpoints {
            issuers: vec![self.at.clone()],
            authorization: format!("{}/authorize", self.at),
            token: format!("{}/token", self.at),
            keys: format!("{}/keys", self.at),
        }
    }

    /// Changes what Google says of the reader, or of itself.
    pub fn says(&self, change: impl FnOnce(&mut Says)) {
        change(&mut self.told.lock().expect("what it was told").says);
    }

    /// How many times the fake has been asked for its keys.
    pub fn asked_for_its_keys(&self) -> usize {
        self.told
            .lock()
            .expect("what it was told")
            .asked_for_its_keys
    }

    /// Changes how the fake misbehaves from now on.
    pub fn misbehaves(&self, change: impl FnOnce(&mut Misbehaving)) {
        change(&mut self.told.lock().expect("what it was told").misbehaving);
    }
}

impl Drop for FakeGoogle {
    fn drop(&mut self) {
        self.listening.abort();
    }
}

// The method, the target and the body of what was asked, or nothing where the connection ended
// before the whole of it arrived.
async fn asked(stream: &mut tokio::net::TcpStream) -> Option<(String, String, String)> {
    let mut read = Vec::new();
    let mut buffer = [0_u8; 4096];
    let headers_end = loop {
        if let Some(end) = read.windows(4).position(|window| window == b"\r\n\r\n") {
            break end + 4;
        }
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return None,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    };
    let headers = String::from_utf8_lossy(&read[..headers_end]).into_owned();
    let length: usize = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0);
    while read.len() < headers_end + length {
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return None,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    }
    let mut first = headers.split_whitespace();
    Some((
        first.next()?.to_owned(),
        first.next()?.to_owned(),
        String::from_utf8_lossy(&read[headers_end..headers_end + length]).into_owned(),
    ))
}

fn answer(told: &Mutex<Told>, issuer: &str, method: &str, target: &str, body: &str) -> Answer {
    let mut told = told.lock().expect("what it was told");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    if path == "/keys" {
        told.asked_for_its_keys += 1;
        let keys = the_keys();
        let mut publishes = vec![published(
            &keys.published,
            KEY_NAME,
            if told.misbehaving.keys == Some(Keys::NotForSigning) {
                "enc"
            } else {
                "sig"
            },
        )];
        if told.says.changed_its_key {
            publishes.push(published(&keys.changed_to, CHANGED_KEY_NAME, "sig"));
        }
        if told.misbehaving.keys == Some(Keys::WithOneUnreadable) {
            publishes.insert(0, json!({ "kty": 7, "kid": ["not", "a", "name"] }));
        }
        return match told.misbehaving.keys {
            Some(Keys::NoAnswer) => Answer::HangUp,
            Some(Keys::SomethingElse) => said_json("200 OK", &json!({ "these": "are not keys" })),
            _ => said_json("200 OK", &json!({ "keys": publishes })),
        };
    }

    if path == "/authorize" {
        let asked = pairs_of(query);
        let mut back =
            reqwest::Url::parse(&asked["redirect_uri"]).expect("somewhere to go back to");
        let code = a_secret();
        told.codes.insert(
            code.clone(),
            Issued {
                nonce: asked.get("nonce").cloned(),
                challenge: asked.get("code_challenge").cloned(),
            },
        );
        back.query_pairs_mut()
            .append_pair("state", asked.get("state").map_or("", String::as_str))
            .append_pair("code", &code);
        return said("302 Found", &format!("Location: {back}\r\n"), "");
    }

    if path == "/token" && method == "POST" {
        if told.misbehaving.hang_up_on_the_exchange {
            return Answer::HangUp;
        }
        if told.says.unreachable {
            return said_json("503 Service Unavailable", &json!({}));
        }
        if told.misbehaving.send_the_exchange_elsewhere {
            return said(
                "307 Temporary Redirect",
                &format!("Location: {issuer}/elsewhere\r\n"),
                "",
            );
        }
        let form = pairs_of(body);
        let sent = |name: &str| form.get(name).map_or("", String::as_str);
        // A code is good once, as Google's is.
        let issued = told.codes.remove(sent("code"));
        let answers_the_challenge = |issued: &Issued| {
            issued.challenge.as_deref()
                == Some(base64url(Sha256::digest(sent("code_verifier").as_bytes())).as_str())
        };
        return match issued {
            Some(issued)
                if sent("client_id") == CLIENT_ID
                    && sent("client_secret") == CLIENT_SECRET
                    && answers_the_challenge(&issued) =>
            {
                said_json(
                    "200 OK",
                    &json!({
                        "access_token": a_secret(),
                        "token_type": "Bearer",
                        "expires_in": 3600,
                        "id_token": token_for(&told, issuer, &issued),
                    }),
                )
            }
            _ => said_json("400 Bad Request", &json!({ "error": "invalid_grant" })),
        };
    }

    said_json("404 Not Found", &json!({}))
}

// A good token, with the one thing about it changed that the scenario has it misbehave by, and
// nothing else.
fn token_for(told: &Told, issuer: &str, issued: &Issued) -> String {
    let (says, wrong) = (&told.says, told.misbehaving);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a moment after 1970")
        .as_secs();
    let nonce = match wrong.nonce {
        Some(Nonce::Another) => Some(a_secret()),
        Some(Nonce::None) => None,
        None => issued.nonce.clone(),
    };

    let mut claims = Map::new();
    let mut claim = |name: &str, value: Value| {
        claims.insert(name.to_owned(), value);
    };
    claim(
        "iss",
        json!(if wrong.another_issuer {
            "https://somebody-else.example"
        } else {
            issuer
        }),
    );
    claim(
        "aud",
        json!(if wrong.another_audience {
            "another-sites-client"
        } else {
            CLIENT_ID
        }),
    );
    if !wrong.no_subject {
        claim(
            "sub",
            json!(
                says.subject
                    .as_ref()
                    .expect("Google knows the reader as nobody.")
            ),
        );
    }
    let (issued_at, expires) = if wrong.expired {
        (now - 2 * HOUR_SECONDS, now - HOUR_SECONDS)
    } else {
        (now, now + 5 * 60)
    };
    claim("iat", json!(issued_at));
    claim("exp", json!(expires));
    claim(
        "email",
        json!(
            says.email_address
                .as_ref()
                .expect("Google gives no email address.")
        ),
    );
    claim(
        "email_verified",
        json!(says.verified.expect("Google says nothing of verifying.")),
    );
    if let Some(name) = says.name.as_ref().expect("Google says nothing of a name.") {
        claim("name", json!(name));
    }
    if let Some(nonce) = nonce {
        claim("nonce", json!(nonce));
    }
    let claims = Value::Object(claims);

    match wrong.signing {
        Some(Signing::None) => unsigned(&claims),
        Some(Signing::Unpublished) => signed(&claims, &the_keys().unpublished, KEY_NAME),
        None if says.changed_its_key => signed(&claims, &the_keys().changed_to, CHANGED_KEY_NAME),
        None => signed(&claims, &the_keys().published, KEY_NAME),
    }
}
