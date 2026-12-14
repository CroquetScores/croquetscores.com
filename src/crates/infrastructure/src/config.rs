//! The settings the site is started with (`config.feature`), read once and handed out typed. A site
//! whose settings are unusable does not start, and is told every one at fault at once.
//!
//! The settings are named and read as the TypeScript site names and reads them, so that one
//! environment starts either. Only those `config.feature` holds are here, the ones no site starts
//! without, the proxies the site believes (the web tier's `trusted_proxy.feature`), whether search
//! engines are welcome (its `search_engines.feature`), whether Advantage Golf Croquet is offered
//! (its `advantage_golf_croquet.feature`) and how many pages an address may ask for in a minute
//! (its `page_rate_limit.feature`), reCAPTCHA's keys, which say what judges a reader (its
//! `test_control_reader_check.feature`), and the old site's salt for its passwords, which the test
//! control brings an account over from the old site with (its `test_control.feature`): any other
//! setting whose checking is specified where it is used, the mail server among them, comes with
//! the feature that holds it.
//!
//! What is read is handed in rather than taken from the environment here, so that the scenarios
//! say what a site is told without changing what this process is told.

use std::collections::HashMap;
use std::fmt;
use std::hash::BuildHasher;
use std::net::IpAddr;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Duration;

use croquetscores_application::server_log::Severity;
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::text::trim;
use percent_encoding::percent_decode_str;
use url::Url;

use crate::google_open_id_connect::{GoogleCredentials, GoogleEndpoints};
use crate::pool::DEFAULT_CONNECTION_LIMIT;
use crate::smtp_email_sender::SmtpSettings;
use crate::world_ranking_website::{DEFAULT_WAIT, world_ranking_address};

/// What the TypeScript site's specs name every database they make, so that a site can tell one
/// from a real one by its name alone. It is their prefix and not the one the Rust port's own
/// scenarios name theirs by, because the specs that start a site and use its test control are the
/// ones that know the site only by its address, which are held to either site.
pub const SCRATCH_DATABASE_PREFIX: &str = "zzz_delete_me_spec_";

/// Where the world rankings keep each sport's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRankingAddresses {
    /// Association Croquet's.
    pub association_croquet: String,
    /// Golf Croquet's.
    pub golf_croquet: String,
}

/// reCAPTCHA's two keys: the one a page asks Google's script for with, which anybody may see, and
/// the one the site asks Google with, which nobody may.
#[derive(Clone, PartialEq, Eq)]
pub struct RecaptchaKeys {
    /// What a page shows.
    pub site_key: String,
    /// What the site sends with a token.
    pub secret_key: String,
}

impl std::fmt::Debug for RecaptchaKeys {
    // The secret key is left out, so that it is in no log.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RecaptchaKeys")
            .field("site_key", &self.site_key)
            .finish_non_exhaustive()
    }
}

