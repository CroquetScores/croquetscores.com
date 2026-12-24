//! What a scenario asks of the site that no page lets it ask: accounts to be there, a reader to be
//! signed in, the time to be something. Spoken to the site's test control by address, with the
//! token the run made up, so that nothing of the site's code is loaded here.
use std::sync::Mutex;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::super::asking::http::client;
use super::site::site;

/// The moment what a scenario sets up is said to have been done, so that what a page says of how
/// long ago it was is the same whenever the scenario is run: the moment the scenario has the clock
/// read, and until it says, a usual one.
const USUAL_MOMENT: &str = "2026-10-03T10:00:00Z";
static SET_UP_AT: Mutex<String> = Mutex::new(String::new());

fn set_up_at() -> String {
    let set = SET_UP_AT.lock().expect("the moment of setting up");
    if set.is_empty() {
        USUAL_MOMENT.to_owned()
    } else {
        set.clone()
    }
}

/// What is set up from here on is said to have been done at `moment`.
pub fn setting_up_at(moment: &str) {
    moment.clone_into(&mut SET_UP_AT.lock().expect("the moment of setting up"));
}

/// A second after what is set up is said to have been done. A comment edited at the very moment
/// it was written reads as never edited, since the site keeps only when it last changed, so an
/// edit the scenario sets up is made after the comment as an edit in life always is.
///
/// # Panics
///
/// Where the moment of setting up is not one written as RFC 3339 says.
pub fn a_second_after_setting_up() -> String {
    let at = set_up_at();
    let moment: jiff::Timestamp = at.parse().expect("the moment of setting up");
    let later = moment + jiff::SignedDuration::from_secs(1);
    // As JavaScript's toISOString writes a moment: to the millisecond, in UTC.
    later.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// The next scenario sets up as if it were the usual moment again.
pub fn setting_up_at_the_usual_moment() {
    SET_UP_AT.lock().expect("the moment of setting up").clear();
}

/// What the control answered: its status and its body.
#[derive(Debug)]
pub struct Answer {
    /// Its HTTP status.
    pub status: u16,
    /// Its body, as text.
    pub body: String,
}

impl Answer {
    /// The body, read as JSON.
    ///
    /// # Panics
    ///
    /// Where the body is not JSON of the shape asked for.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> T {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|failure| panic!("The control answered {} ({failure})", self.body))
    }
}

/// The methods the control is called with.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// A POST, which every call of the control is.
    Post,
}

