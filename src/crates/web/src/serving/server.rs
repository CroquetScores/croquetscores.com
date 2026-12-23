//! The composition root (server.feature): where the application is put together, once, and the
//! only file outside the infrastructure that names a concrete implementation (docs/SETUP.md section
//! 7.8).
//!
//! A route knows nothing of the application but the mediator. So the mediator's behaviours, the
//! transactions and the event store are chosen here and nowhere else, and a route is handed the
//! mediator through the router it is put on.
//!
//! What is not here yet is left out until the item that brings it, rather than stood in for: a
//! handler registered with nothing to send it is wiring no scenario holds, so a route brings its
//! handler here with it ([`api::give_the_api_its_operations`]). The parts every request goes
//! through are applied to the router in turn, the way the security headers are ([`router`]). The
//! test control is laid over the router that way too, on a site given a token and on no other. It
//! makes accounts by the commands the pages of accounts send, which are registered on every site
//! ([`accounts::give_the_accounts_their_operations`]), and registers only what nothing but the
//! control sends ([`control::give_the_control_accounts`]). It makes tournaments, with their
//! commentaries and their comments and their teams, by the commands the site's own pages and
//! dialogs send, so it registers none of those itself ([`control::give_the_control_tournaments`]):
//! starting a commentary, changing its title and adding, editing and deleting a comment are
//! registered on every site, since a tournament's public pages send them
//! ([`pages::give_the_notes_and_commentaries_their_operations`]).
//!
//! What judges whoever is registering, and says whether a password has been breached, is chosen
//! here too: the services themselves on a site given no token, and the test control's stand-in on a
//! site given one (`test_control/reader_check.rs`), so that a site with the control never asks
//! Google or Have I Been Pwned. The register page asks the first.
//!
//! The errors are applied (errors.rs), and with them what an error page is drawn from: the website
//! a request is for, the language it is spoken to in, its theme and its reader. Who the reader is
//! is handed in by whatever serves the site ([`Serving`]), which tells it by the sessions
//! (session.rs). So is what tells the administrator of a failure, as [`ErrorMapping`] takes it,
//! since what sends email is chosen with the rest of what the site is served with: the error
//! report, made here from the settings ([`report_failures`]), and the database outage, made here
//! from them too ([`tell_of_outages`]). Each tells the administrator the settings name, from that
//! address, in an email written by the site's email writer and handed straight to whatever sends
//! email, without the queue.
//!
//! The switch for maintenance (maintenance.rs) is laid here, beneath the placing of a request, its
//! language and its theme, and over what knows the reader, where whatever serves the site hands it
//! in ([`Serving`]). The switch it reads is made here, kept where it always has been
//! (`file_database_access.rs`) or where the settings say, and handed to the test control, which
//! turns it off and on.
//!
//! The assets (assets.rs) are not applied here: they count the reader by the address of the
//! connection, which a router has only when it is served from a socket with
//! `into_make_service_with_connect_info::<SocketAddr>()`. The site as a command (src/bin/site.rs)
//! applies them, among the routes this is handed, and serves it that way.
//!
//! The limit on pages (`requests/page_limit.rs`) counts by the address of the connection too, so it
//! is laid here only where whatever serves the site says how many pages an address is allowed
//! ([`Serving::page_requests_a_minute`]), as the site as a command does; a router sent requests in
//! process has no address to count by. It is laid over the routes and their fallback, so that an
//! address nothing answers is counted as a page is, and beneath what knows the reader, since a
//! reader who is signed in is not counted, with the proxies the settings believe and the
//! application's clock.
//!
//! The sending of the email queue (`email_queue_sending.rs`) is not started here: it is started
//! once the site is listening, and stopped as it stops, which only whatever serves the site knows.
//! What it sends is made here ([`the_email_queue_to_send`]), the Postgres queue answering what the
//! sending asks of it, and the site as a command starts it.

// The parts, a module for each.
mod application;
mod event_store;
mod operations;
mod readers;
mod telling;

pub use application::{Application, build_application, build_application_with, repository_root};
pub use event_store::{ApplicationEventStore, SiteEventStore};
pub use operations::{give_the_export_its_operations, give_the_site_its_operations};
pub use telling::{report_failures, tell_of_outages, the_email_queue_to_send};

pub mod accounts;
pub mod admin;
pub mod api;
pub mod control;
pub mod pages;

use std::fmt;
use std::sync::Arc;

use axum::Router;
use croquetscores_application::mediator::Mediator;

use crate::discovery::search_engines::{ask_search_engines, register_robots_file};
use crate::discovery::security_txt::register_security_file;
use crate::discovery::web_app_manifest::link_the_manifest;
use crate::languages::page_words::{Language, speak_to_requests};
use crate::page::page_preview::preview_pages;
use crate::page::theme::read_themes;
use crate::readers::reader::{Reader, know_the_reader};
use crate::requests::answered_to_the_end::answer_to_the_end;
use crate::requests::cross_site::refuse_cross_site;
use crate::requests::log::log_requests;
use crate::requests::page_limit::limit_pages;
use crate::requests::requested_at::{Clock, stamp_requests};
use crate::requests::security_headers::register_security_headers;
use crate::serving::errors::{ErrorMapping, map_errors, not_there, not_there_with_null_characters};
use crate::serving::maintenance::{Maintenance, refuse_while_database_access_is_off};
use crate::serving::site::place_requests;
use crate::test_control::{TestControl, register_test_control};

