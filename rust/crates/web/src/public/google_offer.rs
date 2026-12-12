//! The offer to come in with Google, made by the register page and the sign in page alike, and
//! what either may be told when Google did not let the reader in (auth/google.rs), as
//! `googleOffer.ts` is for the TypeScript site.
//!
//! Here rather than with the way to Google, which sends a reader back to those pages and so names
//! them: a page that named the way to Google in turn would have each of the two standing on the
//! other.

use std::fmt;
use std::str::FromStr;

use crate::dialog::{Agreeing, Alternative};

/// Where a reader is sent to Google from.
pub const GOOGLE_PATH: &str = "/auth/google";

/// Which page sent the reader to Google, and so which one to bring them back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentFrom {
    /// The register page.
    Register,
    /// The sign in page.
    SignIn,
}

impl SentFrom {
    /// The page as the way to Google is told it, and as the cookie for the way back keeps it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Register => "register",
            Self::SignIn => "sign-in",
        }
    }
}

/// What refuses to be read as a page that sends a reader to Google.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAPageSendingToGoogle;

impl fmt::Display for NotAPageSendingToGoogle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a page that sends a reader to Google")
    }
}

impl std::error::Error for NotAPageSendingToGoogle {}

impl FromStr for SentFrom {
    type Err = NotAPageSendingToGoogle;

    /// The page `name` names, as the way to Google is told it.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [Self::Register, Self::SignIn]
            .into_iter()
            .find(|page| page.name() == name)
            .ok_or(NotAPageSendingToGoogle)
    }
}

/// The codes the way back from Google sends a reader back with. A page says only these, so that
/// its address cannot be made to put anything else on it.
pub const REFUSALS_FROM_GOOGLE: [&str; 4] = [
    "SignInWithGoogle.EmailAddressNotVerified",
    "SignInWithGoogle.LinkedToAnother",
    "SignInWithGoogle.NameMissing",
    "Google.Unreachable",
];

// Google's own mark, as its sign-in buttons carry it, so that a reader who knows it finds the way
// in without reading. Drawn inline rather than fetched: it is small, it costs no request, and it is
// the page's own markup. Hidden from a screen reader, which has the words beside it.
const GOOGLE_ICON: &str = r##"<svg class="dialog-alternative-icon" viewBox="0 0 48 48" width="18" height="18" aria-hidden="true" focusable="false"><path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/><path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/><path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/><path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/></svg>"##;

/// The offer, going to Google by `href`, which says which page made it, with a box beneath it to
/// tick where the page needs one ticked first.
#[must_use]
pub fn with_google(
    label: String,
    or: String,
    href: String,
    agreeing: Option<Agreeing>,
) -> Alternative {
    Alternative {
        label,
        href,
        icon: GOOGLE_ICON.to_owned(),
        or,
        agreeing,
    }
}

/// The message a page is told to show by the way back from Google, where it is one of the codes
/// it sends back with ([`REFUSALS_FROM_GOOGLE`]), and nothing for anything else.
#[must_use]
pub fn refusal_from_google(given: Option<&str>) -> Option<&'static str> {
    let given = given?;
    REFUSALS_FROM_GOOGLE
        .into_iter()
        .find(|refusal| *refusal == given)
}
