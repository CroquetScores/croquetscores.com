//! Google's sign-in, as OpenID Connect: where to send a reader, and who they are once Google has
//! sent them back with a code.
//!
//! The code is exchanged for an ID token over the back channel, from here to Google with the site's
//! own secret, and the token is checked against Google's published keys: its signature, that Google
//! issued it, that it was issued to this site, that it has not expired, and that it carries the
//! nonce this site sent the reader with. Only then is anything it says believed. PKCE rides along
//! as well, so that a code taken from the reader's address bar is no use without the verifier that
//! stayed in their browser's cookie.

use std::time::Duration;

use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use jsonwebtoken::jwk::{AlgorithmParameters, Jwk, KeyAlgorithm, PublicKeyUse};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::outside_answer::read_at_most;

/// Where Google answers. Google's own, unless a scenario stands one in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleEndpoints {
    /// Every issuer Google's tokens may name.
    pub issuers: Vec<String>,
    /// The page a reader is sent to.
    pub authorization: String,
    /// Where a code is exchanged for a token.
    pub token: String,
    /// Where the keys a token is checked with are published.
    pub keys: String,
}

impl GoogleEndpoints {
    /// Google's own, from its discovery document. Written here rather than fetched from it as the
    /// site starts, so that Google being down then does not stop the site starting; they have not
    /// changed in years, and a token that fails to check against them is refused rather than
    /// believed.
    #[must_use]
    pub fn googles_own() -> Self {
        Self {
            issuers: vec![
                "https://accounts.google.com".to_owned(),
                "accounts.google.com".to_owned(),
            ],
            authorization: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token: "https://oauth2.googleapis.com/token".to_owned(),
            keys: "https://www.googleapis.com/oauth2/v3/certs".to_owned(),
        }
    }
}

/// What Google knows the site by.
#[derive(Clone, PartialEq, Eq)]
pub struct GoogleCredentials {
    /// The site's name to Google, which is no secret: it is in where every reader is sent.
    pub client_id: String,
    /// The site's secret, sent only over the back channel.
    pub client_secret: String,
}

// Written by hand so that the secret is in no log, however the credentials come to be shown.
impl std::fmt::Debug for GoogleCredentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GoogleCredentials")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

/// What a reader is sent to Google with. Shown only as where the reader is sent back to, so that
/// the state and the nonce are in no log.
#[derive(Clone, Copy)]
pub struct Asking<'a> {
    /// Where Google is to send the reader back to.
    pub redirect_uri: &'a str,
    /// What Google hands back unchanged, so that the way back is known to be this sign-in's.
    pub state: &'a str,
    /// What Google writes into the token, so that the token is known to be this sign-in's.
    pub nonce: &'a str,
    /// The SHA-256 of the verifier, which stays with the reader until the code is exchanged.
    pub code_challenge: &'a str,
}

impl std::fmt::Debug for Asking<'_> {
    // The state, the nonce and the challenge are left out, so that they are in no log.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Asking")
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}

/// What a reader came back from Google with, and what they were sent with. Shown only as where the
/// reader was sent back to, so that the code and its verifier are in no log.
#[derive(Clone, Copy)]
pub struct Returned<'a> {
    /// The code Google sent the reader back with.
    pub code: &'a str,
    /// The verifier whose challenge the reader was sent with.
    pub code_verifier: &'a str,
    /// Where the reader was sent back to, which Google checks is where it sent them.
    pub redirect_uri: &'a str,
    /// The nonce the reader was sent with.
    pub nonce: &'a str,
}

impl std::fmt::Debug for Returned<'_> {
    // The code, its verifier and the nonce are left out, so that they are in no log.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Returned")
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}

/// Who Google says the reader is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleClaims {
    /// What Google knows the reader by, which never changes.
    pub subject: String,
    /// The reader's email address, as Google gives it.
    pub email_address: String,
    /// Whether Google says the address is the reader's.
    pub email_address_verified: bool,
    /// What Google calls the reader, where it calls them anything.
    pub name: Option<String>,
}

/// How long Google is waited for before it is taken to be unreachable.
const WAIT: Duration = Duration::from_secs(5);

// The most of an answer that is read. A token and a set of keys are a few kilobytes each; an
// answer that runs on past this is neither, and is not read to its end to find out.
const MOST_READ: usize = 256 * 1024;

async fn read(response: &mut reqwest::Response) -> Option<Vec<u8>> {
    read_at_most(response, MOST_READ).await
}

fn unreachable(message: impl Into<String>) -> Refused {
    Refused::new("Google.Unreachable", message)
}

