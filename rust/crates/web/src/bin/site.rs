//! The Rust site, started as `tsx src/web/server.ts` starts the TypeScript one: told its settings
//! by its environment, read by the same loader as every setting of the Rust site (config.rs), and
//! listening on every address of the machine at the port they name. It is what a deployment
//! starts, and what the specs of the website alone start in place of the TypeScript site when they
//! are told to (specs/web/support/site.ts).
//!
//! The site is put together by the composition root (server.rs), and what it is served with is
//! chosen here, as `server.ts` chooses it when it is started directly: the pages and routes, the
//! site's files, the admin built into `dist/admin` and the help read from `dist/help`, the sessions
//! that tell who the reader is, the switch for maintenance, the limit on how many pages an address
//! may ask for, a mail server where the settings name one and a folder of files where they do not,
//! the sending of the email queue, the test control where the settings give it a token, and the
//! log, written to the standard output and copied into the database.
//!
//! Read from the environment alone, and not from a `.env` beside it as `server.ts` also reads:
//! whoever starts this tells it its settings, as the specs of the website alone do, and as a
//! deployment does.

use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use croquetscores_application::email_sender::EmailSender;
use croquetscores_application::email_writer::EmailWriter;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::build_version::read_built_version;
use croquetscores_infrastructure::config::{Config, load_config};
use croquetscores_infrastructure::file_email_sender::FileEmailSender;
use croquetscores_infrastructure::log_lines::LogLines;
use croquetscores_infrastructure::server_log_stream::{
    Clock as LogClock, LogFile, PostgresLogTable, ServerLogStream, ServerLogStreamOptions,
};
use croquetscores_infrastructure::smtp_email_sender::SmtpEmailSender;
use croquetscores_web::admin_page::{
    AdminBuild, AdminPage, name_the_build, read_admin, register_admin,
};
use croquetscores_web::advantage_golf_croquet::AdvantageOffered;
use croquetscores_web::api::moved_from_v0::register_moved_from_v0;
use croquetscores_web::api::site::register_api_site;
use croquetscores_web::api::v1::rate_limit::{Allowances, REQUESTS_A_DAY_WITH_NO_KEY_USUALLY};
use croquetscores_web::api::v1::register_api_v1;
use croquetscores_web::assets::{ASSET_REQUESTS_A_MINUTE, Assets, read_assets, register_assets};
use croquetscores_web::auth::google::{GoogleRoutes, register_google_routes};
use croquetscores_web::email_queue_sending::{QueueToSend, start_sending};
use croquetscores_web::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::errors::{ErrorMapping, ServerLogger};
use croquetscores_web::help_library::HelpLibrary;
use croquetscores_web::help_search::{QUESTIONS_A_MINUTE, limit_questions};
use croquetscores_web::language::Language;
use croquetscores_web::languages::afrikaans::AFRIKAANS;
use croquetscores_web::languages::czech::CZECH;
use croquetscores_web::languages::egyptian::EGYPTIAN;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use croquetscores_web::languages::greek::GREEK;
use croquetscores_web::languages::latvian::LATVIAN;
use croquetscores_web::languages::norwegian::NORWEGIAN;
use croquetscores_web::languages::portuguese::PORTUGUESE;
use croquetscores_web::languages::spanish::SPANISH;
use croquetscores_web::languages::swedish::SWEDISH;
use croquetscores_web::languages::welsh::WELSH;
use croquetscores_web::maintenance::Maintenance;
use croquetscores_web::public::{PublicPages, register_public_pages};
use croquetscores_web::requested_at::Clock;
use croquetscores_web::route_check::{LIST_ROUTES, routes_of};
use croquetscores_web::server::{
    Application, Serving, build_application, give_the_accounts_their_operations,
    give_the_admin_its_accounts, give_the_admin_its_tournaments, give_the_api_its_world_rankings,
    give_the_control_accounts, give_the_control_the_build, give_the_control_tournaments,
    give_the_site_its_operations, google_routes, make_the_help_searchable, report_failures,
    repository_root, router, signed_links, signing_in, tell_of_outages, the_email_queue_to_send,
};
use croquetscores_web::session::ReaderFromSessions;
use croquetscores_web::sitemap::register_sitemap;
use croquetscores_web::test_locale::offered_with;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing::Metadata;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::layer::SubscriberExt;

