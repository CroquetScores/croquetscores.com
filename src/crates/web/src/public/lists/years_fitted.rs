//! The rules that fit the years to the window, served as a stylesheet of the site's
//! (`years_fitted.feature`). They depend on how many years there are, so they cannot be in the
//! site's stylesheet, and the page's policy allows no style written into a page
//! (`requests/security_headers.rs`), so a page with years links the rules for its number of them instead.
//!
//! Its address carries a code made from the rules, as the site's own files carry one made from
//! what they hold (`assets.rs`), and for the same reason: by its current code it can never come to
//! mean other rules, and is kept for a year; by any other, or none, it is still served, so that a
//! page held in a browser's cache from a deploy ago is not left with its years unfitted, and kept
//! for a minute.

use std::fmt::Write as _;

use axum::Router;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sha2::{Digest, Sha256};

use crate::serving::assets::{KEPT_FOR_A_MINUTE, KEPT_FOR_A_YEAR};
use crate::serving::errors::not_there;

const YEARS_FITTED_PATH: &str = "/years-fitted/{name}";

/// The most years there are rules for. A page with none links none, and no site has a hundred
/// years of tournaments; beyond it is an address that is not there, so that a program asking for
/// a great many years is given nothing to build.
const MOST_YEARS: u32 = 100;

/// How many bytes of the rules' SHA-256 their code is made of, as many as a file's (`assets.rs`).
const CODE_BYTES: usize = 4;

// What the years are fitted to the window by, with no scripting to measure anything: every tab is
// as wide as every other, since every year is four digits, and so is the drop-down list, so how
// many fit beside it is known from the width of the bar alone. The site's stylesheet shows the
// newest alone, and these rules show each further one once the bar is wide enough for it and the
// drop-down list, and all of them once it is wide enough for them without. In rem, as the
// stylesheet sizes each tab, and with a tenth of one spare, since the bar's own inset is a pixel
// more than a whole number of them. In hundredths of a rem, so that they add up exactly.
const TAB: u32 = 475;
const GAP: u32 = 50;
const EARLIER: u32 = 1200;
const INSETS: u32 = 2 * 150 + 10;

// `hundredths` of a rem, written with no trailing noughts.
fn rem(hundredths: u32) -> String {
    let (whole, part) = (hundredths / 100, hundredths % 100);
    match part {
        0 => format!("{whole}rem"),
        part if part % 10 == 0 => format!("{whole}.{}rem", part / 10),
        part => format!("{whole}.{part:02}rem"),
    }
}

// The rules that fit `count` years to the window.
fn rules(count: u32) -> String {
    let mut rules: Vec<String> = (2..count)
        .map(|at| {
            format!(
                r"@container years (min-width: {}) {{
  .years-fitted .year-tab:nth-child({at}) {{ display: flex; }}
  .years-fitted .years-earlier-list li:nth-child({at}) {{ display: none; }}
}}",
                rem(at * (TAB + GAP) + EARLIER + INSETS)
            )
        })
        .collect();
    rules.push(format!(
        r"@container years (min-width: {}) {{
  .years-fitted .year-tab {{ display: flex; }}
  .years-fitted .years-earlier {{ display: none; }}
}}",
        rem(count * TAB + count.saturating_sub(1) * GAP + INSETS)
    ));
    rules.join("\n") + "\n"
}

fn code_of(rules: &str) -> String {
    Sha256::digest(rules.as_bytes())
        .iter()
        .take(CODE_BYTES)
        .fold(String::new(), |mut code, byte| {
            let _ = write!(code, "{byte:02x}");
            code
        })
}

/// Where the rules that fit `count` years are, by their current code, as
/// "/years-fitted/3.1a2b3c4d.css".
#[must_use]
pub fn years_fitted_address(count: u32) -> String {
    format!("/years-fitted/{count}.{}.css", code_of(&rules(count)))
}

// The number of years `name` asks for, and whether it asks by the rules' current code, or nothing
// where it is not "{count}.css" or "{count}.{code}.css" for a count from 1 to the most. A count is
// written with no leading nought, so that each has one address and not two.
fn asked_of(name: &str) -> Option<(u32, Option<&str>)> {
    let name = name.strip_suffix(".css")?;
    let (written, code) = match name.split_once('.') {
        Some((written, code)) => (written, Some(code)),
        None => (name, None),
    };
    if written.starts_with('0') || !written.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let count: u32 = written.parse().ok()?;
    (1..=MOST_YEARS).contains(&count).then_some((count, code))
}

fn served(name: &str) -> Response {
    let Some((count, code)) = asked_of(name) else {
        return not_there();
    };
    let rules = rules(count);
    let kept = if code == Some(code_of(&rules).as_str()) {
        KEPT_FOR_A_YEAR
    } else {
        KEPT_FOR_A_MINUTE
    };
    (
        [
            (CONTENT_TYPE, "text/css; charset=utf-8"),
            (CACHE_CONTROL, kept),
        ],
        rules,
    )
        .into_response()
}

/// The router given, with the rules for each number of years on it.
///
/// # Panics
///
/// Never in practice: only where the route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_years_fitted<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        YEARS_FITTED_PATH,
        get(|asked: Result<Path<String>, PathRejection>| async move {
            // An address whose escapes are no text names no number of years either.
            match asked {
                Ok(Path(name)) => served(&name),
                Err(_) => not_there(),
            }
        }),
    )
}
