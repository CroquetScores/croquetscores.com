//! Where a reader is sent back to once they have chosen a theme. The public pages have no
//! JavaScript, so the choice is made by posting a form, and the form says which page it was
//! posted from.

use url::Url;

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
