//! The site: told its settings by its environment, read by the same loader as every setting of
//! the site (config.rs), and listening on every address of the machine at the port they name. It
//! is what a deployment starts, and what the specs of the website alone start
//! (specs/web/support/running/site.rs).
//!
//! The site is put together by the composition root (server.rs), and what it is served with is
//! chosen here: the pages and routes, the site's files, the admin built into `dist/admin` and the
//! help read from `dist/help`, the sessions that tell who the reader is, the switch for
//! maintenance, the limit on how many pages an address may ask for, a mail server where the
//! settings name one and a folder of files where they do not, the sending of the email queue, the
//! test control where the settings give it a token, and the log, written to the standard output,
//! which on the server the journal keeps and the administrator's Logs page reads back from it.
//!
//! Read from the environment alone, and not from a `.env` beside it: whoever starts this tells
//! it its settings, as the specs of the website alone do, and as a deployment does.

use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use axum::Router;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::logs::server_log::Severity;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::build_version::read_built_version;
use croquetscores_infrastructure::config::{Config, load_config};
use croquetscores_infrastructure::email::file_email_sender::FileEmailSender;
use croquetscores_infrastructure::email::smtp_email_sender::SmtpEmailSender;
use croquetscores_infrastructure::logs::log_lines::{Clock as LogClock, LogLines};
use croquetscores_web::api::moved_from_v0::register_moved_from_v0;
use croquetscores_web::api::site::register_api_site;
use croquetscores_web::api::v1::rate_limit::{Allowances, REQUESTS_A_DAY_WITH_NO_KEY_USUALLY};
use croquetscores_web::api::v1::register_api_v1;
use croquetscores_web::auth::google::{GoogleRoutes, register_google_routes};
use croquetscores_web::discovery::sitemap::register_sitemap;
use croquetscores_web::email::email_queue_sending::{QueueToSend, start_sending};
use croquetscores_web::email::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::help::library::HelpLibrary;
use croquetscores_web::languages::afrikaans::AFRIKAANS;
use croquetscores_web::languages::czech::CZECH;
use croquetscores_web::languages::egyptian::EGYPTIAN;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use croquetscores_web::languages::greek::GREEK;
use croquetscores_web::languages::latvian::LATVIAN;
use croquetscores_web::languages::norwegian::NORWEGIAN;
use croquetscores_web::languages::page_words::Language;
use croquetscores_web::languages::portuguese::PORTUGUESE;
use croquetscores_web::languages::spanish::SPANISH;
use croquetscores_web::languages::swedish::SWEDISH;
use croquetscores_web::languages::test_locale::offered_with;
use croquetscores_web::languages::welsh::WELSH;
use croquetscores_web::programs::route_check::{LIST_ROUTES, routes_of};
use croquetscores_web::public::{PublicPages, register_public_pages};
use croquetscores_web::readers::session::ReaderFromSessions;
use croquetscores_web::requests::anonymous_limit::limit_anonymous_requests;
use croquetscores_web::requests::requested_at::Clock;
use croquetscores_web::serving::admin_page::{
    AdminBuild, AdminPage, name_the_build, read_admin, register_admin,
};
use croquetscores_web::serving::advantage_golf_croquet::AdvantageOffered;
use croquetscores_web::serving::assets::{
    ASSET_REQUESTS_A_MINUTE, Assets, read_assets, register_assets,
};
use croquetscores_web::serving::errors::{ErrorMapping, ServerLogger};
use croquetscores_web::serving::maintenance::Maintenance;
use croquetscores_web::serving::server::{
    Application, Serving, accounts::give_the_accounts_their_operations, accounts::google_routes,
    accounts::signed_links, accounts::signing_in, admin::give_the_admin_its_accounts,
    admin::give_the_admin_its_tournaments, api::give_the_api_its_world_rankings, build_application,
    control::give_the_control_accounts, control::give_the_control_the_build,
    control::give_the_control_tournaments, give_the_site_its_operations,
    pages::make_the_help_searchable, report_failures, repository_root, router, tell_of_outages,
    the_email_queue_to_send,
};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing_subscriber::layer::SubscriberExt;

// Every language the site is written in, English first as the one it falls back to, and
// after them the test locale, which is offered only to a site that has the test control.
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
        // are, and otherwise the help as the build wrote it.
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

