//! The Rust site started as a process of its own over a database of its own, as somebody
//! deploying it would start it: a program, told its settings, and known afterwards only by its
//! address. Shared by the runner of `specs/rust/web`, whose `support/site.rs` keeps one site for a
//! whole run, and by `croquetscores-help-screenshots`, which starts one to photograph. Written
//! once here so that the two start the site the same way and are told of a change to how it starts
//! by the same failure.
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::{Child, Command};

/// The header the site's test control is asked with, holding the token the site was told.
pub const TEST_CONTROL_HEADER: &str = "x-test-control";

/// What the site is asked with: following no redirect, so that what is read is what the site
/// sent, and through no proxy, since the site is on this machine and a proxy the machine is told
/// of would not reach it.
static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
        .expect("a client to ask the site with")
});

/// The client the site is asked with.
#[must_use]
pub fn client() -> &'static reqwest::Client {
    &CLIENT
}

/// Random bytes, written as hexadecimal.
///
/// # Panics
///
/// Where the machine will not give random bytes.
#[must_use]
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

/// A key nobody could guess, as the site's settings write one.
///
/// # Panics
///
/// Where the machine will not give random bytes.
#[must_use]
pub fn secret() -> String {
    use base64::Engine as _;
    let mut made = [0_u8; 32];
    getrandom::fill(&mut made).expect("random bytes");
    base64::engine::general_purpose::STANDARD.encode(made)
}

/// A port no program on this machine is listening on at the moment it is asked.
fn free_port() -> std::io::Result<u16> {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|probe| probe.local_addr())
        .map(|address| address.port())
}

/// The settings the `.env` in `folder` gives, as Node's `loadEnvFile` reads them, or none where
/// there is no such file.
#[must_use]
pub fn settings_file(folder: &Path) -> HashMap<String, String> {
    let mut settings = HashMap::new();
    let Ok(text) = std::fs::read_to_string(folder.join(".env")) else {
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

/// The environment this process was started in, over what the `.env` in `folder` says, as the
/// TypeScript tools read their settings.
#[must_use]
pub fn environment(folder: &Path) -> HashMap<String, String> {
    let mut environment = settings_file(folder);
    environment.extend(std::env::vars());
    environment
}

/// The Postgres the databases are made in: the one the settings' `DATABASE_URL` names, which is
/// borrowed to make a database beside its own and never written to.
///
/// # Errors
///
/// Where `DATABASE_URL` is not set, or is not an address.
pub fn server_url<S: BuildHasher>(
    environment: &HashMap<String, String, S>,
) -> Result<url::Url, String> {
    let given = environment
        .get("DATABASE_URL")
        .filter(|given| !given.trim().is_empty())
        .ok_or_else(|| {
            "DATABASE_URL is not set, so there is no Postgres to make the site's database in. Run \
             npm run db:up."
                .to_owned()
        })?;
    url::Url::parse(given).map_err(|failure| format!("DATABASE_URL is not an address: {failure}"))
}

/// The address of the database `name` on the Postgres `server` is.
#[must_use]
pub fn url_of(server: &url::Url, name: &str) -> String {
    let mut url = server.clone();
    url.set_path(&format!("/{name}"));
    url.to_string()
}

/// Makes the schema in the database at `database_url` with the program `migrate`, run from
/// `folder` and told `environment` besides.
///
/// # Errors
///
/// Where the program cannot be run, or says it failed, with what it said.
pub async fn migrate<S: BuildHasher>(
    migrate: &Path,
    folder: &Path,
    environment: &HashMap<String, String, S>,
    database_url: &str,
) -> Result<(), String> {
    let migrated = Command::new(migrate)
        .current_dir(folder)
        .envs(environment)
        .env("DATABASE_URL", database_url)
        .output()
        .await
        .map_err(|failure| {
            format!(
                "The migration could not be run from {}: {failure}",
                migrate.display()
            )
        })?;
    if migrated.status.success() {
        Ok(())
    } else {
        Err(format!(
            "The migration failed ({}):\n{}\n{}",
            migrated.status,
            String::from_utf8_lossy(&migrated.stdout),
            String::from_utf8_lossy(&migrated.stderr)
        ))
    }
}

/// What a site over the database at `database_url` is told, besides what the environment says:
/// the test control, which answers only to `token` and exists only for a database named as a
/// spec's is; keys nobody else holds, made for it; a page allowance that one reader asking from
/// 127.0.0.1 all the time never runs out of; and nothing that would send anything anywhere.
/// `files` is the folder it may keep what it writes in.
#[must_use]
pub fn settings_for_a_site(
    database_url: String,
    token: String,
    files: &Path,
) -> Vec<(&'static str, String)> {
    vec![
        ("DATABASE_URL", database_url),
        (
            "DATABASE_ACCESS_FILE",
            files.join(".database-access").display().to_string(),
        ),
        ("TEST_CONTROL_TOKEN", token),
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
        // Every page is asked for from 127.0.0.1, so the allowance a reader is given would run
        // out within a minute, and the rest would be refused.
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
        ("FACEBOOK_APP_ID", String::new()),
        ("FACEBOOK_APP_SECRET", String::new()),
    ]
}

/// How the harness knows that a site it started is up, and is the one it started and not another
/// run's that took its port.
#[derive(Clone, Copy, Debug)]
pub enum Waited {
    /// By its test control, which only a site given the run's token answers.
    ByTheControl,
    /// By its health check, as whatever watches a deployed site asks it, for a site given no
    /// token and so no control to ask.
    ByTheHealthCheck,
}

/// Keeps every line `stream` says in `said`, and hands it to `heard`.
fn keep_lines(
    stream: impl AsyncRead + Unpin + Send + 'static,
    said: Arc<Mutex<Vec<String>>>,
    heard: fn(String),
) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stream).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            heard(line.clone());
            said.lock().expect("what the site said").push(line);
        }
    });
}

