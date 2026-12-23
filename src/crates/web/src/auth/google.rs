//! Registering and signing in with Google: sending the reader there, and taking them back.
//!
//! The way back is a request anybody can make, and a page elsewhere could send a reader's browser
//! along it carrying a code of its own choosing, leaving the reader signed in to somebody else's
//! account without knowing it. So the way back is taken only from a browser this site sent to
//! Google a moment ago: sending it there leaves a cookie, signed with the site's secret, holding the
//! state it was sent with, the nonce Google must put in its token, and the PKCE verifier; the way
//! back must carry the same state, and uses the cookie up. A way back with no cookie, another
//! state, or one followed a second time signs nobody in.
//!
//! The cookie also holds which page sent the reader, the register page or the sign in page, and so
//! which one a reader Google did not let in is brought back to, and where a reader signed in goes
//! next. It is kept in the cookie rather than in the address Google is told to come back to,
//! because that address has to be the one Google was given beforehand, and because what is in the
//! signed cookie is what this site put there.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{HOST, LOCATION, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::signing_in::sign_in_with_google::SignInWithGoogle;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::page::layout::encoded_component;
use crate::public::accounts::google_offer::{GOOGLE_PATH, SentFrom};
use crate::public::accounts::register::REGISTER_PATH;
use crate::public::accounts::sign_in::{SIGN_IN_PATH, go_back_to};
use crate::public::site_pages::terms_of_use::{NOT_AGREED, TERMS_OF_USE_FIELD};
use crate::public::{given_at_all, given_once};
use crate::readers::cookies::cookie_of;
use crate::readers::session::start_session;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, WithStatus};
use crate::serving::site::served_as_of;

/// Where Google sends the reader back to.
pub const CALLBACK_PATH: &str = "/auth/google/callback";

/// Where a reader who registered with Google is taken. A reader who signed in with Google goes back
/// where the sign in page would have sent them instead.
const LANDING: &str = "/admin/";

const PENDING_COOKIE: &str = "google-sign-in";

/// How long a reader has at Google before the way back stops being taken.
pub const PENDING_SECONDS: i64 = 10 * 60;

// How long the browser is told to keep the cookie: an hour, well past the time a reader is
// allowed, so that a reader who took too long comes back with it and is told apart from a way back
// with no cookie, which is logged as information and not as a warning (google.feature). No longer,
// since it holds part of a sign in under way. The time the reader is allowed is judged by when they
// were sent, which the cookie holds and the site signed, and not by how long the browser kept it.
const KEPT_SECONDS: i64 = 60 * 60;

// What the refusal of a way back is coded as, whatever its reason.
const NOT_SENT_FROM_HERE: &str = "Google.NotSentFromHere";

// What Google being unreachable is refused with by whatever asks it, and what the reader is then
// brought back to be told.
const UNREACHABLE: &str = "Google.Unreachable";

// What the refusals of signing in with Google begin with, each of which a reader is brought back
// to be told.
const SIGNING_IN_REFUSED: &str = "SignInWithGoogle.";

/// Who Google says the reader is.
///
/// Its `Debug` writes out the Google account and whether the address is shown to be the reader's,
/// and leaves out the email address and the name, which are the reader's own.
#[derive(Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    /// The Google account, as Google names it, which is the same whatever the reader changes.
    pub subject: String,
    /// The email address Google has for the reader.
    pub email_address: String,
    /// Whether Google has shown the email address to be the reader's.
    pub email_address_verified: bool,
    /// What Google says the reader is called, where it says.
    pub name: Option<String>,
}

impl fmt::Debug for GoogleIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoogleIdentity")
            .field("subject", &self.subject)
            .field("email_address_verified", &self.email_address_verified)
            .finish_non_exhaustive()
    }
}

/// What a reader is sent to Google with.
///
/// Its `Debug` writes out where Google is to send them back to, and leaves out the state, the nonce
/// and the challenge, which are what tells the way back from a forgery.
#[derive(Clone, Copy)]
pub struct Asking<'a> {
    /// Where Google is to send the reader back to.
    pub redirect_uri: &'a str,
    /// What the way back has to carry to be taken as the one this reader was sent on.
    pub state: &'a str,
    /// What the token Google answers with has to carry, so that it is this reader's.
    pub nonce: &'a str,
    /// The challenge made of the verifier the site keeps (PKCE).
    pub code_challenge: &'a str,
}