// Every language the site is written in, English first as the one it falls back to, in the
// order `server.ts` offers them, and after them the test locale, which is offered only to a
// site that has the test control, as `server.ts` offers it.
fn languages_offered(with_test_locale: bool) -> Vec<Language> {
    let languages: Vec<Language> = [
        &ENGLISH,
        &AFRIKAANS,
        &CZECH,
        &EGYPTIAN,
        &GERMAN,
        &GREEK,
        &LATVIAN,
        &NORWEGIAN,
        &PORTUGUESE,
        &SPANISH,
        &SWEDISH,
        &WELSH,
    ]
    .into_iter()
    .map(|language| (**language).clone())
    .collect();
    offered_with(languages, with_test_locale)
}

// Registering and confirming, which the pages of accounts send, on every site. The test control
// of a site given a token makes accounts and tournaments by the commands the site's own pages
// send, which the sitemap's scenarios set a site up with, those two among them. A site given no
// token is given nothing by the control.
fn give_the_site_what_sends_email(
    application: &mut Application,
    writer: &Arc<dyn EmailWriter>,
    sender: &Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    give_the_accounts_their_operations(application, Arc::clone(writer), Arc::clone(sender))
        .and_then(|()| {
            give_the_admin_its_tournaments(application, Arc::clone(writer), Arc::clone(sender))
        })
        .and_then(|()| {
            give_the_admin_its_accounts(application, Arc::clone(writer), Arc::clone(sender))
        })
        .and_then(|()| {
            give_the_api_its_world_rankings(application, Arc::clone(writer), Arc::clone(sender))
        })
        .and_then(|()| {
            give_the_control_accounts(application, Arc::clone(writer), Arc::clone(sender))
        })
        .and_then(|()| give_the_control_tournaments(application))
}

// The pages of the public site, and what each is drawn with.
fn public_pages_of(
    application: &Application,
    assets: &Arc<Assets>,
    version: Option<u64>,
    root: &Path,
) -> PublicPages {
    let config = &application.config;
    PublicPages {
        assets: Arc::clone(assets),
        administrator_email_address: config.administrator_email_address.clone(),
        version,
        // Pages of the scenarios' own, where a site that has the test control is told where they
        // are, and otherwise the help as the build wrote it, as `server.ts` reads it.
        help: HelpLibrary::in_folder(
            config
                .test_help_directory
                .clone()
                .unwrap_or_else(|| root.join("dist").join("help")),
        ),
        reader_check: Arc::clone(&application.reader_check),
        links: signed_links(config),
        signing_in: signing_in(application),
        google_offered: config.google.is_some(),
    }
}

// The help made searchable before the site answers anybody, as `server.ts` makes it, from the
// pages of the scenarios' own where a site that has the test control is told where they are,
// and otherwise from the help as the build wrote it. A failure is told and goes no further:
// the help is read from its files, and the site works without being able to search it.
async fn make_the_help_searchable_or_say(
    application: &Application,
    languages: &[Language],
    root: &Path,
) {
    // A site asked only for its routes (list_routes) answers nobody, and is given no database to
    // make the help searchable in: asking one nobody can reach waits for the pool to give up.
    if listing_routes() {
        return;
    }
    let config = &application.config;
    let tags = languages
        .iter()
        .map(|language| language.tag.to_owned())
        .collect();
    if let Err(failure) = make_the_help_searchable(
        &application.unit_of_work,
        config
            .test_help_search_directory
            .clone()
            .unwrap_or_else(|| root.join("dist").join("help")),
        tags,
    )
    .await
    {
        tracing::error!(err.message = %failure, "The help could not be made searchable.");
    }
}

