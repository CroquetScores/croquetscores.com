//! The site the scenarios talk to, started as a process of its own over a database of its own,
//! and known only by its address. Nothing of the site's code is loaded here: what is started is a
//! program, and what it is told is settings, as a person deploying it would tell it. The program
//! is the Rust site, built from the same workspace as this runner and found beside it, so that the
//! site a run holds to these scenarios is the one in the working tree and never the TypeScript
//! one. The TypeScript harness's is `specs/web/support/site.ts`.
//!
//! One site and one database serve every scenario of a run, and each scenario begins by telling
//! the site to forget what the last one left ([`forget`]), since starting a site takes longer than
//! most scenarios do. The control that does it exists only for a site over a database named as
//! these are, and answers only to the token this makes up for the run.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgPool, PgPoolOptions};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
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
}

static ANOTHER: tokio::sync::Mutex<Option<Another>> = tokio::sync::Mutex::const_new(None);

/// What the site has written to its log, a line at a time, which a scenario about what is logged
/// reads from where its own scenario began ([`mark_the_log`]).
static LOGGED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The root of the repository, where the site is run from, as the TypeScript one is.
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

/// The folder the programs of this build are in, such as `rust/target/debug`. The runner is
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
        "{} is not there. Build the site with `cargo build --locked --bins` in rust/.",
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
    let manifest = root().join("rust/Cargo.toml");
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

/// The settings `.env` gives, beneath whatever the environment already says, as Node's
/// `loadEnvFile` reads them for the TypeScript harness.
fn settings_file() -> HashMap<String, String> {
    let mut settings = HashMap::new();
    let Ok(text) = std::fs::read_to_string(root().join(".env")) else {
        return settings;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((name, value)) = line.split_once('=') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .unwrap_or(value);
            settings.insert(name.trim().to_owned(), value.to_owned());
        }
    }
    settings
}

/// The environment the run was started in, over what `.env` says.
fn environment() -> HashMap<String, String> {
    let mut environment = settings_file();
    environment.extend(std::env::vars());
    environment
}

/// Where the databases are made: the one the settings name, which the specs borrow for the length
/// of a run and never write to.
fn server_url(environment: &HashMap<String, String>) -> url::Url {
    let given = environment
        .get("DATABASE_URL")
        .filter(|given| !given.trim().is_empty())
        .expect(
            "DATABASE_URL is not set, so there is no Postgres to make the site's database in. Run \
             npm run db:up.",
        );
    url::Url::parse(given).expect("DATABASE_URL is an address")
}

fn url_of(environment: &HashMap<String, String>, name: &str) -> String {
    let mut url = server_url(environment);
    url.set_path(&format!("/{name}"));
    url.to_string()
}

/// Random bytes, written as hexadecimal.
///
/// # Panics
///
/// Where the machine will not give random bytes.
pub fn random_hex(bytes: usize) -> String {
    let mut made = vec![0_u8; bytes];
    getrandom::fill(&mut made).expect("random bytes");
    made.iter()
        .fold(String::with_capacity(bytes * 2), |mut written, byte| {
            use std::fmt::Write as _;
            write!(written, "{byte:02x}").expect("writing to a string");
            written
        })
}

fn secret() -> String {
    use base64::Engine as _;
    let mut made = [0_u8; 32];
    getrandom::fill(&mut made).expect("random bytes");
    base64::engine::general_purpose::STANDARD.encode(made)
}

/// A port no program on this machine is listening on at the moment it is asked.
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|probe| probe.local_addr())
        .expect("a free port")
        .port()
}