impl fmt::Debug for Asking<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Asking")
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}

/// What a reader came back from Google with, and what the site sent them with.
///
/// Its `Debug` writes out where Google sent them back to, and leaves out the code, the verifier and
/// the nonce, which would let whoever read them sign in as the reader.
#[derive(Clone, Copy)]
pub struct Returned<'a> {
    /// What Google sent the reader back with, which is exchanged for who they are.
    pub code: &'a str,
    /// The verifier the challenge was made of (PKCE).
    pub code_verifier: &'a str,
    /// Where Google sent the reader back to, which the exchange has to name again.
    pub redirect_uri: &'a str,
    /// What the token Google answers with has to carry.
    pub nonce: &'a str,
}

impl fmt::Debug for Returned<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Returned")
            .field("redirect_uri", &self.redirect_uri)
            .finish_non_exhaustive()
    }
}

/// What the way in by Google wants of Google.
#[async_trait]
pub trait GoogleSignIn: Send + Sync + 'static {
    /// Where to send a reader to ask Google who they are.
    ///
    /// # Errors
    ///
    /// The site's own settings naming nowhere to send them.
    fn where_to_send(&self, asking: Asking<'_>) -> Result<String, Failure>;

    /// Who came back with the code.
    ///
    /// # Errors
    ///
    /// A refusal coded `Google.Unreachable` when Google could not be asked, and anything else when
    /// what it answered was not to be believed.
    async fn who_came_back(&self, returned: Returned<'_>) -> Result<GoogleIdentity, Failure>;
}

/// What the way in by Google is done with.
///
/// Its `Debug` writes out its name alone, since what it holds are the ports it asks and the
/// mediator.
pub struct GoogleRoutes {
    /// Google, as the way in asks it.
    pub google: Arc<dyn GoogleSignIn>,
    /// Where a session is started once the reader is signed in.
    pub sessions: Arc<dyn Sessions>,
    /// Where the starting is done in a transaction of its own.
    pub transactions: Arc<dyn Transactions>,
    /// The site's secret for its cookies, which the cookie for the way back is signed with.
    pub cookie_secret: String,
}

impl fmt::Debug for GoogleRoutes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GoogleRoutes")
            .finish_non_exhaustive()
    }
}

// What the cookie for the way back holds.
struct Pending {
    state: String,
    nonce: String,
    code_verifier: String,
    sent_from: SentFrom,
    // Where the reader goes once signed in, already judged safe to go to.
    go_back: String,
    // When the reader was sent, in milliseconds, which the way back is judged by.
    sent_at: i64,
}

impl Pending {
    fn written(&self) -> String {
        json!({
            "state": self.state,
            "nonce": self.nonce,
            "codeVerifier": self.code_verifier,
            "sentFrom": self.sent_from.name(),
            "goBack": self.go_back,
            "sentAt": self.sent_at,
        })
        .to_string()
    }

    fn read(written: &[u8]) -> Option<Self> {
        let read: Value = serde_json::from_slice(written).ok()?;
        let text = |name: &str| read.get(name)?.as_str().map(str::to_owned);
        let sent_from = match read.get("sentFrom")?.as_str()? {
            "register" => SentFrom::Register,
            "sign-in" => SentFrom::SignIn,
            _ => return None,
        };
        Some(Self {
            state: text("state")?,
            nonce: text("nonce")?,
            code_verifier: text("codeVerifier")?,
            sent_from,
            go_back: text("goBack")?,
            sent_at: read.get("sentAt")?.as_i64()?,
        })
    }
}

// Why a way back is not taken, by code, for the log alone: the reader is told the same whichever
// it was, since a forger is owed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    CookieMissing,
    CookieNotOurs,
    TookTooLong,
    StateDiffers,
}