/// The settings a site was started with. Written out for debugging without its secrets: the
/// database's address, which holds its password, and so the address of the website's database
/// for the backup, the keys, the salt, the test control's token and the mail server's password.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    /// The site's database.
    pub database_url: String,
    /// How many connections the site may hold to its database at once. What is enough depends on
    /// how many the database accepts, which only whoever set the site up knows.
    pub database_connection_limit: u32,
    /// The least time between two emails to the administrator saying the database cannot be
    /// reached (`database_outage.rs`), in minutes. Counted in the running site's memory, since the
    /// database is what cannot be reached.
    pub database_unreachable_email_interval_minutes: NonZeroU32,
    /// What the session's cookie is signed with.
    pub session_cookie_secret: String,
    /// What the links the site emails are signed with.
    pub token_signing_key: String,
    /// The site's key, which each account's own key is encrypted with.
    pub account_encryption_key: String,
    /// The key an email address is hashed with to find its account. Never changed: the hash it
    /// made is kept in the event that registered each account, which is never rewritten.
    pub account_email_address_hash_key: String,
    /// The administrator: who the site's emails are sent from, and who is told when a service the
    /// site needs cannot be reached, or a backup has run.
    pub administrator_email_address: String,
    /// The name the site's emails are signed off with.
    pub administrator_email_from_name: String,
    /// The people who hold the site's passwords, whom the page for taking the site over writes
    /// to. Empty on a machine that names nobody.
    pub emergency_contact_email_addresses: Vec<String>,
    /// The least severe line the site writes to its log.
    pub log_level: Severity,
    /// The port the site listens on.
    pub port: u16,
    /// Where the switch for database access is kept (`file_database_access.rs`), as it was written:
    /// one named from where it is is found from the root of the site's folder, by the site.
    pub database_access_file: PathBuf,
    /// What a call to the test control must carry, where the site has one.
    pub test_control_token: Option<String>,
    /// The version the specs say the site is, where it has the test control: a number, or none.
    /// Left out, it is what the build wrote down.
    pub test_site_version: Option<Option<u64>>,
    /// Where the pages of the help that are searched are read from, where the site has the test
    /// control, in place of the help the build wrote.
    pub test_help_search_directory: Option<PathBuf>,
    /// Where the pages of the help are read from, where the site has the test control, in place
    /// of the help the build wrote.
    pub test_help_directory: Option<PathBuf>,
    /// Where the emails the site sends are written, where the site has the test control, in place
    /// of the folder it writes them in.
    pub test_email_folder: Option<PathBuf>,
    /// What a caller with no key may ask of the apps' API in a day, where the site has the test
    /// control. Left out, it is the usual allowance.
    pub test_requests_a_day_with_no_key: Option<u64>,
    /// What forwards requests to the site, if anything: the proxies whose word for where a request
    /// came from is believed, each an address or a range, as it was written. Empty on a machine
    /// nothing sits in front of, which is development.
    pub trusted_proxies: Vec<String>,
    /// Whether this deployment lets search engines index the site. False unless the setting says
    /// so, since a deployment that forgets it is merely hard to find, which is noticed, where the
    /// other way round a site being tried by a few people is found, which is noticed by nobody
    /// (the web tier's `search_engines.feature`). It is the server's and not any one website's:
    /// a try website and development keep search engines away whatever this says, and so does an
    /// address that is none of the websites (`specs/web/common/search-engines`).
    pub search_engines_welcome: bool,
    /// Whether croquetscores.com offers Advantage Golf Croquet. False unless the setting says so,
    /// since it is a major change to how a competition is scored and ranked, and is first tried
    /// where anything entered may be removed. A try website and development offer it whatever
    /// this says, and Gateball Scores never does (the web tier's `advantage_golf_croquet.feature`).
    pub advantage_golf_croquet: bool,
    /// How many pages one address may ask for in a minute before it is refused, unless its reader
    /// is signed in: 120 unless told, two a second, which is quicker than anybody reads and
    /// slower than a program that is scanning (the web tier's `page_rate_limit.feature`).
    pub page_requests_a_minute: u32,
    /// Where the world rankings keep each sport's list: their own site unless told.
    pub world_ranking_addresses: WorldRankingAddresses,
    /// How long a list is waited for.
    pub world_ranking_wait: Duration,
    /// Where Google answers: its own, and another's only for a site that has the test control,
    /// which the specs stand in Google's place for. A deployment cannot point sign-in somewhere
    /// else.
    pub google_endpoints: GoogleEndpoints,
    /// What Google knows the site by, where the site has both its name and its secret. A site
    /// without them has nothing to send a reader to Google with, and offers no way in by Google
    /// (the TypeScript site's `google.feature`).
    pub google: Option<GoogleCredentials>,
    /// reCAPTCHA's keys, where the site has both. A site without them has nothing to judge a reader
    /// with, and takes every reader for a person, which is what development has; a deployment
    /// without them has a form for registering that anybody's program can fill in.
    pub recaptcha: Option<RecaptchaKeys>,
    /// The salt the old site added to every password before hashing it, a secret like the keys
    /// above. None until whoever runs the site sets it, and the site runs without it: only
    /// checking a password against a hash brought over from the old site needs it, and without it
    /// those match nothing and none can be brought over.
    pub old_site_password_salt: Option<String>,
    /// The mail server the site's email leaves by, where all four of its settings are set. A site
    /// without one writes its email to files, which is what development has
    /// (`smtp_email_sender.feature`).
    pub smtp: Option<SmtpSettings>,
    /// The website's database as the backup reads it, which may be as a user that can only read
    /// (`backup_cli.feature`). The site does not use it.
    pub website_database_url: Option<String>,
    /// The folder the backups are kept in (`backup_cli.feature`).
    pub database_backup_folder: Option<String>,
    /// Where `pg_dump` is, and so `pg_restore` beside it, where it is not the computer's own
    /// (`pg_dump.feature`).
    pub pg_dump_path: Option<String>,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Config")
            .field("database_connection_limit", &self.database_connection_limit)
            .field(
                "database_unreachable_email_interval_minutes",
                &self.database_unreachable_email_interval_minutes,
            )
            .field(
                "administrator_email_address",
                &self.administrator_email_address,
            )
            .field(
                "administrator_email_from_name",
                &self.administrator_email_from_name,
            )
            .field(
                "emergency_contact_email_addresses",
                &self.emergency_contact_email_addresses,
            )
            .field("log_level", &self.log_level)
            .field("port", &self.port)
            .field("database_access_file", &self.database_access_file)
            .field("test_site_version", &self.test_site_version)
            .field(
                "test_help_search_directory",
                &self.test_help_search_directory,
            )
            .field("test_help_directory", &self.test_help_directory)
            .field("test_email_folder", &self.test_email_folder)
            .field(
                "test_requests_a_day_with_no_key",
                &self.test_requests_a_day_with_no_key,
            )
            .field("trusted_proxies", &self.trusted_proxies)
            .field("search_engines_welcome", &self.search_engines_welcome)
            .field("advantage_golf_croquet", &self.advantage_golf_croquet)
            .field("page_requests_a_minute", &self.page_requests_a_minute)
            .field("world_ranking_addresses", &self.world_ranking_addresses)
            .field("world_ranking_wait", &self.world_ranking_wait)
            .field("google_endpoints", &self.google_endpoints)
            .field("google", &self.google)
            .field("smtp", &self.smtp)
            .field("database_backup_folder", &self.database_backup_folder)
            .field("pg_dump_path", &self.pg_dump_path)
            .field("recaptcha", &self.recaptcha)
            .finish_non_exhaustive()
    }
}

