//! The pages of the public site, which a reader reaches by an address and reads with no scripting,
//! as `src/web/public` is for the TypeScript site. Each arrives here as the features that ask it
//! are converted (#1178).

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use std::fmt;
use std::sync::Arc;

use axum::Router;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{Extensions, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use croquetscores_application::links::Links;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::report_unreachable_service::ReportUnreachableService;
use uuid::Uuid;

use crate::assets::Assets;
use crate::help_library::HelpLibrary;
use crate::language::speaking_of;
use crate::layout::{Frame, Shell, render};
use crate::reader::{has_password, reader_known, signed_in};
use crate::reader_check::ReaderCheck;
use crate::requested_at::RequestedAt;
use crate::session::register_sign_out;
use crate::site::{served_as_of, site_name_of, website_of};
use crate::theme::theme_of;
use crate::web_app_manifest::register_web_app_manifest;

pub mod api_keys;
pub mod block;
pub mod block_summary;
pub mod change_email_address;
pub mod change_name;
pub mod change_password;
pub mod commentaries;
pub mod commentary;
pub mod commentary_forms;
pub mod competition_pages;
pub mod confirm_email_address;
pub mod edit_comment;
pub mod forget_account;
pub mod forgot_password;
pub mod games_sorting;
pub mod google_offer;
pub mod group;
pub mod help;
pub mod help_search_panel;
pub mod home;
pub mod java_script_required;
pub mod knockout;
pub mod language;
pub mod new_confirmation_link;
pub mod note;
pub mod notes;
pub mod order_of_play;
pub mod plain_rankings;
pub mod player;
pub mod players;
pub mod print_pieces;
pub mod profile;
pub mod rankings;
pub mod rankings_text_file;
pub mod rankings_workbook;
pub mod read;
pub mod register;
pub mod registrations_suspended;
pub mod search;
pub mod set_new_password;
pub mod set_password;
pub mod sign_in;
pub mod swiss;
pub mod team_summary;
pub mod terms_of_use;
pub mod test;
pub mod theme;
pub mod tournament;
pub mod tournament_lists;
pub mod tournament_pages;
pub mod tournaments_in_days;
pub mod website_player;
pub mod website_players;
pub mod welcome;
pub mod whats_new;
pub mod year;
pub mod year_sport;

/// What a page of the public site is drawn with besides the request: what every page in the shell
/// is drawn with.
///
/// Its `Debug` writes out what it is told, and leaves out what it asks, which has nothing to show.
pub struct PublicPages {
    /// The site's files, which a page names its stylesheet from.
    pub assets: Arc<Assets>,
    /// Who administers the site, which the footer reports a bug to.
    pub administrator_email_address: String,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
    /// The help the build wrote, which its pages are read from.
    pub help: HelpLibrary,
    /// What judges whoever is registering, and holds the key Google's script is asked for with.
    pub reader_check: Arc<dyn ReaderCheck>,
    /// What reads the signed links the site emails, which a page takes the account a link is for
    /// out of once the link has been judged sound.
    pub links: Arc<dyn Links>,
    /// What signing in keeps besides the account, and counts by.
    pub signing_in: sign_in::SigningIn,
    /// Whether the register page and the sign in page offer the way in by Google, which they do
    /// only where the site has been given Google's credentials: without them there is nothing to
    /// send a reader to Google with, and a button that could only fail is worse than none.
    pub google_offered: bool,
}

impl fmt::Debug for PublicPages {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PublicPages")
            .field("version", &self.version)
            .field("google_offered", &self.google_offered)
            .finish_non_exhaustive()
    }
}

