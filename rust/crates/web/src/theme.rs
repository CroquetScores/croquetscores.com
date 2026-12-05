//! Which theme a reader has asked for, and where they are sent back to once they have chosen
//! one. The public pages have no JavaScript, so the choice is made by posting a form, and the
//! form says which page it was posted from.

use url::Url;

/// A theme a reader can ask for. System leaves it to what the reader's machine prefers, which
/// is also what a reader who has asked for nothing has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    Light,
    Dark,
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