/// Why a site did not start: every setting at fault, each in a sentence that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    problems: Vec<String>,
}

impl ConfigError {
    /// Each thing wrong, in a sentence that names its setting.
    #[must_use]
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Configuration is unusable. {} Run \"npm run dev:setup\" for a development .env, or set these in the environment.",
            self.problems.join(" ")
        )
    }
}

impl std::error::Error for ConfigError {}

// What a setting says, trimmed, and nothing where it is blank or not there: a blank value is what
// .env holds for a key nobody has filled in, so it means absent.
fn said<'a, S: BuildHasher>(
    settings: &'a HashMap<String, String, S>,
    key: &str,
) -> Option<&'a str> {
    settings
        .get(key)
        .map(|written| trim(written))
        .filter(|written| !written.is_empty())
}

// What was written, in quotation marks, for a sentence that says what was wrong with it.
fn quoted(written: &str) -> String {
    serde_json::Value::from(written).to_string()
}

// A whole number as it is written, in digits and nothing else: a sign, a point, an exponent or a
// base would each be read by something as a number that was not the one written. One too large
// to be counted in is no number here, where the TypeScript site would round it.
fn whole_number(written: &str) -> Option<u64> {
    if written.is_empty() || !written.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    written.parse().ok()
}

// Whether every percent sign in `written` begins an escape, which is two digits of sixteen. One
// that does not is an address nothing could have written on purpose, and the TypeScript site
// refuses it too.
fn is_escaped_whole(written: &str) -> bool {
    let bytes = written.as_bytes();
    bytes.iter().enumerate().all(|(at, byte)| {
        *byte != b'%'
            || bytes
                .get(at + 1..at + 3)
                .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
    })
}

/// Whether `database_url` names a database the specs made.
///
/// The name is the one after the address's first slash, and an address with none names no
/// database. The Rust driver also takes a database named by `dbname` among an address's settings,
/// and connects to that one whatever the path says, so one named there has to be the specs' own
/// as well: the name checked is otherwise not the name connected to.
#[must_use]
pub fn is_scratch_database(database_url: &str) -> bool {
    let Ok(url) = Url::parse(database_url) else {
        return false;
    };
    let name = url.path().get(1..).unwrap_or_default();
    is_escaped_whole(name)
        && percent_decode_str(name)
            .decode_utf8()
            .is_ok_and(|name| name.starts_with(SCRATCH_DATABASE_PREFIX))
        && url
            .query_pairs()
            .filter(|(setting, _)| setting == "dbname")
            .all(|(_, name)| name.starts_with(SCRATCH_DATABASE_PREFIX))
}

// The addresses in EMERGENCY_CONTACT_EMAIL_ADDRESSES, separated by commas. One that is not an
// address stops the site starting: a mistyped one would be an emergency asked of nobody, and nobody
// would know until it was needed.
fn read_emergency_contacts<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Vec<String> {
    let key = "EMERGENCY_CONTACT_EMAIL_ADDRESSES";
    let mut contacts: Vec<EmailAddress> = Vec::new();
    for typed in settings.get(key).map_or("", String::as_str).split(',') {
        if trim(typed).is_empty() {
            continue;
        }
        let Ok(address) = EmailAddress::new(typed) else {
            problems.push(format!("{key} has something that is not an email address."));
            return Vec::new();
        };
        // Named twice is asked once: the same person would be emailed twice. Twice is as the
        // domain says two addresses are one, whatever their capitals and however their accents
        // were typed.
        if !contacts.contains(&address) {
            contacts.push(address);
        }
    }
    contacts
        .iter()
        .map(|address| address.as_str().to_owned())
        .collect()
}