/// Starts the site `program` from `folder`, told only `environment` and then `settings`, on a
/// port found free, and waits until it is up and known as the one started, as `waited` says.
/// Each line it says is handed to `heard`. Answers the site and where it listens, with no
/// slash after.
///
/// The port is found free and then let go of before the site listens on it, so that another
/// site, finding ports at the same moment, can be given the same one; the site that loses says so
/// and stops, and is started again on another.
///
/// # Errors
///
/// Where the site will not start, with what it last said.
pub async fn spawn_site<S: BuildHasher>(
    program: &Path,
    folder: &Path,
    environment: &HashMap<String, String, S>,
    settings: &HashMap<String, String, S>,
    heard: fn(String),
    waited: Waited,
) -> Result<(Child, String), String> {
    let mut attempt = 1;
    loop {
        match spawn_site_on_a_free_port(program, folder, environment, settings, heard, waited).await
        {
            Ok(started) => return Ok(started),
            Err(failure) if failure.contains("in use") && attempt < 5 => attempt += 1,
            Err(failure) => return Err(failure),
        }
    }
}

async fn spawn_site_on_a_free_port<S: BuildHasher>(
    program: &Path,
    folder: &Path,
    environment: &HashMap<String, String, S>,
    settings: &HashMap<String, String, S>,
    heard: fn(String),
    waited: Waited,
) -> Result<(Child, String), String> {
    let token = settings
        .get("TEST_CONTROL_TOKEN")
        .or_else(|| environment.get("TEST_CONTROL_TOKEN"))
        .cloned();
    let port = free_port().map_err(|failure| format!("No port was free: {failure}"))?;
    let mut child = Command::new(program)
        .current_dir(folder)
        .env_clear()
        .envs(environment)
        .envs(settings)
        .env("PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|failure| {
            format!(
                "The site could not be started from {}: {failure}",
                program.display()
            )
        })?;
    // What this site has said, kept apart from anybody's log so that a site that does not start
    // can be asked what it was doing.
    let said = Arc::new(Mutex::new(Vec::new()));
    if let Some(stdout) = child.stdout.take() {
        keep_lines(stdout, said.clone(), heard);
    }
    if let Some(stderr) = child.stderr.take() {
        keep_lines(stderr, said.clone(), heard);
    }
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
        let answered = match waited {
            Waited::ByTheControl => answered_by_the_control(token.as_deref(), &base_url).await,
            Waited::ByTheHealthCheck => answered_by_the_health_check(&base_url, &said).await,
        };
        let answered = match answered {
            Ok(()) => return Ok((child, base_url)),
            Err(answered) => answered,
        };
        if Instant::now() > until {
            let _ = child.kill().await;
            return Err(format!(
                "The site did not start. It answered {answered}. {}",
                lately()
            ));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// Whether the site at `base_url` is up and is the one just started, by its test control.
///
/// Answering is not enough: another site may have taken the port between its being found free and
/// this site listening on it, and that site answers too. Only ours knows the token, so only ours
/// says yes to the clock. The other is waited out until this site stops, saying its address is in
/// use, and is started again on another port.
async fn answered_by_the_control(token: Option<&str>, base_url: &str) -> Result<(), String> {
    let token = token.ok_or(
        "no test control, as it was told no token, so that it cannot be known as ours by one",
    )?;
    match client()
        .get(format!("{base_url}/__test/clock"))
        .header(TEST_CONTROL_HEADER, token)
        .timeout(Duration::from_secs(5))
        .send()
        .await
    {
        Ok(answer) if answer.status() == 200 => Ok(()),
        Ok(answer) => Err(format!("its test control status {}", answer.status())),
        Err(_) => Err("nothing, as it was not listening or did not answer".to_owned()),
    }
}

/// Whether the site at `base_url` is up and is the one just started, by its health check, for a
/// site with no test control.
///
/// Answering is not enough here either, for the reason it is not by the control, and a health
/// check answers every site alike. So it is asked with a mark made up for the asking, and the site
/// is ours only where what it said, which is what ours alone writes to `said`, logged the request
/// that carried the mark.
async fn answered_by_the_health_check(
    base_url: &str,
    said: &Mutex<Vec<String>>,
) -> Result<(), String> {
    let mark = random_hex(8);
    let answer = client()
        .get(format!(
            "{base_url}/api/site/health?asked-by-the-harness={mark}"
        ))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .map_err(|_| "nothing, as it was not listening or did not answer".to_owned())?;
    if answer.status() != 200 {
        return Err(format!("its health check status {}", answer.status()));
    }
    // The line is written as the request arrives, before it is answered, but it is read from the
    // site's output by a task of its own, which may not have reached it yet.
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if said
            .lock()
            .expect("what the site said")
            .iter()
            .any(|line| line.contains(&mark))
        {
            return Ok(());
        }
        if Instant::now() > until {
            return Err("its health check, but it was another site that did".to_owned());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