// The help made searchable before the site answers anybody, from the pages of the scenarios'
// own where a site that has the test control is told where they are, and otherwise from the
// help as the build wrote it. A failure is told and goes no further: the help is read from
// its files, and the site works without being able to search it.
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
    // site that has the test control is told so.
    let allowances = Arc::new(Allowances::new(
        &config.trusted_proxies,
        config
            .test_requests_a_day_with_no_key
            .unwrap_or(u64::from(REQUESTS_A_DAY_WITH_NO_KEY_USUALLY)),
    ));
    // Whether a competition may be made Advantage, which the API is asked.
    let advantage = AdvantageOffered::new(config.advantage_golf_croquet);
    // The site's files are routes like any other, so that the layers the composition root lays
    // over the routes, the security headers among them, are laid over the files too. What is asked
    // with no session is counted over the help and the API, which are where it is asked.
    let pages = register_public_pages(
        register_api_site(
            register_api_v1(
                register_moved_from_v0(Router::new()),
                allowances,
                advantage,
                Arc::clone(&assets),
            ),
            Arc::clone(&assets),
            &application.database_access,
        ),
        public_pages,
    );
    let pages = match google {
        Some(google) => register_google_routes(pages, google),
        None => pages,
    };
    let pages = register_admin(pages, admin);
    register_assets(
        limit_anonymous_requests(
            register_sitemap(pages, config.search_engines_welcome),
            &config.trusted_proxies,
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
    pool: PgPool,
}

// Whether the site is asked for its routes rather than to serve them.
fn listing_routes() -> bool {
    std::env::args().any(|argument| argument == LIST_ROUTES)
}

// The site served, or its routes listed where it is asked for them instead.
async fn served_or_listed(site: Router, port: u16, closing: Closing) -> ExitCode {
    if listing_routes() {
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
// listens, until it is told to stop; and then the queue's sending stopped, and the pool closed.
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
            return ExitCode::FAILURE;
        }
    };
    // Once the site is listening, so that a site that could not listen sends nothing.
    let sending = closing
        .queue
        .map(|(queue, clock)| start_sending(queue, clock));
    // Served with the address each connection came from, which the limits on the site's files
    // and on pages count by (assets.rs, `requests/page_limit.rs`).
    let served = axum::serve(
        listener,
        site.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(stopped())
    .await;
    // The sending stopped and waited on while the pool is still open, so that a round going as the
    // site stops can finish what it is sending. The pool last, after the server, so that a request
    // still being answered as the site stops has its connection to the end.
    if let Some(sending) = sending {
        sending.stop().await;
    }
    closing.pool.close().await;
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("The server did not stop cleanly: {failure}");
            ExitCode::FAILURE
        }
    }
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
    // Handed to the mail server where the settings name one, and otherwise written to a file: to
    // the folder the specs give a site that has the test control, and otherwise the repository's
    // own.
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

// The application, with the operations every site has, and its log written; or nothing, where it
// could not be put together, having said why on the standard error.
fn put_together(config: Config) -> Option<Application> {
    let least = config.log_level;
    let mut application = match build_application(config) {
        Ok(application) => application,
        Err(failure) => {
            eprintln!("The site could not be put together: {failure}");
            return None;
        }
    };
    // What goes wrong before the application is built is said on the standard error, as it always
    // was, and nothing before then needs the logger.
    log_to_standard_output(least);
    if let Err(refused) = give_the_site_its_operations(&mut application) {
        eprintln!("The site could not be put together: {refused}");
        return None;
    }
    Some(application)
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
    let Some(mut application) = put_together(config) else {
        return ExitCode::FAILURE;
    };

    let assets = match read_assets(&root.join("src").join("assets")) {
        Ok(assets) => Arc::new(assets),
        Err(failure) => {
            eprintln!("The site's files could not be read: {failure}");
            return ExitCode::FAILURE;
        }
    };
    let languages = languages_offered(application.test_control().is_some());
    let (writer, sender) = emails_of(&application, &languages, &root);
    let queue = the_email_queue_to_send(&application, Arc::clone(&writer), Arc::clone(&sender))
        .map(|queue| (queue, Arc::clone(&application.clock)));
    if let Err(refused) = give_the_site_what_sends_email(&mut application, &writer, &sender) {
        eprintln!("The site could not be put together: {refused}");
        return ExitCode::FAILURE;
    }
    let config = &application.config;
    // What the build wrote down, unless the specs say which.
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
            return ExitCode::FAILURE;
        }
    };
    make_the_help_searchable_or_say(&application, &languages, &root).await;
    // The admin as Vite built it into `dist/admin`, where it has been built.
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
            return ExitCode::FAILURE;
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
    // Told by the session cookie, where the site is given no reader of its own.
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
    // as well.
    let site = name_the_build(router(serving, routes), build);

    served_or_listed(site, port, Closing { queue, pool }).await
}

// Every line the site logs, at the level its settings name or worse, written to the standard
// output (log_lines.rs). That is the log: on the server the journal keeps it, in the site's own
// namespace, and the administrator's Logs page and the morning summary read it back from there
// (`journal_server_log.rs`). The specs of the website alone read what the site said from it too.
fn log_to_standard_output(least: Severity) {
    // When each line was written, by the machine's clock, and not the clock the test control
    // sets.
    let written: LogClock = Arc::new(|| {
        ReadOnlyDate::from_millis(jiff::Timestamp::now().as_millisecond())
            .expect("Every moment the machine's clock reads is one the site can hold.")
    });
    let lines = LogLines::new(
        least,
        written,
        Arc::new(|line: &str| {
            // A line that cannot be written has nowhere else to be said.
            let _ = std::io::stdout().lock().write_all(line.as_bytes());
        }),
    );
    // Installed once, as the site is put together, and by nothing else, so nothing can have
    // installed one before it.
    let _ = tracing::subscriber::set_global_default(tracing_subscriber::registry().with(lines));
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
