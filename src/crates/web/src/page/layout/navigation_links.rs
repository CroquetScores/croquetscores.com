//! The shape of every page, in `page/layout.rs`: the links of the site's navigation, and where a
//! page sends a reader who has no scripting.

use crate::writing::escape::escape;
use std::borrow::Cow;

use super::NavigationLink;

// A refresh inside noscript, which a browser acts on only when scripting is off: with it on, the
// reader stays; with it off, they are taken straight to the page that says why, before they have
// filled anything in. Sending them needs no scripting, which is the point: the one thing a page
// cannot do for a reader without scripting is run a script to notice.
pub(super) fn send_away_without_scripting(path: Option<&str>) -> String {
    path.map_or_else(String::new, |path| {
        format!(
            r#"
    <noscript><meta http-equiv="refresh" content="0; url={}" /></noscript>"#,
            escape(path)
        )
    })
}

// The way home is a house and not the word, drawn inline as the magnifying glass is. Its word
// stays in the link, hidden from the eye, so that a screen reader still says "Home" and the link
// is still found by it.
const HOUSE: &str = r#"<svg class="menu-icon" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M3 11.5 12 4l9 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 10.5V20h4.5v-5.5h3V20H18v-9.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

pub(super) const HOME: NavigationLink = NavigationLink {
    href: Cow::Borrowed("/"),
    words: "navigation.home",
    icon: Some(HOUSE),
};

// This year's page, which lists the year's tournaments month by month (year.feature): the home
// page lists only what is being played now or starts soon, and a tournament further off or long
// finished is found on its year's. A word and not a picture, since nothing on the site draws a
// year.
pub(super) fn this_years_tournaments(this_year: i64) -> NavigationLink {
    NavigationLink {
        href: Cow::Owned(format!("/{this_year}")),
        words: "navigation.tournaments",
        icon: None,
    }
}

// After the way home and this year's tournaments, the players and help, for every reader, and the
// way to the admin for a reader who is signed in: the admin shows nothing to anybody else, so
// offering it to them would only send them to sign in. Everything to do with an account is in the
// account menu beside them rather than here, so that the bar carries one item for an account
// however many pages an account has.
const AFTER_THIS_YEAR: [NavigationLink; 2] = [
    NavigationLink {
        href: Cow::Borrowed("/players"),
        words: "tournament.players",
        icon: None,
    },
    NavigationLink {
        href: Cow::Borrowed("/help"),
        words: "navigation.help",
        icon: None,
    },
];

const SIGNED_IN_TOO: NavigationLink = NavigationLink {
    href: Cow::Borrowed("/admin/"),
    words: "navigation.admin",
    icon: None,
};

/// The primary navigation, for a reader signed in or not, with `this_year`'s tournaments.
#[must_use]
pub fn navigation(signed_in: bool, this_year: i64) -> Vec<NavigationLink> {
    let mut links = vec![HOME, this_years_tournaments(this_year)];
    links.extend(AFTER_THIS_YEAR);
    if signed_in {
        links.push(SIGNED_IN_TOO);
    }
    links
}