fn refused(message: impl Into<String>) -> Refused {
    Refused::new("Google.Refused", message)
}

/// Google's sign-in, asked with the site's credentials at the endpoints it is given.
pub struct GoogleOpenIdConnect {
    credentials: GoogleCredentials,
    endpoints: GoogleEndpoints,
    client: reqwest::Client,
    // Fetched when first needed and kept, and fetched again when a token names a key that is not
    // among them, which is how Google changing its keys is followed. Held across the fetch, so
    // that sign-ins arriving together wait on the one fetch rather than each making its own.
    //
    // Nothing limits how often they are fetched again, and nothing fetches them again for their
    // age, as the TypeScript site's library did both. A token reaches here only from Google
    // itself, over the back channel, so a token naming a key that is not among them is Google
    // having changed its keys and not somebody making Google be asked; and a key Google has stopped
    // publishing signs nothing that arrives that way.
    keys: Mutex<Option<Vec<Jwk>>>,
}

impl std::fmt::Debug for GoogleOpenIdConnect {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GoogleOpenIdConnect")
            .field("credentials", &self.credentials)
            .field("endpoints", &self.endpoints)
            .finish_non_exhaustive()
    }
}

impl GoogleOpenIdConnect {
    /// Google's sign-in for the site `credentials` name, asked at `endpoints`.
    ///
    /// # Errors
    ///
    /// The HTTP client's failure to be made, and the token library having nothing to check a
    /// signature with, which is the build being wrong and is better said as the site starts than
    /// by the first reader to come back.
    pub fn new(
        credentials: GoogleCredentials,
        endpoints: GoogleEndpoints,
    ) -> Result<Self, Failure> {
        // The library takes its cryptography from whichever one of its two features is built in,
        // and has none where something else in the build has turned on the other as well.
        if jsonwebtoken::crypto::CryptoProvider::try_get_default().is_none() {
            return Err(
                "The token library was built with no one way of checking a signature.".into(),
            );
        }
        Ok(Self {
            credentials,
            endpoints,
            // Redirects are not followed: an answer that sends the exchange somewhere else is not
            // Google's, and following it would send the site's secret wherever it pointed.
            client: reqwest::Client::builder()
                .timeout(WAIT)
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            keys: Mutex::new(None),
        })
    }