// An address, or a range written as an address and how many of its leading bits are fixed:
// 10.0.0.0/8, 2001:db8::/32. The names some libraries take for well-known ranges, loopback and
// linklocal, are not accepted, because a deployment's proxy has an address and a name would only
// ever be a way of trusting more than was meant.
//
// A range has to fix at least one bit. /0 is every address there is, which is the answer this
// setting exists to make impossible: it would believe a forwarded address from whatever could
// reach the site, and so from everybody.
//
// An IPv6 address that names the interface it is reached by, after a percent sign, is no address
// here, where the TypeScript site takes one: a proxy is named by where it is, and the forwarded
// addresses it is looked for among never say an interface.
fn is_address_or_range(named: &str) -> bool {
    let mut parts = named.split('/');
    let (Some(address), bits, None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let Ok(address) = address.parse::<IpAddr>() else {
        return false;
    };
    let Some(bits) = bits else {
        return true;
    };
    let most = if address.is_ipv4() { 32 } else { 128 };
    // No more than three digits, as the TypeScript site reads it, so that what one site refuses
    // the other does.
    bits.len() <= 3 && whole_number(bits).is_some_and(|bits| (1..=most).contains(&bits))
}

// Blank is a site with nothing in front of it, which believes nobody. Anything else has to name
// proxies: a misspelling left to mean nothing would leave a deployment counting every reader as
// its proxy, and the first anybody would know of it is readers told to try again later for
// something none of them had done.
fn read_trusted_proxies<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Vec<String> {
    let key = "TRUSTED_PROXY";
    let Some(written) = said(settings, key) else {
        return Vec::new();
    };
    let named: Vec<&str> = written
        .split(',')
        .map(trim)
        .filter(|one| !one.is_empty())
        .collect();
    if named.is_empty() {
        problems.push(format!("{key} names no proxy."));
        return Vec::new();
    }
    let wrong: Vec<String> = named
        .iter()
        .filter(|one| !is_address_or_range(one))
        .map(|one| quoted(one))
        .collect();
    if !wrong.is_empty() {
        problems.push(format!(
            "{key} must be IP addresses or ranges such as \"10.0.0.0/8\", separated by commas, not {}.",
            wrong.join(", ")
        ));
    }
    named.into_iter().map(str::to_owned).collect()
}

// Both or neither, as the TypeScript site reads them: a site key with no secret cannot judge
// anybody, and a secret with no site key has nothing to judge. One without the other is read as
// neither rather than refused, as it is there.
// Both or neither, as reCAPTCHA's keys are: a name with no secret cannot exchange a code, and a
// secret with no name has nobody to be. A blank setting is what .env holds for a key nobody has
// filled in, so it means none.
fn read_google_credentials<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
) -> Option<GoogleCredentials> {
    Some(GoogleCredentials {
        client_id: said(settings, "GOOGLE_CLIENT_ID")?.to_owned(),
        client_secret: said(settings, "GOOGLE_CLIENT_SECRET")?.to_owned(),
    })
}

// All four or none. Set in part, the site would quietly write its email to files on a machine
// meant to send it, and nobody would be told, so a mail server set in part stops the site
// starting instead. The password is read as it is written, since a password may end in a space;
// a blank one is still none, as every blank setting is.
fn read_smtp<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<SmtpSettings> {
    const KEYS: [&str; 4] = ["SMTP_HOST", "SMTP_PORT", "SMTP_USER_NAME", "SMTP_PASSWORD"];
    let (given, missing): (Vec<&str>, Vec<&str>) = KEYS
        .into_iter()
        .partition(|key| said(settings, key).is_some());
    if given.is_empty() {
        return None;
    }
    if !missing.is_empty() {
        problems.push(format!(
            "{} must be set when {} {}, or none of them.",
            missing.join(", "),
            given.join(", "),
            if given.len() == 1 { "is" } else { "are" }
        ));
        return None;
    }
    let written = said(settings, "SMTP_PORT")?;
    let Some(port) = whole_number(written)
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port >= 1)
    else {
        problems.push(format!(
            "SMTP_PORT must be a whole number between 1 and 65535, not {}.",
            quoted(written)
        ));
        return None;
    };
    Some(SmtpSettings {
        host: said(settings, "SMTP_HOST")?.to_owned(),
        port,
        user_name: said(settings, "SMTP_USER_NAME")?.to_owned(),
        password: settings.get("SMTP_PASSWORD")?.clone(),
        certificate_authority: None,
    })
}

