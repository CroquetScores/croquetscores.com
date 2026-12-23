//! The settings the site is started with (`config.feature`), read once and handed out typed. A site
//! whose settings are unusable does not start, and is told every one at fault at once.
//!
//! Only those `config.feature` holds are here, the ones no site starts without, the proxies the
//! site believes (the web tier's `trusted_proxy.feature`), whether search engines are welcome (its
//! `search_engines.feature`), whether Advantage Golf Croquet is offered (its
//! `advantage_golf_croquet.feature`) and how many pages an address may ask for in a minute (its
//! `page_rate_limit.feature`), reCAPTCHA's keys, which say what judges a reader (its
//! `test_control/reader_check.feature`), and the salt of the imported passwords, which the test
//! control brings an account over as the import did with (its `test_control.feature`): any other
//! setting whose checking is specified where it is used, the mail server among them, comes with
//! the feature that holds it.
//!
//! What is read is handed in rather than taken from the environment here, so that the scenarios
//! say what a site is told without changing what this process is told.

// The parts, a module for each.
mod contacts_and_proxies;
mod limits_and_addresses;
mod log_and_tests;
mod outside_services;

pub use limits_and_addresses::{
    DEFAULT_DATABASE_ACCESS_FILE, DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES, DEFAULT_PORT,
};

use std::collections::HashMap;
use std::fmt;
use std::hash::BuildHasher;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::time::Duration;

use croquetscores_application::ports::logs::server_log::Severity;
use croquetscores_domain::text::trim;
use percent_encoding::percent_decode_str;
use url::Url;

use crate::email::smtp_email_sender::SmtpSettings;
use crate::outside::google_open_id_connect::{GoogleCredentials, GoogleEndpoints};
use contacts_and_proxies::{
    read_emergency_contacts, read_google_credentials, read_trusted_proxies,
};
use limits_and_addresses::{
    read_database_connection_limit, read_database_unreachable_email_interval,
    read_page_requests_a_minute, read_port, read_world_ranking_addresses, read_world_ranking_wait,
};
use log_and_tests::{REQUIRED, read_for_tests, read_log_level};
use outside_services::{
    read_advantage_golf_croquet, read_recaptcha_keys, read_search_engines_welcome, read_smtp,
};

/// What the specs name every database they make, so that a site can tell one from a real one by
/// its name alone. It is their prefix and not the one the crates' own scenarios name theirs by,
/// because the specs that start a site and use its test control are the ones that know the site
/// only by its address.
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
    /// address that is none of the websites (`specs/web/common/search_engines`).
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
    /// without them has nothing to send a reader to Google with, and offers no way in by
    /// Google.
    pub google: Option<GoogleCredentials>,
    /// reCAPTCHA's keys, where the site has both. A site without them has nothing to judge a reader
    /// with, and takes every reader for a person, which is what development has; a deployment
    /// without them has a form for registering that anybody's program can fill in.
    pub recaptcha: Option<RecaptchaKeys>,
    /// The salt the sites the import came from added to every password before hashing it, a
    /// secret like the keys above. None until whoever runs the site sets it, and the site runs
    /// without it: only checking a password against a hash brought over by the import needs
    /// it, and without it those match nothing and none can be brought over.
    pub imported_password_salt: Option<String>,
    /// The mail server the site's email leaves by, where all four of its settings are set. A site
    /// without one writes its email to files, which is what development has
    /// (`smtp_email_sender.feature`).
    pub smtp: Option<SmtpSettings>,
    /// The website's database as the backup reads it, which may be as a user that can only read
    /// (`cli/backup.feature`). The site does not use it.
    pub website_database_url: Option<String>,
    /// The folder the backups are kept in (`cli/backup.feature`).
    pub database_backup_folder: Option<String>,
    /// Where `pg_dump` is, and so `pg_restore` beside it, where it is not the computer's own
    /// (`pg_dump.feature`).
    pub pg_dump_path: Option<String>,
    /// What the site's log is read from the journal with, where it is not the computer's own
    /// `journalctl`: a stand-in, in the scenarios and in development, where there is no journal
    /// of the site's (`journal_server_log.feature`).
    pub journalctl: Option<String>,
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
            .field("journalctl", &self.journalctl)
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
// to be counted in is no number here.
fn whole_number(written: &str) -> Option<u64> {
    if written.is_empty() || !written.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    written.parse().ok()
}

// Whether every percent sign in `written` begins an escape, which is two digits of sixteen. One
// that does not is an address nothing could have written on purpose.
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
        imported_password_salt: said(settings, "OLD_SITE_PASSWORD_SALT").map(str::to_owned),
        smtp,
        website_database_url: said(settings, "WEBSITE_DATABASE_URL").map(str::to_owned),
        database_backup_folder: said(settings, "DATABASE_BACKUP_FOLDER").map(str::to_owned),
        pg_dump_path: said(settings, "PG_DUMP_PATH").map(str::to_owned),
        journalctl: said(settings, "JOURNALCTL").map(str::to_owned),
    })
}