    /// Where to send a reader to sign in with Google.
    ///
    /// # Errors
    ///
    /// The page readers are sent to not being an address, which is the site's own settings being
    /// wrong and nothing a reader did.
    pub fn where_to_send(&self, asking: Asking<'_>) -> Result<String, Failure> {
        let mut url = reqwest::Url::parse(&self.endpoints.authorization)?;
        url.query_pairs_mut()
            .clear()
            .append_pair("client_id", &self.credentials.client_id)
            .append_pair("redirect_uri", asking.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("state", asking.state)
            .append_pair("nonce", asking.nonce)
            .append_pair("code_challenge", asking.code_challenge)
            .append_pair("code_challenge_method", "S256");
        Ok(url.into())
    }

    /// Who the reader is, from the code Google sent them back with.
    ///
    /// # Errors
    ///
    /// `Google.Unreachable` when Google could not be asked, and `Google.Refused` when what it
    /// answered is not to be believed.
    pub async fn who_came_back(&self, returned: Returned<'_>) -> Result<GoogleClaims, Refused> {
        let id_token = self.exchange(returned).await?;

        // Which key the token says it was signed with. A token whose heading cannot be read, one
        // that is not signed at all among them, names none and is refused before Google is asked
        // for its keys.
        let header = jsonwebtoken::decode_header(&id_token)
            .map_err(|failure| refused(format!("Google's token did not check: {failure}")))?;
        let key = self
            .key_named(header.kid.as_deref())
            .await?
            .ok_or_else(|| {
                refused("Google's token is signed with a key Google does not publish.")
            })?;
        let key = DecodingKey::from_jwk(&key)
            .map_err(|failure| refused(format!("Google's token did not check: {failure}")))?;

        // RS256 and nothing else: it is what Google signs with, and a token saying it was signed
        // some other way is not one of Google's.
        let mut checks = Validation::new(Algorithm::RS256);
        checks.set_issuer(&self.endpoints.issuers);
        checks.set_audience(&[&self.credentials.client_id]);
        checks.set_required_spec_claims(&["exp", "iss", "aud"]);
        // An expired token is expired: nothing is allowed for a clock that is out, as the
        // TypeScript site allows nothing.
        checks.leeway = 0;
        checks.validate_nbf = true;
        let payload = jsonwebtoken::decode::<Value>(&id_token, &key, &checks)
            .map_err(|failure| refused(format!("Google's token did not check: {failure}")))?
            .claims;

        if payload.get("nonce").and_then(Value::as_str) != Some(returned.nonce) {
            return Err(refused("Google's token was not made for this sign-in."));
        }
        let (Some(subject), Some(email_address)) = (
            payload.get("sub").and_then(Value::as_str),
            payload.get("email").and_then(Value::as_str),
        ) else {
            return Err(refused("Google's token names nobody."));
        };
        Ok(GoogleClaims {
            subject: subject.to_owned(),
            email_address: email_address.to_owned(),
            // Only a plain true is a yes: anything else Google might say is not.
            email_address_verified: payload.get("email_verified") == Some(&Value::Bool(true)),
            name: payload
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .map(str::to_owned),
        })
    }

    // The ID token Google gives for the code.
    async fn exchange(&self, returned: Returned<'_>) -> Result<String, Refused> {
        let mut response = self
            .client
            .post(&self.endpoints.token)
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", returned.code),
                ("code_verifier", returned.code_verifier),
                ("redirect_uri", returned.redirect_uri),
                ("client_id", &self.credentials.client_id),
                ("client_secret", &self.credentials.client_secret),
            ])
            .send()
            .await
            .map_err(|_| unreachable("Google could not be asked for the token."))?;
        let status = response.status();
        let no_token = || refused(format!("Google did not give a token: {status}."));
        // Google refusing the code is a code that was not good, which is the reader's sign-in and
        // not Google's health. Any other answer that is not a token's is Google being away:
        // Google failing, or something in the way sending the exchange elsewhere, which is not
        // followed.
        if status.is_client_error() {
            return Err(no_token());
        }
        if !status.is_success() {
            return Err(unreachable(format!("Google answered {status}.")));
        }
        // An answer that cannot be read as one carrying a token carries none.
        let body = read(&mut response).await.ok_or_else(no_token)?;
        serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|body| body.get("id_token")?.as_str().map(str::to_owned))
            .ok_or_else(no_token)
    }

    // The key Google publishes under `named` for signing tokens, or none where it publishes no
    // such key. The keys not being had at all is Google being away, not a token being bad.
    async fn key_named(&self, named: Option<&str>) -> Result<Option<Jwk>, Refused> {
        // A token naming no key is checked with the only key there is, and with none where there
        // are several, since nothing says which.
        let among = |keys: &[Jwk]| match named {
            Some(named) => keys
                .iter()
                .find(|key| key.common.key_id.as_deref() == Some(named))
                .cloned(),
            None => match keys {
                [only] => Some(only.clone()),
                _ => None,
            },
        };
        let mut kept = self.keys.lock().await;
        if let Some(found) = kept.as_deref().and_then(among) {
            return Ok(Some(found));
        }
        let fetched = self.fetch_keys().await?;
        let found = among(&fetched);
        *kept = Some(fetched);
        Ok(found)
    }

    async fn fetch_keys(&self) -> Result<Vec<Jwk>, Refused> {
        let could_not = || unreachable("Google's keys could not be fetched.");
        let mut response = self
            .client
            .get(&self.endpoints.keys)
            .send()
            .await
            .map_err(|_| could_not())?;
        if !response.status().is_success() {
            return Err(could_not());
        }
        let body = read(&mut response).await.ok_or_else(could_not)?;
        // Something other than keys, answered for the keys, is Google being unwell rather than the
        // token being bad.
        let published = serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|body| body.get("keys")?.as_array().cloned())
            .ok_or_else(|| unreachable("Google answered for its keys with something else."))?;
        // Each key read on its own, and one that cannot be read left out, so that a key of a kind
        // not known here, published beside the others, does not take the others with it.
        Ok(published
            .into_iter()
            .filter_map(|key| serde_json::from_value::<Jwk>(key).ok())
            .filter(signs_tokens)
            .collect())
    }
}

// Whether `key` is one a token may be checked with: an RSA key, not published for anything but
// signing, nor for signing any way but the one way tokens are signed here.
fn signs_tokens(key: &Jwk) -> bool {
    matches!(key.algorithm, AlgorithmParameters::RSA(_))
        && matches!(
            key.common.public_key_use,
            None | Some(PublicKeyUse::Signature)
        )
        && matches!(key.common.key_algorithm, None | Some(KeyAlgorithm::RS256))
}