/// What the site is served with, besides its routes.
///
/// Its `Debug` writes out the proxies it believes and whether search engines are welcome, and
/// leaves out the rest, which are ports and what is built of them.
pub struct Serving {
    /// The one mediator, which each route reaches as the state of the router it is on.
    pub mediator: Arc<Mediator>,
    /// What every request is stamped from.
    pub clock: Clock,
    /// The languages the site offers, the first being the one it falls back to.
    pub languages: Vec<Language>,
    /// Who the reader of a request is.
    pub reader: Arc<dyn Reader>,
    /// The proxies whose word is taken for the host a request was sent to
    /// (`requests/trusted_proxy.rs`).
    pub trusted_proxies: Vec<String>,
    /// What a failure is drawn with and told of.
    pub errors: ErrorMapping,
    /// The test control, on a site given a token, and nothing on any other (`test_control.rs`).
    pub test_control: Option<TestControl>,
    /// Whether search engines are welcome on the websites a reader is sent to
    /// (`search_engines.rs`).
    pub search_engines_welcome: bool,
    /// What the site is refused with while database access is off (maintenance.rs), and nothing
    /// for a site put together without it, such as one a feature of the web tier's own lays it
    /// over itself.
    pub maintenance: Option<Maintenance>,
    /// How many pages an address may ask for in a minute (`requests/page_limit.rs`), and nothing
    /// for a site that is not served from a socket, which has no address to count a request by, or
    /// one a feature of the web tier's own lays the limit over itself.
    pub page_requests_a_minute: Option<u32>,
}

impl fmt::Debug for Serving {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Serving")
            .field("trusted_proxies", &self.trusted_proxies)
            .field("search_engines_welcome", &self.search_engines_welcome)
            .finish_non_exhaustive()
    }
}

/// The site as it is served: `routes`, each able to reach the mediator as the state of the router
/// it is on, and nothing else of the application, with an address nothing answers answered as not
/// there. Every request is stamped with the moment the clock read as it arrived
/// (`requests/requested_at.rs`), placed on the website it was sent to (site.rs), spoken to in its
/// language (`languages/page_words.rs`), read for its theme (theme.rs), refused while database
/// access is off but for an administrator turning it on again, before its reader is asked
/// (maintenance.rs), read for its reader (reader.rs), counted against the pages its address may ask
/// for in a minute where `serving` gives an allowance (`requests/page_limit.rs`), and refused where
/// it would change something and came from another site (`requests/cross_site.rs`); every page a
/// reader is sent to is given its canonical link and its preview as it leaves all of those
/// (`page_preview.rs`); every failure is answered as errors.rs says, over all of those, since an
/// error page is drawn with them; every page, an error page included, is given the links to the
/// manifest and to the website's pictures (`web_app_manifest.rs`); every answer, an error page
/// included, tells search engines what they are asked (`search_engines.rs`); the security headers
/// are laid over the whole of it (`requests/security_headers.rs`); and every request is logged as
/// it arrives and once it is answered, over all of that (`requests/log.rs`). The robots file is
/// added to the routes here, since every site served this way has one, as it has the header, and an
/// address holding a null character is answered as not there before any route is asked (errors.rs).
///
/// The test control, where the site has one, is beneath the stamping and over the placing: so
/// that a call to it is stamped as any request is, and what the control sends the application, as
/// it will when it is given tournaments and accounts, is sent with the moment its call arrived,
/// as a page's is. Its failures are answered as any other's. Being over the placing, it is over
/// the refusal of changes from another site too: a call to it carries its token in a header,
/// which no page on another site can make a browser send.
///
/// # Panics
///
/// Where `serving` offers no language, which is a mistake in putting the site together, as
/// `speak_to_requests` says; or where one of its trusted proxies is neither an address nor a range,
/// which the loader of the site's settings refuses before anything is built. And never in practice,
/// where a route it adds is at an address already on the router, as `Router::route` says, and no
/// two of the site's routes share one.
pub fn router(serving: Serving, routes: Router<Arc<Mediator>>) -> Router {
    // An address asked in a way nothing there answers is not there: a method an address
    // does not take says nothing to a reader that "not found" does not.
    let routes =
        register_security_file(register_robots_file(routes, serving.search_engines_welcome))
            .fallback(|| async { not_there() })
            .method_not_allowed_fallback(|| async { not_there() });
    let routes = not_there_with_null_characters(routes).with_state(Arc::clone(&serving.mediator));
    let refusing = refuse_cross_site(routes, &serving.trusted_proxies);
    let limited = match serving.page_requests_a_minute {
        Some(allowance) => limit_pages(
            refusing,
            allowance,
            Arc::clone(&serving.clock),
            &serving.trusted_proxies,
        ),
        None => refusing,
    };
    let known = know_the_reader(limited, serving.reader);
    let read = read_themes(match serving.maintenance {
        Some(maintenance) => refuse_while_database_access_is_off(known, maintenance),
        None => known,
    });
    let placed = preview_pages(place_requests(
        speak_to_requests(read, serving.languages),
        &serving.trusted_proxies,
    ));
    let controlled = match &serving.test_control {
        Some(control) => register_test_control(placed, control, &serving.mediator),
        None => placed,
    };
    let assets = Arc::clone(&serving.errors.assets);
    let mapped = link_the_manifest(map_errors(controlled, serving.errors), assets);
    let asked = ask_search_engines(mapped, serving.search_engines_welcome);
    let headed = register_security_headers(stamp_requests(asked, serving.clock));
    answer_to_the_end(log_requests(headed, &serving.trusted_proxies))
}