fn read_recaptcha_keys<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
) -> Option<RecaptchaKeys> {
    Some(RecaptchaKeys {
        site_key: said(settings, "RECAPTCHA_SITE_KEY")?.to_owned(),
        secret_key: said(settings, "RECAPTCHA_SECRET_KEY")?.to_owned(),
    })
}

// Yes or no and nothing else, however it is capitalised, because a misspelling left to mean one of
// them would have to mean the one that lets the site be found, or else a site that was meant to be
// would never be.
fn read_search_engines_welcome<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> bool {
    let key = "SEARCH_ENGINES_WELCOME";
    let Some(written) = said(settings, key) else {
        return false;
    };
    match written.to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => {
            problems.push(format!(
                "{key} must be true or false, not {}.",
                quoted(written)
            ));
            false
        }
    }
}

// Yes or no and nothing else, however it is capitalised: a misspelling left to mean one of them
// would have to mean the one that offers a major change before it was meant to be, or else one
// that was meant to be offered would quietly never be.
fn read_advantage_golf_croquet<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> bool {
    let key = "ADVANTAGE_GOLF_CROQUET";
    let Some(written) = said(settings, key) else {
        return false;
    };
    match written.to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        _ => {
            problems.push(format!(
                "{key} must be true or false, not {}.",
                quoted(written)
            ));
            false
        }
    }
}