impl fmt::Display for Why {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for Why {}

impl Why {
    const fn code(self) -> &'static str {
        match self {
            Self::CookieMissing => "Google.CookieMissing",
            Self::CookieNotOurs => "Google.CookieNotOurs",
            Self::TookTooLong => "Google.TookTooLong",
            Self::StateDiffers => "Google.StateDiffers",
        }
    }
}

// Thirty-two bytes nobody could guess, written so that they can stand in an address, as the
// state, the nonce and the PKCE verifier each are.
fn a_secret() -> Result<String, Failure> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|failure| format!("No randomness to be had: {failure}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn challenge_of(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn mac(secret: &str, carried: &str) -> Hmac<Sha256> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes())
        .expect("an HMAC takes any key");
    mac.update(carried.as_bytes());
    mac
}

// What the cookie holds, and its signature, each written so that a cookie can carry it.
fn signed(secret: &str, pending: &Pending) -> String {
    let carried = URL_SAFE_NO_PAD.encode(pending.written());
    let signature = URL_SAFE_NO_PAD.encode(mac(secret, &carried).finalize().into_bytes());
    format!("{carried}.{signature}")
}

// Told apart because each asks something different of whoever reads the log: a cookie that never
// came back is the reader's browser or the address they came back to; one that is not the site's is
// somebody else's, or the site's secret having changed, or one the site did sign in a shape it no
// longer reads; and a reader who took too long needs nothing done at all.
fn pending_from(headers: &HeaderMap, secret: &str) -> Result<Pending, Why> {
    let kept = cookie_of(headers, PENDING_COOKIE).ok_or(Why::CookieMissing)?;
    let (carried, signature) = kept.rsplit_once('.').ok_or(Why::CookieNotOurs)?;
    let signature = URL_SAFE_NO_PAD
        .decode(signature)
        .map_err(|_| Why::CookieNotOurs)?;
    // Compared by the library, in a time that does not depend on how much of it is right.
    mac(secret, carried)
        .verify_slice(&signature)
        .map_err(|_| Why::CookieNotOurs)?;
    let written = URL_SAFE_NO_PAD
        .decode(carried)
        .map_err(|_| Why::CookieNotOurs)?;
    Pending::read(&written).ok_or(Why::CookieNotOurs)
}

// Kept by the browser only for the way to Google and back, and sent with Google sending the reader
// here, which is a navigation from another site: Lax, since Strict would leave it behind.
fn kept(value: &str) -> String {
    format!(
        "{PENDING_COOKIE}={value}; Max-Age={KEPT_SECONDS}; Path={GOOGLE_PATH}; HttpOnly; Secure; SameSite=Lax"
    )
}

// Taken away, with the path it was kept with and the date that has gone.
fn gone() -> HeaderValue {
    HeaderValue::from_static(
        "google-sign-in=; Max-Age=0; Path=/auth/google; Expires=Thu, 01 Jan 1970 00:00:00 GMT; HttpOnly; Secure; SameSite=Lax",
    )
}

// A way back that is not taken is answered as a request that could not be dealt with, and signs
// nobody in: there is nothing a reader can be told that would help, and nothing a forger should be
// told at all. The reason is in the log with the error and in nothing the reader is sent, which
// says the code alone. It is no more than a code: not the state or the code Google gave, which a
// log is kept too long and read by too many to hold.
fn not_sent_from_here(why: Why) -> Response {
    let refusal = WithStatus::new(
        StatusCode::BAD_REQUEST,
        "A way back from Google this site did not send the reader on.",
    )
    .coded(NOT_SENT_FROM_HERE)
    .because(why.code());
    // A way back with no cookie is what a program calling the address with a state and a code it
    // made up looks like, and the log had ten a day of them as its only warnings. The others need
    // a reader to have been sent to Google first, so they stay warnings (google.feature).
    let refusal = if why == Why::CookieMissing {
        refusal.logged_as_information()
    } else {
        refusal
    };
    Failed(Box::new(refusal)).into_response()
}

