//! The site the scenarios talk to, started as a process of its own over a database of its own, and
//! known only by its address. Nothing of the site's code is loaded here: what is started is a
//! program, and what it is told is settings, as a person deploying it would tell it. The program
//! is the site, built from the same workspace as this runner and found beside it, so that the site
//! a run holds to these scenarios is the one in the working tree.
//!
//! One site and one database serve every scenario of a run, and each scenario begins by telling
//! the site to forget what the last one left ([`forget`]), since starting a site takes longer than
//! most scenarios do. The control that does it exists only for a site over a database named as
//! these are, and answers only to the token this makes up for the run.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub use croquetscores_web_specs::site::random_hex;
use croquetscores_web_specs::site::{Waited, migrate, settings_for_a_site};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgPool, PgPoolOptions};
use tokio::process::{Child, Command};
use tokio::sync::OnceCell;

use super::google_stand_in;
use super::http::client;

/// What every database made here begins with, so that whoever finds one left behind knows what it
/// was for, and so that the site will accept the control over it. Written out here and not read
/// from the site: a site that changed the rule should fail these scenarios, which is what they are
/// for.
const PREFIX: &str = "zzz_delete_me_spec_w";

/// The site as the scenarios reach it.
#[derive(Clone, Debug)]
pub struct RunningSite {
    /// Where it listens, with no slash after.
    pub base_url: String,
    /// The token its test control answers to.
    pub token: String,
}

/// What the run started, kept until the run is over so that it can be stopped and dropped.
struct Started {
    running: RunningSite,
    maintenance: PgPool,
    database: String,
    template: String,
    folder: PathBuf,
    /// What every site of the run is told, kept so that a site started with settings of its own
    /// over the same database is given the same keys: what is kept in the database is sealed
    /// with them.
    environment: HashMap<String, String>,
}

static STARTED: OnceCell<Started> = OnceCell::const_new();

/// The run's own site, stopped when the run ends.
static CHILD: Mutex<Option<Child>> = Mutex::new(None);

/// A site a scenario started with settings of its own, which is the one the scenario talks to
/// until it ends.
struct Another {
    child: Child,
    running: RunningSite,
    settings: HashMap<String, String>,
    /// Whether it was given the run's token, and so has a test control to call.
    controlled: bool,
}

static ANOTHER: tokio::sync::Mutex<Option<Another>> = tokio::sync::Mutex::const_new(None);

/// What the site has written to its log, a line at a time, which a scenario about what is logged
/// reads from where its own scenario began ([`mark_the_log`]).
static LOGGED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The root of the repository, where the site is run from.
///
/// # Panics
///
/// Where the folder this crate was built from is no longer there.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the root of the repository")
}

/// The folder the programs of this build are in, such as `src/target/debug`. The runner is
/// beneath it: in `deps`, or, since its source is outside its crate's folder, in the `out` folder
/// of `build`, which is where Cargo puts it then.
fn programs() -> PathBuf {
    let runner = std::env::current_exe().expect("where the runner is");
    runner
        .ancestors()
        .find(|folder| {
            folder
                .file_name()
                .is_some_and(|name| name == "deps" || name == "build")
        })
        .and_then(Path::parent)
        .expect("the folder the runner was built into")
        .to_path_buf()
}

/// The program `name` of this build, which is built first where the runner was started by Cargo,
/// so that the site the scenarios are held to is never older than its code.
fn program(name: &str) -> PathBuf {
    let path = programs().join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.exists(),
        "{} is not there. Build the site with `cargo build --locked --bins` in src/.",
        path.display()
    );
    path
}

/// Builds the site's programs, as the build that made the runner would, where the runner was
/// started by Cargo and so knows which Cargo to ask. A run started some other way runs the
/// programs it finds.
fn build_the_programs() {
    let Ok(cargo) = std::env::var("CARGO") else {
        return;
    };
    let manifest = root().join("src/Cargo.toml");
    let release = programs().ends_with("release");
    let mut command = std::process::Command::new(cargo);
    command
        .arg("build")
        .arg("--locked")
        .arg("--bins")
        .arg("--package")
        .arg("croquetscores-web")
        .arg("--package")
        .arg("croquetscores-infrastructure")
        .arg("--manifest-path")
        .arg(&manifest);
    if release {
        command.arg("--release");
    }
    let status = command.status().expect("Cargo ran");
    assert!(status.success(), "The site's programs did not build.");
}

/// The environment the run was started in, over what `.env` says.
fn environment() -> HashMap<String, String> {
    croquetscores_web_specs::site::environment(&root())
}

