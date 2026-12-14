//! Which theme a reader has asked for, and where they are sent back to once they have chosen
//! one. The public pages have no JavaScript, so the choice is made by posting a form, kept in a
//! cookie that the server reads on the way back out, and the form says which page it was posted
//! from.
//!
//! The cookie is read once, as a request arrives (`language_and_theme.feature`), by a layer that
//! keeps what it read in the request's extensions, and the answer's, where [`theme_of`] reads it,
//! so that what answers a failure, which sees only the answer, draws its page in the same theme
//! as the page would have been. The TypeScript site reads the cookie wherever it is asked, since
//! its error handler is handed the request.

use axum::Router;
use axum::extract::Request;
use axum::http::Extensions;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use url::Url;

use crate::cookies::cookie_of;

/// A theme a reader can ask for. System leaves it to what the reader's machine prefers, which
/// is also what a reader who has asked for nothing has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Light, whatever the machine prefers.
    Light,
    /// Dark, whatever the machine prefers.
    Dark,
    /// What the reader's machine prefers.
    #[default]
    System,
}

/// Every theme, in the order they are offered.
pub const THEMES: [Theme; 3] = [Theme::Light, Theme::Dark, Theme::System];

impl Theme {
    /// What the theme is called where it is written down: in a form, in a cookie, and on a page.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }
}

/// The name of the cookie a reader's choice of theme is kept in.
pub const THEME_COOKIE: &str = "theme";

/// What a request's extensions, and its answer's, keep of the theme it is answered in.
#[derive(Debug, Clone, Copy)]
struct Chosen(Theme);

/// The router given, with every request it answers read for the theme its reader chose. A route,
/// a fallback or a router merged or nested after this is not covered, so it is laid once the
/// pages are on the router.
pub fn read_themes<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.layer(from_fn(read_the_theme))
}

async fn read_the_theme(mut request: Request, next: Next) -> Response {
    // System where nothing has been chosen, which is also what a cookie nobody can make sense of
    // means: a preference nobody can read is not a preference.
    let chosen = cookie_of(request.headers(), THEME_COOKIE)
        .and_then(|name| THEMES.into_iter().find(|theme| theme.name() == name))
        .map_or(Chosen(Theme::System), Chosen);
    request.extensions_mut().insert(chosen);
    let mut response = next.run(request).await;
    // Kept on the answer as well, for whatever is laid outside this layer, which sees the answer
    // and not the request this layer handed on.
    response.extensions_mut().insert(chosen);
    response
}

/// The theme the request, or the answer, with `extensions` is drawn in. System where it was
/// never read, as it is where nothing was chosen: unlike a language, the theme has a default
/// that needs nothing the layer is given, and it is what the reader's own machine would show.
#[must_use]
pub fn theme_of(extensions: &Extensions) -> Theme {
    extensions
        .get::<Chosen>()
        .map_or(Theme::System, |Chosen(theme)| *theme)
}

/// An origin that belongs to nobody, for a return to be resolved against.
const NOWHERE: &str = "http://return.invalid";

/// Where to send the reader back to. Only somewhere on this site: anything else is somebody
/// else's idea of where this form should lead, and is answered with the home page. So is a
/// form that says nothing.
///
/// The value is not inspected for bad spellings. It is resolved the way a browser would resolve
/// it, against an origin that belongs to nobody, and kept only if that origin survives. A check
/// that recognises "//host" misses "/\host", which a browser also reads as another host;
/// resolving catches both. It also normalises "/../etc", and the URL parser strips the carriage
/// returns and line feeds that would otherwise let a value smuggle a second header into the
/// Location.
///
/// Resolving alone does not catch every spelling, though. Taking the dots out of "/.//host"
/// leaves the path "//host" with the origin untouched, and it is the path that is sent, which a
/// browser then reads as another host. So what was resolved is judged as well as where it
/// landed. Only two slashes need looking for: under http the parser has already made every
/// backslash in a path a slash.
///
/// # Panics
///
/// Never in practice: only where the origin a return is resolved against is not a URL, which it is.
#[must_use]
pub fn safe_return_path(value: Option<&str>) -> String {
    let home = || "/".to_owned();
    let Some(value) = value else {
        return home();
    };

    let nowhere = Url::parse(NOWHERE).expect("The origin a return is resolved against is a URL.");
    let Ok(resolved) = nowhere.join(value) else {
        return home();
    };
    if resolved.origin() != nowhere.origin() {
        return home();
    }
    if resolved.path().starts_with("//") {
        return home();
    }

    // A query or a fragment that is there and empty is left out, as a browser leaves it out of
    // what it says the search and the hash of an address are, and as the TypeScript site this
    // is converted from therefore does: what signs a reader in compares what comes back here
    // with what it was given.
    let mut path = resolved.path().to_owned();
    for (mark, part) in [('?', resolved.query()), ('#', resolved.fragment())] {
        if let Some(part) = part.filter(|part| !part.is_empty()) {
            path.push(mark);
            path.push_str(part);
        }
    }
    path
}