// Every route of the site, the site's files among them, put together here so that `main` reads as
// the steps of starting the site.
fn site_routes(
    application: &Application,
    public_pages: &Arc<PublicPages>,
    google: Option<Arc<GoogleRoutes>>,
    admin: Option<Arc<AdminPage>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    let config = &application.config;
    // What a caller of the public API is allowed, a day for one with no key being less where a
    // site that has the test control is told so, as `server.ts` tells it.
    let allowances = Arc::new(Allowances::new(
        &config.trusted_proxies,
        config
            .test_requests_a_day_with_no_key
            .unwrap_or(u64::from(REQUESTS_A_DAY_WITH_NO_KEY_USUALLY)),
    ));
    // Whether a competition may be made Advantage, which both APIs are asked.
    let advantage = AdvantageOffered::new(config.advantage_golf_croquet);
    // The site's files are routes like any other, so that the layers the composition root lays
    // over the routes, the security headers among them, are laid over the files too. The questions
    // to the help are counted over the help and the API, which are where they are asked.
    let pages = register_public_pages(
        register_api_site(
            register_api_v1(register_moved_from_v0(Router::new()), allowances, advantage),
            Arc::clone(&assets),
            &application.database_access,
            advantage,
        ),
        public_pages,
    );
    let pages = match google {
        Some(google) => register_google_routes(pages, google),
        None => pages,
    };
    let pages = register_admin(pages, admin);
    register_assets(
        limit_questions(
            register_sitemap(pages, config.search_engines_welcome),
            &config.trusted_proxies,
            QUESTIONS_A_MINUTE,
        ),
        assets,
        &config.trusted_proxies,
        ASSET_REQUESTS_A_MINUTE,
    )
}

// What the site is closed with once it has stopped serving, in the order it is closed in.
struct Closing {
    // What sends the email queue, on a site that sends it.
    queue: Option<(Arc<dyn QueueToSend>, Clock)>,
    // What keeps the copy of the log in the database.
    log: ServerLogStream,
    pool: PgPool,
}

// Whether the site is asked for its routes rather than to serve them.
fn listing_routes() -> bool {
    std::env::args().any(|argument| argument == LIST_ROUTES)
}

// The site served, or its routes listed where it is asked for them instead.
async fn served_or_listed(site: Router, port: u16, closing: Closing) -> ExitCode {
    if listing_routes() {
        keep_the_log(&closing.log).await;
        list_routes(&site, closing.pool).await
    } else {
        serve(site, port, closing).await
    }
}

// The site's routes said on the standard output, a line to each, and `pool` closed, for the check
// of which routes no scenario asked (route_check.rs), which starts the site to ask for them rather
// than to serve them. It is put together as it would be served, so that the routes are the ones
// served.
async fn list_routes(site: &Router, pool: PgPool) -> ExitCode {
    pool.close().await;
    let routes = match routes_of(site) {
        Ok(routes) => routes,
        Err(failure) => {
            eprintln!("The site's routes could not be read: {failure}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = std::io::stdout().lock();
    for route in routes {
        // A list cut short would leave routes unchecked, and the check passing more easily for
        // it, so a line that cannot be written fails the listing.
        if let Err(failure) = writeln!(out, "{route}") {
            eprintln!("The site's routes could not be written: {failure}");
            return ExitCode::FAILURE;
        }
    }
    match out.flush() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("The site's routes could not be written: {failure}");
            ExitCode::FAILURE
        }
    }
}

// The site served on every address of the machine at `port`, sending the email queue while it
// listens, until it is told to stop; and then the queue's sending stopped, the log's copy kept,
// and the pool closed.
async fn serve(site: Router, port: u16, closing: Closing) -> ExitCode {
    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(listener) => listener,
        Err(failure) => {
            // Named as Node names it, which is how the specs of the website alone tell a port
            // another site took between their finding it free and this site listening on it, and
            // start the site again on another.
            let named = if failure.kind() == ErrorKind::AddrInUse {
                " (EADDRINUSE)"
            } else {
                ""
            };
            eprintln!("The site could not listen on port {port}: {failure}{named}");
            return given_up(&closing.log).await;
        }
    };
    // Once the site is listening, as `server.ts` starts it as the server is ready, so that a site
    // that could not listen sends nothing.
    let sending = closing
        .queue
        .map(|(queue, clock)| start_sending(queue, clock));
    // Served with the address each connection came from, which the limits on the site's files
    // and on pages count by (assets.rs, `page_limit.rs`).
    let served = axum::serve(
        listener,
        site.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(stopped())
    .await;
    // The sending stopped and waited on while the pool is still open, so that a round going as the
    // site stops can finish what it is sending; then the log's copy kept, after the sending, which
    // may have logged, and before the pool it is kept through is closed. The pool last, as
    // `server.ts` ends it after the server, so that a request still being answered as the site
    // stops has its connection to the end.
    if let Some(sending) = sending {
        sending.stop().await;
    }
    keep_the_log(&closing.log).await;
    closing.pool.close().await;
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("The server did not stop cleanly: {failure}");
            ExitCode::FAILURE
        }
    }
}