fn see_other(to: &str) -> Response {
    // Every address here is the site's own, made from paths and escaped parts, so one a header
    // cannot hold is a mistake of this module's, and the admin is only a guard against it.
    let to = HeaderValue::from_str(to).unwrap_or(HeaderValue::from_static(LANDING));
    (StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response()
}

// Back to the page that sent the reader. The sign in page is told again where the reader was going
// back to, so that signing in with a password from there still goes there.
fn back_to_where_sent(pending: &Pending, refused: Option<&str>) -> Response {
    let mut said = Vec::new();
    if let Some(refused) = refused {
        said.push(format!("refused={}", encoded_component(refused)));
    }
    let page = match pending.sent_from {
        SentFrom::SignIn => {
            said.push(format!("return={}", encoded_component(&pending.go_back)));
            SIGN_IN_PATH
        }
        SentFrom::Register => REGISTER_PATH,
    };
    if said.is_empty() {
        see_other(page)
    } else {
        see_other(&format!("{page}?{}", said.join("&")))
    }
}

// The website's own address, which Google is told to send the reader back to, and never one worked
// out from anything else the request says of itself. Development is the exception: it is reached
// on whatever port is free, over plain HTTP on the machine it runs on, so the host the reader asked
// by is the truth there, as it is on a machine nothing sits in front of.
fn redirect_uri_for(request: &Parts) -> String {
    let website = served_as_of(&request.extensions);
    let address = if website == Website::Development {
        let host = request
            .headers
            .get(HOST)
            .and_then(|host| host.to_str().ok())
            .unwrap_or(Website::Development.host());
        format!("http://{host}")
    } else {
        website.address()
    };
    format!("{address}{CALLBACK_PATH}")
}

/// The router given, with the way to Google and the way back on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_google_routes(
    router: Router<Arc<Mediator>>,
    google: Arc<GoogleRoutes>,
) -> Router<Arc<Mediator>> {
    let sending = Arc::clone(&google);
    router
        .route(
            GOOGLE_PATH,
            get(
                move |requested_at: RequestedAt, request: Request| async move {
                    send_to_google(&sending, requested_at, &request.into_parts().0)
                },
            ),
        )
        .route(
            CALLBACK_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      request: Request| async move {
                    came_back(&google, &mediator, requested_at, &request.into_parts().0).await
                },
            ),
        )
}

fn send_to_google(
    routes: &GoogleRoutes,
    requested_at: RequestedAt,
    request: &Parts,
) -> Result<Response, Failed> {
    let address = &request.uri;
    // A way to Google that names no page, or one that is neither, is the register page's, which
    // offered it before the sign in page did and still sends it so.
    let sent_from = given_once(address, "from")
        .and_then(|from| from.parse().ok())
        .unwrap_or(SentFrom::Register);
    // Registering is agreeing to the terms of use for those who write, by Google as by email
    // address (register.rs). A reader sent from the register page without the box ticked is
    // brought back to tick it, before Google is asked anything.
    if sent_from == SentFrom::Register && !given_at_all(address, TERMS_OF_USE_FIELD) {
        return Ok(see_other(&format!(
            "{REGISTER_PATH}?refused={}",
            encoded_component(NOT_AGREED)
        )));
    }
    let pending = Pending {
        state: a_secret()?,
        nonce: a_secret()?,
        code_verifier: a_secret()?,
        sent_from,
        // Judged by the sign in page's own rule, so that which page is gone back to does not
        // depend on which way the reader came in.
        go_back: match sent_from {
            SentFrom::SignIn => go_back_to(given_once(address, "return").as_deref()),
            SentFrom::Register => LANDING.to_owned(),
        },
        // The server's clock as the request was stamped, which is also what the way back is
        // judged by, so that the two agree on what time it is.
        sent_at: requested_at.moment().to_millis(),
    };
    let to = routes.google.where_to_send(Asking {
        redirect_uri: &redirect_uri_for(request),
        state: &pending.state,
        nonce: &pending.nonce,
        code_challenge: &challenge_of(&pending.code_verifier),
    })?;
    let cookie = HeaderValue::from_str(&kept(&signed(&routes.cookie_secret, &pending)))
        .map_err(|failure| Failed(Box::new(failure)))?;
    let to = HeaderValue::from_str(&to).map_err(|failure| Failed(Box::new(failure)))?;
    Ok((
        StatusCode::SEE_OTHER,
        [(LOCATION, to), (SET_COOKIE, cookie)],
    )
        .into_response())
}