/// Keeps every line `stream` says, in the run's log and in `said`.
fn keep_lines(
    stream: impl AsyncRead + Unpin + Send + 'static,
    said: std::sync::Arc<Mutex<Vec<String>>>,
) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stream).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            LOGGED.lock().expect("the log").push(line.clone());
            said.lock().expect("what the site said").push(line);
        }
    });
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
    let migrate = program("croquetscores-migrate");
    let migrated = tokio::process::Command::new(&migrate)
        .current_dir(root())
        .envs(&environment)
        .env("DATABASE_URL", url_of(&environment, &template))
        .output()
        .await
        .unwrap_or_else(|failure| panic!("The migration could not be run: {failure}"));
    assert!(
        migrated.status.success(),
        "The migration failed ({}):\n{}\n{}",
        migrated.status,
        String::from_utf8_lossy(&migrated.stdout),
        String::from_utf8_lossy(&migrated.stderr)
    );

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
    let told = [
        ("DATABASE_URL", url_of(&environment, &database)),
        (
            "DATABASE_ACCESS_FILE",
            folder.join(".database-access").display().to_string(),
        ),
        ("TEST_CONTROL_TOKEN", token.clone()),
        // Written out here and not read from the site: what an account brought over from the old
        // site was hashed with, in the site's hands.
        (
            "OLD_SITE_PASSWORD_SALT",
            "the old site's site-wide salt".to_owned(),
        ),
        // The browser reaches the site on 127.0.0.1, which is trusted to say which website it
        // addressed, as something in front of the site would.
        ("TRUSTED_PROXY", "127.0.0.1".to_owned()),
        // Said at information, which a site is not by default, because scenarios read what the
        // log says of each request and of a refusal.
        ("LOG_LEVEL", "info".to_owned()),
        // Every scenario asks its one site for pages from 127.0.0.1, so the allowance a reader is
        // given would run out within a minute of scenarios, and the rest would be refused.
        ("PAGE_REQUESTS_A_MINUTE", "1000000000".to_owned()),
        (
            "ADMINISTRATOR_EMAIL_ADDRESS",
            "administrator@example.com".to_owned(),
        ),
        (
            "ADMINISTRATOR_EMAIL_FROM_NAME",
            "The administrator".to_owned(),
        ),
        ("SESSION_COOKIE_SECRET", secret()),
        ("TOKEN_SIGNING_KEY", secret()),
        ("ACCOUNT_ENCRYPTION_KEY", secret()),
        ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", secret()),
        // Nothing here is sent anywhere: a site with no mail server writes what it would send to
        // a file.
        ("SMTP_HOST", String::new()),
        ("SMTP_PORT", String::new()),
        ("SMTP_USER_NAME", String::new()),
        ("SMTP_PASSWORD", String::new()),
        ("GOOGLE_CLIENT_ID", String::new()),
        ("GOOGLE_CLIENT_SECRET", String::new()),
        // Where Google answers, which a scenario about Google makes use of by giving the site
        // credentials (google_stand_in.rs).
        ("TEST_GOOGLE_ADDRESS", google_stand_in::start().await),
        ("FACEBOOK_APP_ID", String::new()),
        ("FACEBOOK_APP_SECRET", String::new()),
    ];
    for (name, value) in told {
        environment.insert(name.to_owned(), value);
    }
    let (child, base_url) = spawn_site(&environment, &HashMap::new()).await;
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

/// Starts a site over the run's database, told `settings` besides what it is always told. The
/// port is found free and then let go of before the site listens on it, so that another run's
/// site, finding ports at the same moment, can be given the same one; the site that loses says
/// so and stops, and is started again on another.
async fn spawn_site(
    environment: &HashMap<String, String>,
    settings: &HashMap<String, String>,
) -> (Child, String) {
    let mut attempt = 1;
    loop {
        match spawn_site_on_a_free_port(environment, settings).await {
            Ok(started) => return started,
            Err(failure) => {
                assert!(failure.contains("in use") && attempt < 5, "{failure}");
                attempt += 1;
            }
        }
    }
}

async fn spawn_site_on_a_free_port(
    environment: &HashMap<String, String>,
    settings: &HashMap<String, String>,
) -> Result<(Child, String), String> {
    let token = environment
        .get("TEST_CONTROL_TOKEN")
        .expect("the run's token, made before any site is started")
        .clone();
    let port = free_port();
    let mut child = Command::new(program("croquetscores-site"))
        .current_dir(root())
        .env_clear()
        .envs(environment)
        .envs(settings)
        .env("PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|failure| format!("The site could not be started: {failure}"))?;
    // What this site has said, kept apart from the run's log so that a site that does not start
    // can be asked what it was doing.
    let said = std::sync::Arc::new(Mutex::new(Vec::new()));
    keep_lines(child.stdout.take().expect("its output"), said.clone());
    keep_lines(child.stderr.take().expect("its errors"), said.clone());
    let base_url = format!("http://127.0.0.1:{port}");
    let lately = || {
        let said = said.lock().expect("what the site said");
        if said.is_empty() {
            "It has said nothing.".to_owned()
        } else {
            format!(
                "It last said:\n{}",
                said[said.len().saturating_sub(15)..].join("\n")
            )
        }
    };
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            // What it printed last is read before it is said, since the exit can be seen before
            // the pipes are drained.
            tokio::time::sleep(Duration::from_millis(200)).await;
            return Err(format!("The site stopped with {status}. {}", lately()));
        }
        // Answering is not enough: another run's site may have taken the port between its being
        // found free and this site listening on it, and that site answers too. Only ours knows
        // the token, so only ours says yes to the clock. The other is waited out until this site
        // stops, saying its address is in use, and is started again on another port.
        let answered = match client()
            .get(format!("{base_url}/__test/clock"))
            .header("x-test-control", &token)
            .timeout(Duration::from_secs(5))
            .send()
            .await
        {
            Ok(answer) if answer.status() == 200 => return Ok((child, base_url)),
            Ok(answer) => format!("status {}", answer.status()),
            Err(_) => "nothing, as it was not listening or did not answer".to_owned(),
        };
        if Instant::now() > until {
            let _ = child.kill().await;
            return Err(format!(
                "The site did not start. Its test control answered {answered}. {}",
                lately()
            ));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// The site, started by the first scenario that asks and the same for the rest, or the one the
/// scenario started with settings of its own, while it runs.
pub async fn site() -> RunningSite {
    if let Some(another) = ANOTHER.lock().await.as_ref() {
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
    let (child, base_url) = spawn_site(&started.environment, &told).await;
    let running = RunningSite {
        base_url,
        token: started.running.token.clone(),
    };
    *ANOTHER.lock().await = Some(Another {
        child,
        running: running.clone(),
        settings: told,
    });
    running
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