/// The router given, with every page of the public site the Rust site has so far on it, each
/// sending what it is asked to the mediator the router holds, so that a page that arrives is added
/// here and the site as a command is left as it is.
pub fn register_public_pages(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let router = home::register_home_page(router, Arc::clone(pages));
    let router = year::register_year_page(router, pages);
    let router = year_sport::register_year_sport_page(router, pages);
    let router = tournaments_in_days::register_tournaments_in_days_page(router, Arc::clone(pages));
    let router = search::register_search_page(router, Arc::clone(pages));
    let router = website_players::register_website_players_page(router, Arc::clone(pages));
    let router = website_player::register_website_player_page(router, Arc::clone(pages));
    let router = tournament::register_tournament_page(router, Arc::clone(pages));
    let router = players::register_players_page(router, Arc::clone(pages));
    let router = player::register_player_page(router, Arc::clone(pages));
    let router = notes::register_notes_page(router, Arc::clone(pages));
    let router = note::register_note_page(router, Arc::clone(pages));
    let router = commentaries::register_commentaries_page(router, Arc::clone(pages));
    let router = commentary_forms::register_commentary_forms(router, pages);
    let router = commentary::register_commentary_page(router, Arc::clone(pages));
    let router = edit_comment::register_edit_comment_pages(router, pages);
    let router = competition_pages::register_competition_pages(router, pages);
    let router = team_summary::register_team_summary_page(router, Arc::clone(pages));
    let router = group::register_group_page(router, Arc::clone(pages));
    let router = rankings::register_rankings(router, pages);
    let router = sign_in::register_sign_in_page(router, Arc::clone(pages));
    let router = forgot_password::register_forgot_password_page(router, Arc::clone(pages));
    let router = set_new_password::register_set_new_password_page(router, Arc::clone(pages));
    let router = set_password::register_set_password_page(router, Arc::clone(pages));
    let router = profile::register_profile_page(router, Arc::clone(pages));
    let router = change_password::register_change_password_page(router, Arc::clone(pages));
    let router = change_name::register_change_name_page(router, Arc::clone(pages));
    let router =
        change_email_address::register_change_email_address_page(router, Arc::clone(pages));
    let router = forget_account::register_forget_account_page(router, Arc::clone(pages));
    let router = api_keys::register_api_keys_page(router, pages);
    let router = register_sign_out(
        router,
        Arc::clone(&pages.signing_in.sessions),
        Arc::clone(&pages.signing_in.transactions),
    );
    let router = register::register_register_page(router, Arc::clone(pages));
    let router =
        java_script_required::register_java_script_required_page(router, Arc::clone(pages));
    let router =
        registrations_suspended::register_registrations_suspended_page(router, Arc::clone(pages));
    let router =
        confirm_email_address::register_confirm_email_address_page(router, Arc::clone(pages));
    let router =
        new_confirmation_link::register_new_confirmation_link_page(router, Arc::clone(pages));
    let router = welcome::register_welcome_page(router, Arc::clone(pages));
    let router = theme::register_theme_route(router);
    let router = register_web_app_manifest(router, Arc::clone(&pages.assets));
    let router = whats_new::register_whats_new_route(router, Arc::clone(pages));
    let router = language::register_language_route(router);
    help::register_help_pages(router, pages)
}