// Less than what is left of the 30 seconds a host commonly allows a process to stop in once the
// sending of the email queue has had its 20 (`email_queue_sending.rs`): keeping the copy goes
// through the pool, which a database that has gone away would hold up for as long as the pool
// waits for a connection.
const LONGEST_WAIT_TO_KEEP_THE_LOG: Duration = Duration::from_secs(5);

// The lines still waiting to be kept in the database kept, before the pool they are kept through
// is closed, as `server.ts` flushes them as it closes; or let go of, still on the standard output,
// where the database takes too long, since a site that stopped late would be ended where it stood.
async fn keep_the_log(log: &ServerLogStream) {
    if tokio::time::timeout(LONGEST_WAIT_TO_KEEP_THE_LOG, log.flush())
        .await
        .is_err()
    {
        eprintln!("The site stopped before its log could be kept in the database.");
    }
}

// A site that could not be started, with what it logged on the way kept, since why it could not
// start is what an administrator reading the log would look for.
async fn given_up(log: &ServerLogStream) -> ExitCode {
    keep_the_log(log).await;
    ExitCode::FAILURE
}

// What writes the site's emails, in the languages it offers, and what sends them.
fn emails_of(
    application: &Application,
    languages: &[Language],
    root: &Path,
) -> (Arc<dyn EmailWriter>, Arc<dyn EmailSender>) {
    let writer: Arc<dyn EmailWriter> = Arc::new(WebEmailWriter::new(
        languages.to_vec(),
        SendingEmails {
            from_name: application.config.administrator_email_from_name.clone(),
        },
    ));
    // Handed to the mail server where the settings name one, as the TypeScript site does, and
    // otherwise written to a file: to the folder the specs give a site that has the test control,
    // and otherwise the repository's own.
    let sender: Arc<dyn EmailSender> = match &application.config.smtp {
        Some(smtp) => Arc::new(
            SmtpEmailSender::new(smtp.clone())
                .expect("A mail server with no certificate of its own to trust can be sent to."),
        ),
        None => Arc::new(FileEmailSender::new(
            application
                .config
                .test_email_folder
                .clone()
                .unwrap_or_else(|| root.join("temp").join("emails")),
        )),
    };
    (writer, sender)
}

// What a failure is drawn with and told of.
fn errors_of(
    config: &Config,
    assets: &Arc<Assets>,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
    version: Option<u64>,
) -> ErrorMapping {
    ErrorMapping {
        assets: Arc::clone(assets),
        database_outage: Arc::new(tell_of_outages(
            config,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )),
        error_report: Arc::new(report_failures(config, writer, sender)),
        administrator: config.administrator_email_address.clone(),
        version,
        logger: Arc::new(ServerLogger),
    }
}

// The site's settings, as its environment holds them. A setting that is not text is left out,
// and so is missing to the loader, which says so.
fn settings_of_the_environment() -> HashMap<String, String> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}

// The application, with the operations every site has, and what keeps the copy of the log it
// writes; or nothing, where it could not be put together, having said why on the standard error.
fn put_together(config: Config) -> Option<(Application, ServerLogStream)> {
    let least = config.log_level;
    let mut application = match build_application(config) {
        Ok(application) => application,
        Err(failure) => {
            eprintln!("The site could not be put together: {failure}");
            return None;
        }
    };
    // Once there is a pool to keep the copy through and the clock the site reads, which nothing
    // before needs to log with: what goes wrong before then is said on the standard error.
    let log = log_to_standard_output_and_the_database(least, &application);
    if let Err(refused) = give_the_site_its_operations(&mut application) {
        eprintln!("The site could not be put together: {refused}");
        return None;
    }
    Some((application, log))
}