fn is_web_address(written: &str) -> bool {
    Url::parse(written).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

// Two a second unless told, which is quicker than anybody reads and slower than a program that is
// scanning.
const DEFAULT_PAGE_REQUESTS_A_MINUTE: u32 = 120;

// A whole number of pages, one or more, and nothing else: nought would turn every reader who is not
// signed in away, and anything that is not a whole number was meant as something else. More than
// four thousand million is refused with what is not a number, as the connection limit is, where
// the TypeScript site would take it, since an allowance so large is no allowance and whoever
// wrote it meant something else.
fn read_page_requests_a_minute<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u32 {
    let key = "PAGE_REQUESTS_A_MINUTE";
    let Some(written) = said(settings, key) else {
        return DEFAULT_PAGE_REQUESTS_A_MINUTE;
    };
    match whole_number(written).and_then(|allowance| u32::try_from(allowance).ok()) {
        Some(allowance) if allowance >= 1 => allowance,
        _ => {
            problems.push(format!(
                "{key} must be a whole number of pages, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_PAGE_REQUESTS_A_MINUTE
        }
    }
}

// Where the lists are, which a deployment is told only where it must not ask the rankings' own
// site (the scenarios stand another in its place): both or neither.
fn read_world_ranking_addresses<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> WorldRankingAddresses {
    const ASSOCIATION_CROQUET: &str = "WORLD_RANKING_AC_ADDRESS";
    const GOLF_CROQUET: &str = "WORLD_RANKING_GC_ADDRESS";
    let association_croquet = said(settings, ASSOCIATION_CROQUET);
    let golf_croquet = said(settings, GOLF_CROQUET);
    if association_croquet.is_none() && golf_croquet.is_none() {
        return WorldRankingAddresses {
            association_croquet: world_ranking_address(WorldRankingSport::AssociationCroquet)
                .to_owned(),
            golf_croquet: world_ranking_address(WorldRankingSport::GolfCroquet).to_owned(),
        };
    }
    // A list is fetched from it, so what is not an address stops the site starting and not the
    // import, long after, with nothing said about which setting it was.
    for (key, written) in [
        (ASSOCIATION_CROQUET, association_croquet),
        (GOLF_CROQUET, golf_croquet),
    ] {
        if let Some(written) = written.filter(|written| !is_web_address(written)) {
            problems.push(format!(
                "{key} must be a web address, not {}.",
                quoted(written)
            ));
        }
    }
    if association_croquet.is_none() {
        problems.push(format!(
            "{ASSOCIATION_CROQUET} is needed with {GOLF_CROQUET}."
        ));
    }
    if golf_croquet.is_none() {
        problems.push(format!(
            "{GOLF_CROQUET} is needed with {ASSOCIATION_CROQUET}."
        ));
    }
    WorldRankingAddresses {
        association_croquet: association_croquet.unwrap_or_default().to_owned(),
        golf_croquet: golf_croquet.unwrap_or_default().to_owned(),
    }
}

fn read_world_ranking_wait<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Duration {
    let key = "WORLD_RANKING_WAIT_MILLISECONDS";
    let Some(written) = said(settings, key) else {
        return DEFAULT_WAIT;
    };
    match whole_number(written) {
        Some(milliseconds) if milliseconds >= 1 => Duration::from_millis(milliseconds),
        _ => {
            problems.push(format!(
                "{key} must be a whole number of milliseconds, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_WAIT
        }
    }
}

// More than a pool can be told to hold is refused with what is not a number, since no database
// accepts so many and whoever wrote it meant something else.
fn read_database_connection_limit<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u32 {
    let key = "DATABASE_CONNECTION_LIMIT";
    let Some(written) = said(settings, key) else {
        return DEFAULT_CONNECTION_LIMIT;
    };
    match whole_number(written).and_then(|limit| u32::try_from(limit).ok()) {
        Some(limit) if limit >= 1 => limit,
        _ => {
            problems.push(format!(
                "{key} must be a whole number of connections, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_CONNECTION_LIMIT
        }
    }
}

/// The port a site listens on where nobody has said another, as the TypeScript site's is.
pub const DEFAULT_PORT: u16 = 3000;

// A port there is one of, or nothing said. Blank is nothing said, as it is for every setting here,
// and not port 0, which would have the machine choose one and leave a site that looks well and
// that nobody can find.
fn read_port<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u16 {
    let key = "PORT";
    let Some(written) = said(settings, key) else {
        return DEFAULT_PORT;
    };
    match whole_number(written).and_then(|port| u16::try_from(port).ok()) {
        Some(port) if port >= 1 => port,
        _ => {
            problems.push(format!(
                "{key} must be a whole number between 1 and 65535, not {}.",
                quoted(written)
            ));
            DEFAULT_PORT
        }
    }
}

/// Where the switch for database access is kept where nobody has said, as the TypeScript site
/// keeps it, so that either site's script throws the switch either site reads.
pub const DEFAULT_DATABASE_ACCESS_FILE: &str = ".database-access";

/// How long the site waits between emails saying the database cannot be reached, where nobody has
/// said otherwise: long enough that an outage of an afternoon is a handful of emails, and short
/// enough that one which begins again soon after it ended is told of.
pub const DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES: NonZeroU32 =
    NonZeroU32::new(30).expect("thirty is more than none");

// A whole number of minutes, one or more, and refused otherwise: a fraction, a unit after it or a
// word would be read by somebody as something, and the site would wait for what nobody meant.
fn read_database_unreachable_email_interval<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> NonZeroU32 {
    let key = "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES";
    let Some(written) = said(settings, key) else {
        return DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES;
    };
    let Some(minutes) = whole_number(written)
        .and_then(|minutes| u32::try_from(minutes).ok())
        .and_then(NonZeroU32::new)
    else {
        problems.push(format!(
            "{key} must be a whole number of minutes, one or more, not {}.",
            quoted(written)
        ));
        return DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES;
    };
    minutes
}

// Warnings and what is worse unless told, since the log is read for what went wrong and a line for
// every request buried it. Capitals are let through, since a level is written either way, and
// anything that is not one is refused and not read as the nearest, because a site left logging
// nothing for a misspelling would be silent about what went wrong.
fn read_log_level<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Severity {
    const LEVELS: [Severity; 6] = [
        Severity::Trace,
        Severity::Debug,
        Severity::Info,
        Severity::Warn,
        Severity::Error,
        Severity::Fatal,
    ];
    let key = "LOG_LEVEL";
    let Some(written) = said(settings, key) else {
        return Severity::Warn;
    };
    let lowered = written.to_lowercase();
    LEVELS
        .into_iter()
        .find(|level| level.name().to_lowercase() == lowered)
        .unwrap_or_else(|| {
            let levels: Vec<String> = LEVELS
                .iter()
                .map(|level| level.name().to_lowercase())
                .collect();
            problems.push(format!(
                "{key} must be one of {}, not {}.",
                levels.join(", "),
                quoted(written)
            ));
            Severity::Warn
        })
}

// What the specs say the version is: a whole number, "none", or nothing said. Anything else stops
// the site starting, as every other setting not understood does, since a number that is not one
// would be passed on as the version.
#[expect(
    clippy::option_option,
    reason = "nothing said and \"none\" said are told apart, and the site reads the version \
              as one that may be none, put in place of the built one"
)]
fn read_test_site_version<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<Option<u64>> {
    let key = "TEST_SITE_VERSION";
    let written = said(settings, key)?;
    if written == "none" {
        return Some(None);
    }
    let version = whole_number(written);
    if version.is_none() {
        problems.push(format!(
            "{key} must be a whole number or \"none\", not {}.",
            quoted(written)
        ));
    }
    version.map(Some)
}

// A whole number of requests above none, or nothing said.
fn read_test_requests_a_day<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<u64> {
    let key = "TEST_API_REQUESTS_A_DAY_WITH_NO_KEY";
    let written = said(settings, key)?;
    let allowance = whole_number(written).filter(|allowance| *allowance >= 1);
    if allowance.is_none() {
        problems.push(format!(
            "{key} must be a whole number above none, not {}.",
            quoted(written)
        ));
    }
    allowance
}

// Whether a folder the specs name may be missing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Missing {
    Refused,
    // The folder emails are written in, which is made when the first is sent.
    Allowed,
}

// A folder the specs say, which has to be one, so that a name mistyped stops the site starting and
// says which setting it was, rather than a site with an empty help or its emails written somewhere
// nobody looks.
fn read_test_folder<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    key: &str,
    missing: Missing,
    problems: &mut Vec<String>,
) -> Option<PathBuf> {
    let written = said(settings, key)?;
    // What cannot be looked at is taken as not there, as the TypeScript site takes it.
    let found = Path::new(written).metadata().ok();
    let usable = found
        .as_ref()
        .map_or(missing == Missing::Allowed, std::fs::Metadata::is_dir);
    if !usable {
        problems.push(format!(
            "{key} must be a folder{}, not {}.",
            if found.is_some() {
                ""
            } else {
                " that is there"
            },
            quoted(written)
        ));
        return None;
    }
    Some(PathBuf::from(written))
}

// Where Google answers when the specs stand another in its place: one address, at which the
// stand-in answers everywhere Google does.
fn read_test_google_endpoints<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> GoogleEndpoints {
    let key = "TEST_GOOGLE_ADDRESS";
    let Some(written) = said(settings, key) else {
        return GoogleEndpoints::googles_own();
    };
    // Without a slash at the end, which the paths added below would double.
    let at = written.trim_end_matches('/');
    if at.is_empty() {
        // Nothing said is Google's own, but slashes alone are something said that names nowhere:
        // taken for nothing they would send the specs to the real Google when they meant the
        // stand-in.
        problems.push(format!(
            "{key} must be an address, not {}.",
            quoted(written)
        ));
        return GoogleEndpoints::googles_own();
    }
    GoogleEndpoints {
        issuers: vec![at.to_owned()],
        authorization: format!("{at}/authorize"),
        token: format!("{at}/token"),
        keys: format!("{at}/keys"),
    }
}

// The settings no site starts without. Read as they were written, but for the administrator's
// two, which are trimmed: a key or a password may end in a space.
const REQUIRED: [&str; 7] = [
    "ADMINISTRATOR_EMAIL_ADDRESS",
    "DATABASE_URL",
    "SESSION_COOKIE_SECRET",
    "TOKEN_SIGNING_KEY",
    "ACCOUNT_ENCRYPTION_KEY",
    "ACCOUNT_EMAIL_ADDRESS_HASH_KEY",
    "ADMINISTRATOR_EMAIL_FROM_NAME",
];

// What only a site with the test control is told, which is not read at all for one without it, so
// that nothing written there changes such a site, or stops it starting.
struct ForTests {
    #[expect(clippy::option_option, reason = "as `read_test_site_version` gives it")]
    site_version: Option<Option<u64>>,
    requests_a_day_with_no_key: Option<u64>,
    help_search_directory: Option<PathBuf>,
    help_directory: Option<PathBuf>,
    email_folder: Option<PathBuf>,
    google_endpoints: GoogleEndpoints,
}

// What a site is told for the specs, where it is `tested`, and the Google it would sign in with
// otherwise.
fn read_for_tests<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    tested: bool,
    problems: &mut Vec<String>,
) -> ForTests {
    let test_site_version = tested
        .then(|| read_test_site_version(settings, problems))
        .flatten();
    let test_requests_a_day_with_no_key = tested
        .then(|| read_test_requests_a_day(settings, problems))
        .flatten();
    let test_help_search_directory = tested
        .then(|| {
            read_test_folder(
                settings,
                "TEST_HELP_SEARCH_DIRECTORY",
                Missing::Refused,
                problems,
            )
        })
        .flatten();
    let test_help_directory = tested
        .then(|| read_test_folder(settings, "TEST_HELP_DIRECTORY", Missing::Refused, problems))
        .flatten();
    let test_email_folder = tested
        .then(|| read_test_folder(settings, "TEST_EMAIL_FOLDER", Missing::Allowed, problems))
        .flatten();
    let google_endpoints = if tested {
        read_test_google_endpoints(settings, problems)
    } else {
        GoogleEndpoints::googles_own()
    };

    ForTests {
        site_version: test_site_version,
        requests_a_day_with_no_key: test_requests_a_day_with_no_key,
        help_search_directory: test_help_search_directory,
        help_directory: test_help_directory,
        email_folder: test_email_folder,
        google_endpoints,
    }
}

/// The settings `settings` holds, each by the name the environment gives it.
///
/// # Errors
///
/// Every setting that is missing or not understood, all of them at once.
pub fn load_config<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
) -> Result<Config, ConfigError> {
    let mut problems = Vec::new();

    let missing: Vec<&str> = REQUIRED
        .into_iter()
        .filter(|key| said(settings, key).is_none())
        .collect();
    if !missing.is_empty() {
        problems.push(format!("Missing: {}.", missing.join(", ")));
    }
    let written = |key: &str| settings.get(key).cloned().unwrap_or_default();
    let database_url = written("DATABASE_URL");

    let trusted_proxies = read_trusted_proxies(settings, &mut problems);
    let search_engines_welcome = read_search_engines_welcome(settings, &mut problems);
    let advantage_golf_croquet = read_advantage_golf_croquet(settings, &mut problems);
    let page_requests_a_minute = read_page_requests_a_minute(settings, &mut problems);
    let emergency_contact_email_addresses = read_emergency_contacts(settings, &mut problems);
    let world_ranking_addresses = read_world_ranking_addresses(settings, &mut problems);
    let world_ranking_wait = read_world_ranking_wait(settings, &mut problems);
    let database_connection_limit = read_database_connection_limit(settings, &mut problems);
    let database_unreachable_email_interval_minutes =
        read_database_unreachable_email_interval(settings, &mut problems);
    let log_level = read_log_level(settings, &mut problems);
    let port = read_port(settings, &mut problems);
    let database_access_file = PathBuf::from(
        said(settings, "DATABASE_ACCESS_FILE").unwrap_or(DEFAULT_DATABASE_ACCESS_FILE),
    );

    // Refused rather than ignored: a token left in the settings of a real site would otherwise be
    // a way into it that nobody was watching for.
    let test_control_token = said(settings, "TEST_CONTROL_TOKEN").map(str::to_owned);
    if test_control_token.is_some() && !is_scratch_database(&database_url) {
        problems.push(format!(
            "TEST_CONTROL_TOKEN is only for a database the specs made, whose name begins {SCRATCH_DATABASE_PREFIX}."
        ));
    }
    let for_tests = read_for_tests(settings, test_control_token.is_some(), &mut problems);
    let smtp = read_smtp(settings, &mut problems);

    if !problems.is_empty() {
        return Err(ConfigError { problems });
    }

    Ok(Config {
        database_url,
        database_connection_limit,
        database_unreachable_email_interval_minutes,
        session_cookie_secret: written("SESSION_COOKIE_SECRET"),
        token_signing_key: written("TOKEN_SIGNING_KEY"),
        account_encryption_key: written("ACCOUNT_ENCRYPTION_KEY"),
        account_email_address_hash_key: written("ACCOUNT_EMAIL_ADDRESS_HASH_KEY"),
        administrator_email_address: trim(&written("ADMINISTRATOR_EMAIL_ADDRESS")).to_owned(),
        administrator_email_from_name: trim(&written("ADMINISTRATOR_EMAIL_FROM_NAME")).to_owned(),
        emergency_contact_email_addresses,
        log_level,
        port,
        database_access_file,
        test_control_token,
        test_site_version: for_tests.site_version,
        test_help_search_directory: for_tests.help_search_directory,
        test_help_directory: for_tests.help_directory,
        test_email_folder: for_tests.email_folder,
        test_requests_a_day_with_no_key: for_tests.requests_a_day_with_no_key,
        trusted_proxies,
        search_engines_welcome,
        advantage_golf_croquet,
        page_requests_a_minute,
        world_ranking_addresses,
        world_ranking_wait,
        google_endpoints: for_tests.google_endpoints,
        google: read_google_credentials(settings),
        recaptcha: read_recaptcha_keys(settings),
        old_site_password_salt: said(settings, "OLD_SITE_PASSWORD_SALT").map(str::to_owned),
        smtp,
        website_database_url: said(settings, "WEBSITE_DATABASE_URL").map(str::to_owned),
        database_backup_folder: said(settings, "DATABASE_BACKUP_FOLDER").map(str::to_owned),
        pg_dump_path: said(settings, "PG_DUMP_PATH").map(str::to_owned),
    })
}