/// Calls the control at `path`, with `given` as its body where there is one. What is set up for a
/// tournament, a competition, a commentary or a player of the world rankings is said to be done
/// at the moment of setting up, unless `given` says when.
///
/// # Panics
///
/// Where the site cannot be reached.
pub async fn call(method: Method, path: &str, given: Option<Value>) -> Answer {
    let dated =
        regex::Regex::new(r"^/(tournaments|competitions|commentaries|world-ranking-players)")
            .expect("the pattern")
            .is_match(path);
    let body = match given {
        Some(Value::Object(given)) if dated => {
            let mut body = Map::new();
            body.insert("at".to_owned(), Value::String(set_up_at()));
            body.extend(given);
            Some(Value::Object(body))
        }
        other => other,
    };
    let running = site().await;
    let url = format!("{}/__test{path}", running.base_url);
    let mut request = match method {
        Method::Post => client().post(&url),
    }
    .header("x-test-control", &running.token);
    if let Some(body) = body {
        request = request
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The control at {path} did not answer: {failure}"));
    let status = answer.status().as_u16();
    let body = answer.text().await.unwrap_or_default();
    Answer { status, body }
}

/// Asks the control at `path`, with a GET, and answers what it said.
///
/// # Panics
///
/// Where the site cannot be reached.
pub async fn ask(path: &str) -> Answer {
    let running = site().await;
    let answer = client()
        .get(format!("{}/__test{path}", running.base_url))
        .header("x-test-control", &running.token)
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The control at {path} did not answer: {failure}"));
    let status = answer.status().as_u16();
    let body = answer.text().await.unwrap_or_default();
    Answer { status, body }
}

/// A value written into an address's query.
pub fn encoded(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

/// What an account a scenario says is there is like. Anything left out is usual.
#[derive(Clone, Debug, Default)]
pub struct AccountToMake {
    /// Its email address.
    pub email_address: String,
    /// What it is called, where not the usual name.
    pub name: Option<String>,
    /// Its password, where not the usual one.
    pub password: Option<String>,
    /// Whether its email address was confirmed. Confirmed, unless said not.
    pub confirmed: Option<bool>,
    /// Whether it has none, as an account made by signing in with Google has.
    pub no_password: Option<bool>,
    /// Whether it is one brought over by the import, its password kept the way the import kept it.
    pub imported: Option<bool>,
    /// The roles it is given, where it is given any.
    pub roles: Option<Vec<String>>,
}

/// Makes an account, as the site makes one.
///
/// # Panics
///
/// Where the site will not make it.
pub async fn make_account(account: &AccountToMake) {
    let mut body = Map::new();
    body.insert("emailAddress".to_owned(), json!(account.email_address));
    if let Some(name) = &account.name {
        body.insert("name".to_owned(), json!(name));
    }
    if let Some(password) = &account.password {
        body.insert("password".to_owned(), json!(password));
    }
    if let Some(confirmed) = account.confirmed {
        body.insert("confirmed".to_owned(), json!(confirmed));
    }
    if let Some(no_password) = account.no_password {
        body.insert("noPassword".to_owned(), json!(no_password));
    }
    if let Some(imported) = account.imported {
        body.insert("imported".to_owned(), json!(imported));
    }
    if let Some(roles) = &account.roles {
        body.insert("roles".to_owned(), json!(roles));
    }
    let answer = call(Method::Post, "/accounts", Some(Value::Object(body))).await;
    assert_eq!(
        answer.status, 201,
        "The site would not make the account: {} {}",
        answer.status, answer.body
    );
}

/// A session the account can be signed in with, to be held as the session cookie.
///
/// # Panics
///
/// Where the site has no session for the account.
pub async fn session_for(email_address: &str) -> String {
    #[derive(Deserialize)]
    struct Session {
        session: String,
    }
    let answer = call(
        Method::Post,
        "/sessions",
        Some(json!({ "emailAddress": email_address })),
    )
    .await;
    assert_eq!(
        answer.status, 201,
        "The site has no session for {email_address}: {} {}",
        answer.status, answer.body
    );
    answer.json::<Session>().session
}

/// Sets the time the site believes it is.
///
/// # Panics
///
/// Where the site will not set it.
pub async fn set_the_clock(moment: &str) {
    let answer = call(Method::Post, "/clock", Some(json!({ "now": moment }))).await;
    assert_eq!(
        answer.status, 204,
        "The site would not set the clock: {}.",
        answer.status
    );
}

/// An email the site has queued, as a scenario that follows its link reads it.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedEmail {
    /// The email address it is sent to.
    pub to: String,
    /// What kind of email it is, as the site names it.
    pub kind: String,
    /// The link it carries, where it carries one.
    pub link: Option<String>,
    /// Whether the site has given up sending it.
    pub given_up: bool,
    /// What fills the email in, by the name its words give it.
    pub fill: Option<std::collections::HashMap<String, String>>,
}

#[derive(Deserialize)]
struct Emails {
    emails: Vec<QueuedEmail>,
}

#[derive(Deserialize)]
struct Count {
    count: usize,
}

/// What the site has queued for `address`, oldest first.
pub async fn emails_for(address: &str) -> Vec<QueuedEmail> {
    ask(&format!("/emails?to={}", encoded(address)))
        .await
        .json::<Emails>()
        .emails
}

/// How many accounts the site has for `address`: none or one.
pub async fn accounts_for(address: &str) -> usize {
    ask(&format!(
        "/accounts/count?emailAddress={}",
        encoded(address)
    ))
    .await
    .json::<Count>()
    .count
}

/// What the site's reCAPTCHA is told.
#[derive(Clone, Debug, Default)]
pub struct RecaptchaSaid {
    /// How it is to judge whoever it is asked about.
    pub judgement: Option<String>,
    /// Whether it is to be down.
    pub down: Option<bool>,
}

/// Tells the site's reCAPTCHA how to judge, or that it is down.
///
/// # Panics
///
/// Where the site will not be told.
pub async fn tell_recaptcha(said: &RecaptchaSaid) {
    let mut body = Map::new();
    if let Some(judgement) = &said.judgement {
        body.insert("judgement".to_owned(), json!(judgement));
    }
    if let Some(down) = said.down {
        body.insert("down".to_owned(), json!(down));
    }
    let answer = call(Method::Post, "/recaptcha", Some(Value::Object(body))).await;
    assert_eq!(
        answer.status, 200,
        "The site would not be told: {}.",
        answer.status
    );
}

#[derive(Deserialize)]
struct Judged {
    tokens: Vec<String>,
    actions: Vec<String>,
}

/// The tokens the site's reCAPTCHA has been asked to judge.
pub async fn tokens_judged() -> Vec<String> {
    ask("/recaptcha/tokens").await.json::<Judged>().tokens
}

/// What each of those tokens was judged as having been asked for, in the same order.
pub async fn actions_judged() -> Vec<String> {
    ask("/recaptcha/tokens").await.json::<Judged>().actions
}

/// What the site keeps of an account: its id, its name, and whether its address is confirmed.
#[derive(Clone, Debug, Deserialize)]
pub struct AccountDetails {
    /// Its id.
    pub id: String,
    /// What it is called, where it is called anything.
    pub name: Option<String>,
    /// Whether its email address is confirmed.
    pub confirmed: bool,
}

/// What the site keeps of the account for `address`.
///
/// # Panics
///
/// Where there is no account for `address`.
pub async fn details_of_account(address: &str) -> AccountDetails {
    let answer = ask(&format!("/accounts/name?emailAddress={}", encoded(address))).await;
    assert_eq!(answer.status, 200, "There is no account for {address}.");
    answer.json()
}

/// The link in the newest email still to be sent to `address` (of `kind`, where given), which is
/// the one a reader would follow.
///
/// # Panics
///
/// Where no email carrying a link is queued for `address`.
pub async fn latest_link_to(address: &str, kind: Option<&str>) -> String {
    emails_for(address)
        .await
        .into_iter()
        .rfind(|email| !email.given_up && kind.is_none_or(|kind| email.kind == kind))
        .and_then(|email| email.link)
        .unwrap_or_else(|| panic!("No email carrying a link is queued for {address}."))
}

/// What time the site believes it is, as it writes it.
///
/// # Panics
///
/// Where the site will not say, or says what is not a moment.
pub async fn site_now() -> jiff::Timestamp {
    #[derive(Deserialize)]
    struct Now {
        now: String,
    }
    ask("/clock")
        .await
        .json::<Now>()
        .now
        .parse()
        .expect("the site's clock reads as a moment")
}

/// Says the site wrote `times` emails of `kind` to the account for `address`, `minutes_ago`.
///
/// # Panics
///
/// Where the site will not be told.
pub async fn say_emails_were_written(address: &str, kind: &str, times: u32, minutes_ago: u32) {
    let answer = call(
        Method::Post,
        "/emails/written",
        Some(json!({
            "emailAddress": address,
            "kind": kind,
            "times": times,
            "minutesAgo": minutes_ago,
        })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not be told: {}.",
        answer.status
    );
}

/// Says `times` askings for a way back in came from `ip_address`, `minutes_ago`.
///
/// # Panics
///
/// Where the site will not be told.
pub async fn say_ways_back_were_asked(ip_address: &str, times: u32, minutes_ago: u32) {
    let answer = call(
        Method::Post,
        "/askings",
        Some(json!({ "ipAddress": ip_address, "times": times, "minutesAgo": minutes_ago })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not be told: {}.",
        answer.status
    );
}

/// Asks for a way back in as the forgot password page does.
///
/// # Panics
///
/// Where the site will not send one.
pub async fn ask_for_a_way_back(address: &str) {
    let answer = call(
        Method::Post,
        "/accounts/way-back",
        Some(json!({ "emailAddress": address })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not send one: {}.",
        answer.status
    );
}

/// Whether a password is the account's, and whether it was kept an old way.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct PasswordCheck {
    /// Whether the password is the account's.
    pub matches: bool,
    /// Whether it was kept an old way, and is to be kept again the new way.
    pub remake: bool,
}

/// Whether `password` is the account's, and whether it was kept an old way.
pub async fn check_password_of(address: &str, password: &str) -> PasswordCheck {
    call(
        Method::Post,
        "/accounts/password",
        Some(json!({ "emailAddress": address, "password": password })),
    )
    .await
    .json()
}

/// How many sessions the site holds for the account for `address`.
pub async fn sessions_of(address: &str) -> usize {
    ask(&format!(
        "/accounts/sessions?emailAddress={}",
        encoded(address)
    ))
    .await
    .json::<Count>()
    .count
}

/// Asks the account for `address` to forget itself, as its page does: the link is emailed.
///
/// # Panics
///
/// Where the site will not ask.
pub async fn ask_to_forget(address: &str) {
    let answer = call(
        Method::Post,
        "/accounts/ask-to-forget",
        Some(json!({ "emailAddress": address })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not ask: {}.",
        answer.status
    );
}

/// How many sessions the site holds for the account with this id.
pub async fn sessions_of_id(account_id: &str) -> usize {
    ask(&format!(
        "/accounts/sessions?accountId={}",
        encoded(account_id)
    ))
    .await
    .json::<Count>()
    .count
}

/// Who failed to sign in: an account by its address, or a machine by its own.
#[derive(Clone, Copy, Debug)]
pub enum Who<'a> {
    /// An account, by its email address.
    EmailAddress(&'a str),
    /// A machine, by its IP address.
    IpAddress(&'a str),
}

/// Says `times` sign ins by `who` failed, `minutes_ago` by the site's clock.
///
/// # Panics
///
/// Where the site will not be told.
pub async fn say_failed_sign_ins_happened(who: Who<'_>, times: u32, minutes_ago: u32) {
    let mut body = json!({ "times": times, "minutesAgo": minutes_ago });
    match who {
        Who::EmailAddress(address) => body["emailAddress"] = json!(address),
        Who::IpAddress(address) => body["ipAddress"] = json!(address),
    }
    let answer = call(Method::Post, "/signins/failed", Some(body)).await;
    assert_eq!(
        answer.status, 200,
        "The site would not be told: {}.",
        answer.status
    );
}

/// How many sign ins as `address` the site has counted as failed.
pub async fn failed_sign_ins_as(address: &str) -> usize {
    ask(&format!(
        "/signins/failed?emailAddress={}",
        encoded(address)
    ))
    .await
    .json::<Count>()
    .count
}

/// The id of the account the session cookie `cookie` belongs to, if any.
pub async fn account_of_session(cookie: &str) -> Option<String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Account {
        account_id: Option<String>,
    }
    ask(&format!("/sessions/account?cookie={}", encoded(cookie)))
        .await
        .json::<Account>()
        .account_id
}

/// Gives the account a role, or takes it away.
///
/// # Panics
///
/// Where the site will not change the role.
pub async fn change_role(address: &str, role: &str, taken: bool) {
    let answer = call(
        Method::Post,
        "/accounts/role",
        Some(json!({ "emailAddress": address, "role": role, "taken": taken })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not change the role: {}.",
        answer.status
    );
}

/// Whether any row of what the site keeps of its sessions holds `cookie`.
pub async fn sessions_hold(cookie: &str) -> bool {
    #[derive(Deserialize)]
    struct Holds {
        holds: bool,
    }
    ask(&format!("/sessions/holds?cookie={}", encoded(cookie)))
        .await
        .json::<Holds>()
        .holds
}

/// Everything the site has queued, whoever it is for, oldest first.
pub async fn all_emails() -> Vec<QueuedEmail> {
    ask("/emails").await.json::<Emails>().emails
}