#[tokio::main]
async fn main() -> ExitCode {
    let config = match load_config(&settings_of_the_environment()) {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("{refusal}");
            return ExitCode::FAILURE;
        }
    };
    let port = config.port;
    let root = repository_root();
    let Some((mut application, log)) = put_together(config) else {
        return ExitCode::FAILURE;
    };

    let assets = match read_assets(&root.join("assets")) {
        Ok(assets) => Arc::new(assets),
        Err(failure) => {
            eprintln!("The site's files could not be read: {failure}");
            return given_up(&log).await;
        }
    };
    let languages = languages_offered(application.test_control().is_some());
    let (writer, sender) = emails_of(&application, &languages, &root);
    let queue = the_email_queue_to_send(&application, Arc::clone(&writer), Arc::clone(&sender))
        .map(|queue| (queue, Arc::clone(&application.clock)));
    if let Err(refused) = give_the_site_what_sends_email(&mut application, &writer, &sender) {
        eprintln!("The site could not be put together: {refused}");
        return given_up(&log).await;
    }
    let config = &application.config;
    // What the build wrote down, unless the specs say which, as `server.ts` reads it.
    let version = config
        .test_site_version
        .unwrap_or_else(|| read_built_version(&root.join("dist").join("version.json")));
    let errors = errors_of(config, &assets, writer, sender, version);
    let public_pages = Arc::new(public_pages_of(&application, &assets, version, &root));
    // The way in by Google, where the site has been given Google's credentials, which the register
    // page and the sign in page then offer.
    let google = match google_routes(&application, &public_pages.signing_in) {
        Ok(google) => google,
        Err(failure) => {
            eprintln!("The site could not be put together: {failure}");
            return given_up(&log).await;
        }
    };
    make_the_help_searchable_or_say(&application, &languages, &root).await;
    // The admin as Vite built it into `dist/admin`, where it has been built, as `server.ts` reads it.
    let admin = match read_admin(
        &root.join("dist").join("admin"),
        config.administrator_email_address.clone(),
        config.administrator_email_from_name.clone(),
        version,
        public_pages.help.clone(),
    ) {
        Ok(admin) => admin.map(Arc::new),
        Err(failure) => {
            eprintln!("The admin could not be read: {failure}");
            return given_up(&log).await;
        }
    };
    // The page that says the site is down for maintenance is drawn with the site's files too.
    let drawn_with = Arc::clone(&assets);
    let routes = site_routes(&application, &public_pages, google, admin.clone(), assets);
    let trusted_proxies = config.trusted_proxies.clone();
    let search_engines_welcome = config.search_engines_welcome;
    let page_requests_a_minute = config.page_requests_a_minute;
    let administrator_email_address = config.administrator_email_address.clone();
    // The build the site names, which the test control can say has been deployed again.
    let build = admin
        .as_ref()
        .map_or_else(|| Arc::new(AdminBuild::not_built()), |admin| admin.build());
    give_the_control_the_build(&mut application, Arc::clone(&build));
    let test_control = application.test_control();
    let pool = application.pool.clone();
    // Shared with the routes from here on, after which nothing more is registered with it.
    let mediator = Arc::new(application.mediator);
    // Told by the session cookie, as `server.ts` tells it where it is given no reader of its own.
    let reader = Arc::new(ReaderFromSessions {
        sessions: Arc::clone(&public_pages.signing_in.sessions),
        transactions: Arc::clone(&public_pages.signing_in.transactions),
        mediator: Arc::clone(&mediator),
    });
    // Refused while database access is off, but for an administrator turning it on again, who is
    // told by the session cookie as every reader is. The test control is laid over the site
    // outside this (server.rs), so a scenario that turned access off reaches it to turn it on.
    let maintenance = Maintenance {
        access: Arc::clone(&application.database_access),
        administrators: Arc::clone(&reader) as _,
        also_served: Vec::new(),
        assets: drawn_with,
        administrator_email_address,
        version,
    };
    let serving = Serving {
        mediator,
        clock: application.clock,
        languages,
        reader,
        trusted_proxies,
        errors,
        test_control,
        search_engines_welcome,
        maintenance: Some(maintenance),
        page_requests_a_minute: Some(page_requests_a_minute),
    };
    // Outside everything else, so that every answer of the API names the build, one that failed
    // as well, as the TypeScript site's hook on every answer names it.
    let site = name_the_build(router(serving, routes), build);

    served_or_listed(site, port, Closing { queue, log, pool }).await
}

