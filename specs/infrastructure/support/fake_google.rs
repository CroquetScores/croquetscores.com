//! A fake of Google's part in `OpenID Connect`, on a port of its own. It answers where Google
//! answers: the page a reader is sent to, the endpoint a code is exchanged at, and the keys a token
//! is checked with. It says whatever a scenario has Google say and signs it with a key made for the
//! run. The site is pointed at it and checks what it says exactly as it would check Google, so a
//! scenario that passes has had its token's signature, issuer, audience, nonce and PKCE checked for
//! real.
//!
//! It signs its tokens itself, with the cryptography library and not with the library the site
//! checks them with, so that a token is not believed only because one library agrees with itself.
//!
//! It can be told to misbehave, one way at a time, so that a scenario can hold each of those checks
//! to a token that fails it and nothing else.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_infrastructure::outside::google_open_id_connect::{
    GoogleCredentials, GoogleEndpoints,
};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::fake_service::{Answer, asked, pairs_of, said, said_json};

/// What the scenarios' site is known to Google by. It is nobody's: what matters is that whatever
/// the site was given is what the fake is sent.
pub const CLIENT_ID: &str = "the-scenarios-client";
/// The client secret the scenarios' site is given, and the fake is sent.
pub const CLIENT_SECRET: &str = "the scenarios' client secret";

/// The credentials the scenarios' site is given for Google.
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a way to misbehave a scenario sets on its own, and any may be set together"
)]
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

/// What Google says of the reader's name.
#[derive(Debug, Clone)]
pub enum Named {
    /// Google gives this name.
    As(String),
    /// Google gives no name.
    Nameless,
}

/// What a scenario has Google say of the reader, and of itself. Each thing is asked for when a
/// token is made, rather than defaulted, so that a scenario leaving one out fails for that rather
/// than for what a default did.
#[derive(Debug, Clone, Default)]
pub struct Says {
    pub subject: Option<String>,
    pub email_address: Option<String>,
    pub verified: Option<bool>,
    /// Nothing where the scenario is silent.
    pub name: Option<Named>,
    /// Google being away, as the site sees it: the back channel fails.
    pub unreachable: bool,
    /// Google has changed the key it signs with, as it does every few weeks: tokens are signed
    /// with the new key, under a name of its own, and both are published.
    pub changed_its_key: bool,
}

/// What a code was given with: the nonce to write into its token, and the challenge its verifier
/// has to answer.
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

/// Keys made once for the run: making one is slow enough to notice, and a scenario is not about
/// which key it is. The second is never published, and signs under the same name as the first, so
/// that a token signed with it is refused for its signature rather than for naming a key nobody
/// has. The third is the one Google changes to, published under a name of its own once it has.
struct SigningKeys {
    published: KeyPair,
    unpublished: KeyPair,
    changed_to: KeyPair,
}

const KEY_NAME: &str = "scenarios";
const CHANGED_KEY_NAME: &str = "scenarios-changed";

/// The keys made for the run, made the first time they are asked for.
///
/// # Panics
///
/// Where the system cannot make an RSA key, having no random numbers to give.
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

/// A key as Google publishes its own, under `name` and for `used_for`.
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

/// A token of `claims`, signed with `key` under the name `name`.
///
/// # Panics
///
/// Where the system cannot sign, having no random numbers to give.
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

/// A token saying it is not signed, as the specification writes one: no signature after the last
/// full stop.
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

/// A fake of Google's part in signing a reader in, answering on a port of its own.
#[derive(Debug)]
pub struct FakeGoogle {
    at: String,
    told: Arc<Mutex<Told>>,
    listening: JoinHandle<()>,
}

impl FakeGoogle {
    /// The fake, listening on a port of its own on this machine and answering until it is dropped.
    ///
    /// # Panics
    ///
    /// Where no port on this machine can be listened on.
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
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn says(&self, change: impl FnOnce(&mut Says)) {
        change(&mut self.told.lock().expect("what it was told").says);
    }

    /// How many times the fake has been asked for its keys.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn asked_for_its_keys(&self) -> usize {
        self.told
            .lock()
            .expect("what it was told")
            .asked_for_its_keys
    }

    /// Changes how the fake misbehaves from now on.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn misbehaves(&self, change: impl FnOnce(&mut Misbehaving)) {
        change(&mut self.told.lock().expect("what it was told").misbehaving);
    }
}

impl Drop for FakeGoogle {
    fn drop(&mut self) {
        self.listening.abort();
    }
}

/// What the fake answers `method` at `target` with `body`, as Google would answer it.
///
/// # Panics
///
/// Where a lock on what it was told has been poisoned by a panic while it was held; where the
/// reader is sent to be asked without somewhere to go back to, or with an address to go back to
/// that cannot be read; or where the token it is to give cannot be made, as `token_for` says.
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
        let given = told.codes.remove(sent("code"));
        let answers_the_challenge = |given: &Issued| {
            given.challenge.as_deref()
                == Some(base64url(Sha256::digest(sent("code_verifier").as_bytes())).as_str())
        };
        return match given {
            Some(given)
                if sent("client_id") == CLIENT_ID
                    && sent("client_secret") == CLIENT_SECRET
                    && answers_the_challenge(&given) =>
            {
                said_json(
                    "200 OK",
                    &json!({
                        "access_token": a_secret(),
                        "token_type": "Bearer",
                        "expires_in": 3600,
                        "id_token": token_for(&told, issuer, &given),
                    }),
                )
            }
            _ => said_json("400 Bad Request", &json!({ "error": "invalid_grant" })),
        };
    }

    said_json("404 Not Found", &json!({}))
}

/// A good token, with the one thing about it changed that the scenario has it misbehave by, and
/// nothing else.
///
/// # Panics
///
/// Where the clock is before 1970, the system cannot sign, or the scenario has not had Google say
/// who the reader is, their email address, whether it is verified, or their name.
fn token_for(told: &Told, issuer: &str, given: &Issued) -> String {
    let (says, wrong) = (&told.says, told.misbehaving);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a moment after 1970")
        .as_secs();
    let nonce = match wrong.nonce {
        Some(Nonce::Another) => Some(a_secret()),
        Some(Nonce::None) => None,
        None => given.nonce.clone(),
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
    if let Named::As(name) = says.name.as_ref().expect("Google says nothing of a name.") {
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