async fn came_back(
    routes: &GoogleRoutes,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: &Parts,
) -> Response {
    let pending = match pending_from(&request.headers, &routes.cookie_secret) {
        Ok(pending) => pending,
        Err(why) => return not_sent_from_here(why),
    };
    let address = &request.uri;
    // The state before the time: a way back carrying another state is somebody else's whether or
    // not the cookie has gone stale, and saying only that the reader was slow would hide it. It
    // does not take the cookie away, since it must not wipe the sign in the reader has under way.
    if given_once(address, "state").as_deref() != Some(pending.state.as_str()) {
        return not_sent_from_here(Why::StateDiffers);
    }
    let at = requested_at.moment();
    if at.to_millis() - pending.sent_at > PENDING_SECONDS * 1000 {
        // Taken away, as one that is taken is, since nothing can be done with it now.
        let mut refused = not_sent_from_here(Why::TookTooLong);
        refused.headers_mut().append(SET_COOKIE, gone());
        return refused;
    }
    // Used up once it has been taken, so that the same way back followed again finds nothing to be
    // taken with. Whatever came of it, a failure of the site's own included, since a way back that
    // failed once is not one to be tried again.
    let mut answer = signed_in_or_back(routes, mediator, request, &pending, at)
        .await
        .unwrap_or_else(IntoResponse::into_response);
    answer.headers_mut().append(SET_COOKIE, gone());
    answer
}

async fn signed_in_or_back(
    routes: &GoogleRoutes,
    mediator: &Mediator,
    request: &Parts,
    pending: &Pending,
    at: ReadOnlyDate,
) -> Result<Response, Failed> {
    let address = &request.uri;
    let code = given_once(address, "code").filter(|code| !code.is_empty());
    // The reader said no to Google, or Google said no to them. Either way they chose not to come
    // in by Google, and are brought back to the page they came from to come in the other way;
    // there is nothing to tell them they do not know.
    let Some(code) = code.filter(|_| !given_at_all(address, "error")) else {
        return Ok(back_to_where_sent(pending, None));
    };

    let identity = match routes
        .google
        .who_came_back(Returned {
            code: &code,
            code_verifier: &pending.code_verifier,
            redirect_uri: &redirect_uri_for(request),
            nonce: &pending.nonce,
        })
        .await
    {
        Ok(identity) => identity,
        Err(failure) => {
            if refusal_code(&failure) != Some(UNREACHABLE) {
                return Err(Failed(failure));
            }
            tracing::warn!(err.message = %failure, "Google could not be reached");
            return Ok(back_to_where_sent(pending, Some(UNREACHABLE)));
        }
    };

    let account = match mediator
        .send(SignInWithGoogle::new(
            identity.subject,
            identity.email_address,
            identity.email_address_verified,
            identity.name,
            at,
        ))
        .await
    {
        Ok(account) => account,
        Err(failure) => {
            return match refusal_code(&failure) {
                Some(code) if code.starts_with(SIGNING_IN_REFUSED) => {
                    Ok(back_to_where_sent(pending, Some(code)))
                }
                _ => Err(Failed(failure)),
            };
        }
    };

    let sessions = &routes.sessions;
    let headers = &request.headers;
    let mut cookie = None;
    routes
        .transactions
        .in_transaction(Box::pin(async {
            cookie = Some(start_session(sessions.as_ref(), headers, &account, at).await?);
            Ok(())
        }))
        .await?;
    let cookie = HeaderValue::from_str(&cookie.unwrap_or_default())
        .map_err(|failure| Failed(Box::new(failure)))?;
    let mut answer = see_other(&pending.go_back);
    answer.headers_mut().append(SET_COOKIE, cookie);
    Ok(answer)
}

fn refusal_code(failure: &Failure) -> Option<&'static str> {
    failure.downcast_ref::<Refused>().map(Refused::code)
}