// The standard output, which is where the log has always gone.
struct StandardOutput;

impl LogFile for StandardOutput {
    fn write(&self, line: &str) {
        // A line that cannot be written has nowhere else to be said.
        let _ = std::io::stdout().lock().write_all(line.as_bytes());
    }
}

// Whether a line is the database driver's own, which says what it does with the database, a
// statement that was slow among it at Warn.
fn the_drivers(metadata: &Metadata<'_>) -> bool {
    metadata.target().starts_with("sqlx")
}

// Every line the site logs, at the level its settings name or worse, written to the standard
// output as the TypeScript site's logger writes it (log_lines.rs), which is where the specs of the
// website alone read what the site said; and a copy of each at Warn or worse kept in the database
// the application's pool connects to, for an administrator to read (`server_log_stream.rs`), as
// `server.ts` keeps one, the entries that are old removed by the application's clock. Answers what
// keeps the copy, which is flushed before the pool is closed.
//
// The driver's own lines go to the standard output and are not copied: the copy is kept by
// statements of the driver's, so a database slow enough for the driver to say so would have every
// batch kept make another to keep. The TypeScript site's driver says nothing, so the copy has none
// of the driver's lines in either site.
fn log_to_standard_output_and_the_database(
    least: Severity,
    application: &Application,
) -> ServerLogStream {
    let clock = Arc::clone(&application.clock);
    let stream = ServerLogStream::new(ServerLogStreamOptions {
        file: Arc::new(StandardOutput),
        table: Arc::new(PostgresLogTable::new(application.pool.clone())),
        now: Arc::new(move || {
            ReadOnlyDate::from_millis(clock().timestamp().as_millisecond())
                .expect("Every moment a clock can read is one the site can hold.")
        }),
        keep_from: Some(Severity::Warn),
        complain: None,
    });
    // When each line was written, by the machine's clock, as the TypeScript site's logger stamps
    // it, and not the clock the test control sets.
    let written: LogClock = Arc::new(|| {
        ReadOnlyDate::from_millis(jiff::Timestamp::now().as_millisecond())
            .expect("Every moment the machine's clock reads is one the site can hold.")
    });
    let copied = stream.clone();
    let site = LogLines::new(
        least,
        Arc::clone(&written),
        Arc::new(move |line: &str| copied.write(line)),
    )
    .with_filter(filter_fn(|metadata| !the_drivers(metadata)));
    let driver = LogLines::new(
        least,
        written,
        Arc::new(|line: &str| StandardOutput.write(line)),
    )
    .with_filter(filter_fn(the_drivers));
    // Installed once, as the site is put together, and by nothing else, so nothing can have
    // installed one before it.
    let _ = tracing::subscriber::set_global_default(
        tracing_subscriber::registry().with(site).with(driver),
    );
    stream
}

// Ends when the process is told to stop, as a deploy tells it and as the specs of the website
// alone stop the site, or is interrupted from the keyboard. A signal left alone would end the
// process where it stands, and a request part of the way through being answered with it.
#[cfg(unix)]
async fn stopped() {
    use tokio::signal::unix::{SignalKind, signal};
    let Ok(mut terminated) = signal(SignalKind::terminate()) else {
        // Without a way to hear the signal, only an interruption stops the site cleanly.
        let _ = tokio::signal::ctrl_c().await;
        return;
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminated.recv() => {}
    }
}

// Elsewhere a process is stopped by being interrupted.
#[cfg(not(unix))]
async fn stopped() {
    let _ = tokio::signal::ctrl_c().await;
}