/// Where the databases are made: the one the settings name, which the specs borrow for the length
/// of a run and never write to.
fn server_url(environment: &HashMap<String, String>) -> url::Url {
    croquetscores_web_specs::site::server_url(environment)
        .unwrap_or_else(|failure| panic!("{failure}"))
}

fn url_of(environment: &HashMap<String, String>, name: &str) -> String {
    croquetscores_web_specs::site::url_of(&server_url(environment), name)
}

/// Keeps a line the site said in the run's log.
fn heard(line: String) {
    LOGGED.lock().expect("the log").push(line);
}

async fn start() -> Started {
    tokio::task::spawn_blocking(build_the_programs)
        .await
        .unwrap_or_else(|panicked| std::panic::resume_unwind(panicked.into_panic()));
    let mut environment = environment();
    let maintenance = PgPoolOptions::new()
        .max_connections(2)
        .connect(server_url(&environment).as_str())
        .await
        .expect("a connection to the Postgres DATABASE_URL names");
    let suffix = format!("{}_{}", std::process::id(), random_hex(4));

    // The schema is made once and copied, which takes a fraction of the time that making it
    // again does.
    let template = format!("{PREFIX}{suffix}_t");
    sqlx::query(AssertSqlSafe(format!(r#"create database "{template}""#)))
        .execute(&maintenance)
        .await
        .expect("the template database made");
    if let Err(failure) = migrate(
        &program("croquetscores-migrate"),
        &root(),
        &environment,
        &url_of(&environment, &template),
    )
    .await
    {
        panic!("{failure}");
    }

    let database = format!("{PREFIX}{suffix}");
    sqlx::query(AssertSqlSafe(format!(
        r#"create database "{database}" template "{template}""#
    )))
    .execute(&maintenance)
    .await
    .expect("the run's database made");

    let folder = std::env::temp_dir().join(format!("web-spec-site-{suffix}"));
    std::fs::create_dir_all(&folder).expect("a folder for the site's files");
    let token = random_hex(16);
    let mut told = settings_for_a_site(url_of(&environment, &database), token.clone(), &folder);
    // Where Google answers, which a scenario about Google makes use of by giving the site
    // credentials (google_stand_in.rs).
    told.push(("TEST_GOOGLE_ADDRESS", google_stand_in::start().await));
    for (name, value) in told {
        environment.insert(name.to_owned(), value);
    }
    let (child, base_url) = spawn_site(&environment, &HashMap::new(), Waited::ByTheControl).await;
    *CHILD.lock().expect("the run's site") = Some(child);
    Started {
        running: RunningSite { base_url, token },
        maintenance,
        database,
        template,
        folder,
        environment,
    }
}

/// Starts a site over the run's database, told `settings` besides what it is always told.
async fn spawn_site(
    environment: &HashMap<String, String>,
    settings: &HashMap<String, String>,
    waited: Waited,
) -> (Child, String) {
    croquetscores_web_specs::site::spawn_site(
        &program("croquetscores-site"),
        &root(),
        environment,
        settings,
        heard,
        waited,
    )
    .await
    .unwrap_or_else(|failure| panic!("{failure}"))
}

/// The site, started by the first scenario that asks and the same for the rest, or the one the
/// scenario started with settings of its own, while it runs.
///
/// A site the scenario started with no test control is not it: the control calls that go here are
/// made of the run's site instead, which is over the same database, so that a scenario can still
/// set up and read what the site it talks to keeps there.
pub async fn site() -> RunningSite {
    if let Some(another) = ANOTHER
        .lock()
        .await
        .as_ref()
        .filter(|another| another.controlled)
    {
        return another.running.clone();
    }
    STARTED.get_or_init(start).await.running.clone()
}

/// A site told `settings`, as a deployment is told its settings by the environment, over the same
/// database as the run's other site. It is the site the scenario's control calls go to until the
/// scenario ends ([`end_another_site`]).
pub async fn site_told(settings: &[(&str, &str)]) -> RunningSite {
    let started = STARTED.get_or_init(start).await;
    // What an earlier step of the scenario told its site is told still: the scenario says one
    // setting at a time, and has one site.
    let mut told = ANOTHER
        .lock()
        .await
        .as_ref()
        .map_or_else(HashMap::new, |another| another.settings.clone());
    for (name, value) in settings {
        told.insert((*name).to_owned(), (*value).to_owned());
    }
    end_another_site().await;
    let (child, base_url) = spawn_site(&started.environment, &told, Waited::ByTheControl).await;
    let running = RunningSite {
        base_url,
        token: started.running.token.clone(),
    };
    *ANOTHER.lock().await = Some(Another {
        child,
        running: running.clone(),
        settings: told,
        controlled: true,
    });
    running
}

/// A site given no token, and so with no test control, over the same database as the run's other
/// site, as a deployment is started. It is the site the scenario talks to until it ends; the
/// control calls the scenario makes go to the run's site ([`site`]). Like every site the harness
/// starts it is given no mail server, so what it sends it writes to files, and since the folder a
/// site can be told to write them in is read only by a site with the control, it writes them where
/// a site with no mail server does ([`emails_written_since`]).
///
/// Answers where it listens.
pub async fn site_with_no_test_control() -> String {
    let started = STARTED.get_or_init(start).await;
    end_another_site().await;
    let mut environment = started.environment.clone();
    environment.remove("TEST_CONTROL_TOKEN");
    // The run's environment is the developer's `.env` beneath what the run was started with, which
    // may hold real reCAPTCHA keys and a real mail server. A site with the control is told what
    // reCAPTCHA says and where to write its email by the control; this one has nothing to tell
    // it, so it is given neither: with no reCAPTCHA keys it takes every reader for a person, and
    // with no mail server it writes what it sends to its own folder, which is what its scenarios
    // read. With them it asked Google about a token nobody filled in and was refused, and would
    // have sent its email for real.
    for name in [
        "RECAPTCHA_SITE_KEY",
        "RECAPTCHA_SECRET_KEY",
        "SMTP_HOST",
        "SMTP_PORT",
        "SMTP_USER_NAME",
        "SMTP_PASSWORD",
    ] {
        environment.remove(name);
    }
    // Said again here, though every site of the run is told it, because the harness knows this
    // site for its own by the line it logs at information for its health check.
    environment.insert("LOG_LEVEL".to_owned(), "info".to_owned());
    let (child, base_url) =
        spawn_site(&environment, &HashMap::new(), Waited::ByTheHealthCheck).await;
    *ANOTHER.lock().await = Some(Another {
        child,
        running: RunningSite {
            base_url: base_url.clone(),
            token: String::new(),
        },
        settings: HashMap::new(),
        controlled: false,
    });
    base_url
}

/// Where a site with no mail server writes what it sends when it has not been told a folder of
/// the harness's own: `temp/emails` in the repository, the folder of the site's own build, which is
/// this one's.
fn the_sites_own_email_folder() -> PathBuf {
    root().join("temp").join("emails")
}

/// The files of the emails a site with no test control has written to `address` since `since`,
/// each read as the text it is.
///
/// The folder is the repository's, and so shared with whatever else has written there: what a
/// developer's site sent, and what another run's site with no control sent. So only a file written
/// since the scenario's own site was started, and to the address asked about, is counted. Another
/// run started at the same moment, sending to the same address, would still be counted, which is
/// accepted: only the scenarios of `site_fit_for_production.feature` send at all.
///
/// # Panics
///
/// Where the folder is there and cannot be read.
pub fn emails_written_since(address: &str, since: std::time::SystemTime) -> Vec<String> {
    let folder = the_sites_own_email_folder();
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Vec::new();
    };
    entries
        .map(|entry| entry.unwrap_or_else(|failure| panic!("{}: {failure}", folder.display())))
        .filter(|entry| {
            entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .is_ok_and(|modified| modified >= since)
        })
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .filter(|written| written.contains(&format!(r#"<dd id="to">{}</dd>"#, as_html(address))))
        .collect()
}

/// `text` as a file of an email writes who it is to: as text in HTML, so that an address holding
/// what HTML reads as markup is found as it was written.
fn as_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Tells the site a scenario started for itself to stop, as a host tells a deployed site to
/// before it ends it, and waits for it to have stopped. The control calls that follow go to the
/// run's site, which is over the same database.
///
/// # Panics
///
/// Where the scenario started no site of its own, or it does not stop within the time a host
/// commonly allows.
pub async fn tell_another_site_to_stop() {
    let mut stopping = ANOTHER
        .lock()
        .await
        .take()
        .expect("The scenario started no site of its own to stop.");
    let pid = stopping.child.id().expect("the site still running");
    // The signal a host sends: the site's own handling of it is what is being held to, and the
    // runtime ends a child only by killing it. Sent by the system's own `kill`, which every Unix
    // machine the specs are run on has, rather than by a crate brought in for one signal.
    let told = Command::new("kill")
        .arg("-TERM")
        .arg(pid.to_string())
        .status()
        .await
        .expect("the site told to stop");
    assert!(told.success(), "The site could not be told to stop.");
    let stopped = tokio::time::timeout(Duration::from_secs(30), stopping.child.wait()).await;
    if stopped.is_err() {
        let _ = stopping.child.kill().await;
        panic!("The site did not stop within 30 seconds of being told to.");
    }
}

/// Stops the site a scenario started for itself, if it did.
pub async fn end_another_site() {
    let ending = ANOTHER.lock().await.take();
    if let Some(mut ending) = ending {
        let _ = ending.child.kill().await;
    }
}

/// Where in the log the next scenario begins.
pub fn mark_the_log() -> usize {
    LOGGED.lock().expect("the log").len()
}

/// What the site has logged since `mark`.
///
/// # Panics
///
/// Where `mark` is beyond what has been logged, which [`mark_the_log`] never gives.
pub fn logged_since(mark: usize) -> Vec<String> {
    LOGGED.lock().expect("the log")[mark..].to_vec()
}

/// Has the run's database refuse connections and ends the ones the site holds, as a database is
/// lost: it stops accepting them and the ones it has are ended. Done to the real database, so that
/// the site is held to what Postgres says when it is down. The run has a database of its own, so
/// it is nobody else's loss.
///
/// # Panics
///
/// Where the site will not start, or the database will not be closed to it.
pub async fn take_the_database_away() {
    site().await;
    let started = STARTED.get().expect("the run's site");
    sqlx::query(AssertSqlSafe(format!(
        r#"alter database "{}" with allow_connections false"#,
        started.database
    )))
    .execute(&started.maintenance)
    .await
    .expect("the database closed to connections");
    sqlx::query(
        "select pg_terminate_backend(pid) from pg_stat_activity
          where datname = $1 and pid <> pg_backend_pid()",
    )
    .bind(&started.database)
    .execute(&started.maintenance)
    .await
    .expect("the site's connections ended");
    // The site learns that its connections are gone a moment later. Waiting means the next
    // request meets a pool with nothing in it, as it does after an outage has gone on a while,
    // and not one handed a connection already dead.
    tokio::time::sleep(Duration::from_millis(300)).await;
}

/// Has the run's database take connections again.
///
/// # Panics
///
/// Where the database will not be opened to connections.
pub async fn give_the_database_back() {
    let Some(started) = STARTED.get() else {
        return;
    };
    sqlx::query(AssertSqlSafe(format!(
        r#"alter database "{}" with allow_connections true"#,
        started.database
    )))
    .execute(&started.maintenance)
    .await
    .expect("the database opened to connections");
}

/// Sends a POST to the control until it is answered, since the site may close a connection kept
/// open from an earlier request as this one goes out, which says nothing of what it would have
/// answered. Only for a call that does the same however many times it is made.
async fn posted_until_answered(
    url: &str,
    token: &str,
    body: Option<serde_json::Value>,
) -> reqwest::Response {
    let mut attempt = 1;
    loop {
        let mut request = client().post(url).header("x-test-control", token);
        if let Some(body) = &body {
            request = request
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        match request.send().await {
            Ok(answer) => return answer,
            Err(failure) => {
                assert!(attempt < 3, "{url} was not answered: {failure}");
                attempt += 1;
            }
        }
    }
}

/// Tells the site to forget what the last scenario left, and its clock too.
///
/// # Panics
///
/// Where the site will not turn access to its database on, or will not forget.
pub async fn forget() {
    let RunningSite { base_url, token } = site().await;
    // Access off is outside the database, so resetting its tables does not turn it on. A scenario
    // that follows one using maintenance must begin normally.
    let on = posted_until_answered(
        &format!("{base_url}/__test/database-access"),
        &token,
        Some(serde_json::json!({ "off": false })),
    )
    .await;
    let status = on.status();
    assert_eq!(
        status,
        200,
        "The site would not turn access on: {}",
        on.text().await.unwrap_or_default()
    );
    // Asked again a few times: a request the last scenario's browser left in flight can hold a
    // table the reset needs, and is over in a moment.
    let mut attempt = 1;
    loop {
        let answer = posted_until_answered(&format!("{base_url}/__test/reset"), &token, None).await;
        if answer.status() == 204 {
            return;
        }
        assert!(
            attempt < 5,
            "The site would not forget: {} {}",
            answer.status(),
            answer.text().await.unwrap_or_default()
        );
        attempt += 1;
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

/// Stops the site and drops its database, whatever state the run ended in.
pub async fn stop() {
    end_another_site().await;
    google_stand_in::stop().await;
    let child = CHILD.lock().expect("the run's site").take();
    if let Some(mut child) = child {
        let _ = child.kill().await;
    }
    if let Some(started) = STARTED.get() {
        for name in [&started.database, &started.template] {
            // Left behind where it will not drop, and named so that it is known for what it is.
            let _ = sqlx::query(AssertSqlSafe(format!(
                r#"drop database if exists "{name}" with (force)"#
            )))
            .execute(&started.maintenance)
            .await;
        }
        started.maintenance.close().await;
        let _ = std::fs::remove_dir_all(&started.folder);
    }
}
