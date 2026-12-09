//! The pages of the public site, which a reader reaches by an address and reads with no scripting,
//! as `src/web/public` is for the TypeScript site. Each arrives here as the features that ask it
//! are converted (#1178).

use std::sync::Arc;

use axum::Router;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::assets::Assets;
use crate::help_library::HelpLibrary;
use crate::language::speaking_of;
use crate::layout::{Frame, Shell, render};
use crate::reader::{has_password, reader_known, signed_in};
use crate::site::{site_name_of, website_of};
use crate::theme::theme_of;

pub mod help;
pub mod language;
pub mod sign_in;
pub mod theme;
pub mod welcome;

/// What a page of the public site is drawn with besides the request: what every page in the shell
/// is drawn with.
pub struct PublicPages {
    /// The site's files, which a page names its stylesheet from.
    pub assets: Arc<Assets>,
    /// Who administers the site, which the footer reports a bug to.
    pub administrator_email_address: String,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
    /// The help the build wrote, which the pages of it with addresses of their own are read from.
    pub help: HelpLibrary,
}

/// The router given, with every page of the public site the Rust site has so far on it, so that
/// a page that arrives is added here and the site as a command is left as it is.
pub fn register_public_pages<S>(router: Router<S>, pages: &Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let router = sign_in::register_sign_in_page(router, Arc::clone(pages));
    let router = welcome::register_welcome_page(router, Arc::clone(pages));
    let router = theme::register_theme_route(router);
    let router = language::register_language_route(router);
    help::register_own_help_pages(router, pages)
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

/// `drawn` sent as a public page is. Like every other public page, it depends on the theme and
/// language cookies and on the languages the browser asks for, and on nothing else; and though it
/// holds nothing a reader typed, it is still drawn for them alone, so it is kept by their browser
/// and by nothing in between.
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
