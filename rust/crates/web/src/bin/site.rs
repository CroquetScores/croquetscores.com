//! The Rust site, started as `tsx src/web/server.ts` starts the TypeScript one: told its settings
//! by its environment, read by the same loader as every setting of the Rust site (config.rs), and
//! listening on every address of the machine at the port they name. It is what the specs of the
//! website alone start in place of the TypeScript site, when they are told to (specs/web/support/
//! site.ts), and so far it is no more than they need of it.
//!
//! The site is put together by the composition root (server.rs), and what it is served with is
//! chosen here, as `server.ts` chooses it when it is started directly. Only what the features the
//! Rust site passes need is served: the errors, the security headers, the refusal of changes asked
//! for by another site, the site's files, which an error page names its stylesheet from, the route
//! of the API that errors.feature sends a body it cannot read to, the health check, the sign in
//! page, which unknownHost.feature asks for and signIn.feature signs in on, the sessions it starts,
//! which tell who the reader is and are ended by signing out (session.feature), the pages a reader
//! who cannot sign in asks for a way back in on and sets a new password on
//! (forgotPassword.feature), the page a reader with no password asks for a link to set one on
//! (setPassword.feature), the list of a year's tournaments for apps, with the allowances every
//! request to the public API is counted against, which dayWithNoKey.feature asks for, a line in the
//! log for every request, the robots file and what every
//! answer tells search engines, which
//! searchEngines.feature asks for, the welcome page, which welcome.feature asks for, the choices
//! of theme and of language, which theme.feature and each language's feature ask for, the pages of
//! the help, read from `dist/help`, which helpPages.feature asks for, with
//! those that have addresses of their own, which privacy.feature, termsOfUse.feature and
//! dataDeletionPolicy.feature ask for, the test locale, offered only beside the test control, the
//! sitemap, which sitemap.feature asks for, the home page, with its recent results, its upcoming
//! tournaments and the years there are tournaments in, which home.feature asks for, a year's page
//! and the tournaments of each of its months, which year.feature and yearMonths.feature ask for, a
//! sport's page in a year, which yearSport.feature asks for, the admin built into
//! `dist/admin`, served with what the site says into its page (App.feature), the alerts of what's
//! new on the home page and the admin, with the choices made of them (whatsNew.feature), and the test
//! control, which the specs set the site up through before every scenario, with the accounts and the
//! tournaments it makes for them, their players, blocks and games among them, which the sitemap's
//! and the home page's scenarios are set up with. The rest of what `server.ts` serves comes with
//! the feature that asks it, as the issue that converts them in order says (#1178), and is not
//! stood in for here: the other pages and their routes, the switch for
//! maintenance laid over the site (maintenance.feature), the limit on pages, the email queue and
//! its sending, the copy of the log kept in the database, and an email sent by a mail server,
//! where the Rust site has only the writing of one to a file.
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
use croquetscores_web::route_check::{LIST_ROUTES, routes_of};
use croquetscores_web::server::{
    Application, Serving, build_application, give_the_accounts_their_operations,
    give_the_admin_its_accounts, give_the_admin_its_tournaments, give_the_api_its_world_rankings,
    give_the_control_accounts, give_the_control_the_build, give_the_control_tournaments,
    give_the_site_its_operations, google_routes, make_the_help_searchable, report_failures,
    repository_root, router, signed_links, signing_in, tell_of_outages,
};
use croquetscores_web::session::ReaderFromSessions;
use croquetscores_web::sitemap::register_sitemap;
use croquetscores_web::test_locale::offered_with;
use sqlx::PgPool;
use tokio::net::TcpListener;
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

// Whether the site is asked for its routes rather than to serve them.
fn listing_routes() -> bool {
    std::env::args().any(|argument| argument == LIST_ROUTES)
}

// The site served, or its routes listed where it is asked for them instead.
async fn served_or_listed(site: Router, port: u16, pool: PgPool) -> ExitCode {
    if listing_routes() {
        list_routes(&site, pool).await
    } else {
        serve(site, port, pool).await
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

// The site served on every address of the machine at `port`, until it is told to stop, and then
// `pool` closed.
async fn serve(site: Router, port: u16, pool: PgPool) -> ExitCode {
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
    // Served with the address each connection came from, which the limit on the site's files
    // counts by (assets.rs).
    let served = axum::serve(
        listener,
        site.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(stopped())
    .await;
    // The pool after the server, as `server.ts` ends them, so that a request still being answered
    // as the site stops has its connection to the end.
    pool.close().await;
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

#[tokio::main]
async fn main() -> ExitCode {
    let config = match load_config(&settings_of_the_environment()) {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("{refusal}");
            return ExitCode::FAILURE;
        }
    };
    log_to_standard_output(config.log_level);

    let port = config.port;
    let root = repository_root();
    let mut application = match build_application(config) {
        Ok(application) => application,
        Err(failure) => {
            eprintln!("The site could not be put together: {failure}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(refused) = give_the_site_its_operations(&mut application) {
        eprintln!("The site could not be put together: {refused}");
        return ExitCode::FAILURE;
    }

    let assets = match read_assets(&root.join("assets")) {
        Ok(assets) => Arc::new(assets),
        Err(failure) => {
            eprintln!("The site's files could not be read: {failure}");
            return ExitCode::FAILURE;
        }
    };
    let languages = languages_offered(application.test_control().is_some());
    let (writer, sender) = emails_of(&application, &languages, &root);
    if let Err(refused) = give_the_site_what_sends_email(&mut application, &writer, &sender) {
        eprintln!("The site could not be put together: {refused}");
        return ExitCode::FAILURE;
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
            return ExitCode::FAILURE;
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
            return ExitCode::FAILURE;
        }
    };
    // The page that says the site is down for maintenance is drawn with the site's files too.
    let drawn_with = Arc::clone(&assets);
    let routes = site_routes(&application, &public_pages, google, admin.clone(), assets);
    let trusted_proxies = config.trusted_proxies.clone();
    let search_engines_welcome = config.search_engines_welcome;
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
    };
    // Outside everything else, so that every answer of the API names the build, one that failed
    // as well, as the TypeScript site's hook on every answer names it.
    let site = name_the_build(router(serving, routes), build);

    served_or_listed(site, port, pool).await
}

// Every line the site logs, at the level its settings name or worse, written to the standard
// output as the TypeScript site's logger writes it (log_lines.rs), which is where the specs of the
// website alone read what the site said. Not copied into the database as well, as the TypeScript
// site copies it, since no feature the Rust site passes yet reads the copy.
fn log_to_standard_output(least: Severity) {
    let lines = LogLines::new(
        least,
        Arc::new(|| {
            ReadOnlyDate::from_millis(jiff::Timestamp::now().as_millisecond())
                .expect("Every moment the machine's clock reads is one the site can hold.")
        }),
        Arc::new(|line: &str| {
            // A line that cannot be written has nowhere else to be said.
            let _ = std::io::stdout().lock().write_all(line.as_bytes());
        }),
    );
    // Installed once, as the process begins, so nothing else can have installed one before it.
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