/// A page that only says something, `body` under `title`, drawn in the shell's white panel for
/// the request with `extensions` at `path`, and sent as every public page is.
fn words_in_the_shell(
    pages: &PublicPages,
    extensions: &Extensions,
    path: &str,
    title: &str,
    body: &str,
) -> Response {
    let drawn = render(
        &pages.assets,
        &Shell {
            title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: None,
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path,
            frame: Frame::Panel,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    sent_as_a_page(drawn)
}

/// `drawn` sent as a public page is. Like every other public page, it depends on its address, on
/// the theme and language cookies and on the languages the browser asks for, and on nothing else;
/// and it is drawn for the reader alone, so it is kept by their browser and by nothing in between.
/// Most hold nothing a reader typed, and are kept so all the same; the first page of the help
/// holds the question sent by its form, and the pages that answer it, which are the reader's own.
fn sent_as_a_page(drawn: String) -> Response {
    (
        StatusCode::OK,
        [
            (CACHE_CONTROL, "private, no-cache"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

/// An id made afresh, in the shape a form is given one: the request id a form carries in the address
/// it is sent to, so that a form sent twice, pressed twice or gone back to and sent again, is
/// carried out once.
pub(crate) fn minted_request_id() -> String {
    Uuid::new_v4().to_string()
}

/// The request id the query of `address` gives where it is one a page made, and an id of its own
/// otherwise. The address is anybody's to write, and what is carried out is written down against
/// the id: one of any length would be written down at that length, past what the database will
/// keep in a key, and one in the shape of something else the site writes down, such as the link a
/// new password was set with, could be taken for it. An id that is missing, blank, given twice, or
/// in any other shape is nobody's retry, and the request is carried out as one of its own. The
/// TypeScript site holds it to the same shape, so that the two answer alike.
pub(crate) fn request_id_from(address: &Uri) -> String {
    given_once(address, "request")
        .filter(|given| is_minted(given))
        .unwrap_or_else(minted_request_id)
}

// Whether `given` is in the shape of an id a page was given: hexadecimal digits in groups of eight,
// four, four, four and twelve, joined by hyphens, in either case. The shape the TypeScript site
// holds it to, and no more, so that a brace or a prefix a reader of UUIDs would take is not.
fn is_minted(given: &str) -> bool {
    let groups: Vec<&str> = given.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
            group.len() == length && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

/// The value of the query's field `name` where it is given once. Fastify reads a field given more
/// than once as a list, which a TypeScript page takes as nothing it was given, so it is taken as
/// nothing here too.
pub(crate) fn given_once(address: &Uri, name: &str) -> Option<String> {
    let query = address.query()?;
    let mut given = query.split('&').filter_map(|pair| {
        let (field, value) = pair.split_once('=').unwrap_or((pair, ""));
        (decoded(field) == name).then(|| decoded(value))
    });
    let first = given.next()?;
    given.next().is_none().then_some(first)
}

/// Every field of the query of `address`, in the order it gives them, each decoded as Fastify's
/// reader of queries decodes it, so that a field given more than once is there each time.
pub(crate) fn fields_of(address: &Uri) -> Vec<(String, String)> {
    address
        .query()
        .unwrap_or_default()
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (field, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decoded(field), decoded(value))
        })
        .collect()
}

/// Whether the query's field `name` is given at all, once or more than once, as Fastify reads a
/// field that is there whatever it holds.
pub(crate) fn given_at_all(address: &Uri, name: &str) -> bool {
    address.query().is_some_and(|query| {
        query.split('&').any(|pair| {
            let field = pair.split_once('=').map_or(pair, |(field, _)| field);
            decoded(field) == name
        })
    })
}

// A part of a query as Fastify's reader of queries decodes it: a plus is a space, and the
// escapes are read as UTF-8, and where they cannot all be, the part is kept as it was written
// rather than with what could not be read replaced, as a form's reader would replace it. So
// what a page reads of its address is what the TypeScript site's reads.
fn decoded(part: &str) -> String {
    let spaced = part.replace('+', " ");
    let bytes = spaced.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let escaped = bytes
                .get(at + 1..at + 3)
                .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit))
                .and_then(|hex| std::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok());
            let Some(byte) = escaped else {
                return spaced;
            };
            read.push(byte);
            at += 3;
        } else {
            read.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(read).unwrap_or(spaced)
}

/// What the reader followed, as it reached the site. The whole address rather than the link's own
/// characters, because what reads a link takes the part it signed out of the address by name, and
/// is the only thing that knows how.
pub(crate) fn link_followed(address: &Uri) -> String {
    address
        .path_and_query()
        .map_or_else(|| address.path().to_owned(), ToString::to_string)
}

/// The signed link the address `address` carries, as it was written there, or nothing, as
/// `carriedIn` reads it for the TypeScript site. Read in one place so that the pages a link opens
/// cannot come to disagree about which part of an address is the link.
pub(crate) fn carried_in(address: &Uri) -> Option<&str> {
    let written = address.path_and_query()?.as_str();
    let starts = written
        .match_indices("link=")
        .map(|(at, _)| at)
        .find(|&at| at > 0 && matches!(written.as_bytes()[at - 1], b'?' | b'&'))?;
    let rest = &written[starts + "link=".len()..];
    Some(rest.split('&').next().unwrap_or(rest))
}

/// Tells the administrator that `service`, which a page needed, could not be reached, as
/// `reportUnreachable` does for the TypeScript site: its own request to the application, in its
/// own transaction, because the work that found the service down was refused and recorded nothing.
/// Whatever goes wrong with the telling is logged and not shown: the reader is owed the answer to
/// what they asked, which is that it cannot be done just now, and not an error page about an email
/// they will never see.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says, or where the mediator
/// does, as `Mediator::send` says.
pub(crate) async fn report_unreachable(
    mediator: &Mediator,
    service: &str,
    extensions: &Extensions,
    requested_at: RequestedAt,
) {
    let report = ReportUnreachableService::new(
        service,
        served_as_of(extensions).host(),
        requested_at.moment(),
    );
    if let Err(failure) = mediator.send(report).await {
        tracing::error!("Could not report {service} unreachable: {failure}");
    }
}
