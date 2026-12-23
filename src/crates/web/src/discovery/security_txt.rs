//! The security file, at the address RFC 9116 gives it, which is where whoever finds a problem
//! with the site looks first for where to report it (`security_txt.feature`). It says what
//! `SECURITY.md` says about reporting, and points to it for the rest, rather than saying it all a
//! second time in a place that could come to disagree.

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::routing::get;

/// Where the file is.
const SECURITY_TXT_PATH: &str = "/.well-known/security.txt";

// The date is written here rather than worked out when the file is asked for, since a date that
// moved on by itself would say the file had been looked at when it had not. RFC 9116 asks for it
// to be less than a year away, and the scenarios fail once it is within thirty days, which is when
// the file is to be read again and the date moved on.
const SECURITY_TXT: &str = "\
Contact: https://github.com/CroquetScores/croquetscores.com/security/advisories/new
Contact: mailto:croquetscores@gmail.com
Expires: 2027-11-30T00:00:00.000Z
Policy: https://github.com/CroquetScores/croquetscores.com/blob/main/SECURITY.md
Preferred-Languages: en
";

/// The router given, with the security file at its address.
///
/// # Panics
///
/// Never in practice: only where the route is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_security_file<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        SECURITY_TXT_PATH,
        get(|| async {
            (
                [
                    (
                        CONTENT_TYPE,
                        HeaderValue::from_static("text/plain; charset=utf-8"),
                    ),
                    // A day, so that a changed address is not kept from a finder for long.
                    (
                        CACHE_CONTROL,
                        HeaderValue::from_static("public, max-age=86400"),
                    ),
                ],
                SECURITY_TXT,
            )
                .into_response()
        }),
    )
}
