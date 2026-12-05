//! The site's test control (SETUP.md section 8.3): what lets the specs of the website alone set up
//! a site they know only by its address. A site is given it by `TEST_CONTROL_TOKEN`, which it
//! refuses to start with over any database the specs did not make (config.rs), and every call to
//! it carries the token, or is answered exactly as an address that is not there would be.
//!
//! Only what the control's parts share is here so far: the header the token is carried in, and how
//! it is checked. The control itself comes with test_control.feature.

use axum::http::HeaderMap;
use subtle::ConstantTimeEq;

/// The header a call to the test control carries its token in.
pub const TEST_CONTROL_HEADER: &str = "x-test-control";

/// Whether `headers`, those a call came with, carry the token `expected`.
///
/// Carried once: a call with the header twice is refused, whichever of the two is right, as the
/// TypeScript site refuses one, which Node hands over as the two joined into one.
///
/// Compared in a time that does not depend on how much of it is right, so that how long a refusal
/// takes says nothing of the token. Its length is not hidden, as it is not by the TypeScript
/// site's, since a token long enough not to be guessed is not found by knowing how long it is.
#[must_use]
pub fn same_token(headers: &HeaderMap, expected: &str) -> bool {
    let mut carried = headers.get_all(TEST_CONTROL_HEADER).iter();
    match (carried.next(), carried.next()) {
        (Some(given), None) => {
            let given = given.as_bytes();
            let expected = expected.as_bytes();
            given.len() == expected.len() && bool::from(given.ct_eq(expected))
        }
        _ => false,
    }
}
