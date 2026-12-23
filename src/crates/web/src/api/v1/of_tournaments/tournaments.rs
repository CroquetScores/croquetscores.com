//! `GET /api/v1/tournaments`: a year's tournaments, for apps (tournaments.feature). The first read
//! of the API, which sets what the others copy: what is asked for in the address, how a page says
//! where the next is, and how an answer says whether it has changed.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::{
    MOST_IN_A_PAGE, TournamentsForApps, TournamentsForAppsPage,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;
use url::form_urlencoded;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{marked, object, or_null, send_conditionally, text};
use crate::api::v1::hrefs::{tournament_href, uri_of};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted, counted};
use crate::api::v1::{refusal, with_headers};
use crate::serving::errors::Failed;
use crate::serving::site::website_of;

// Said of a sport there is not and of a sport of the other website alike, since to an app asking
// this website the two are the same mistake.
const SPORT_NOT_OFFERED: &str = "This website offers no sport with that code.";

// A refusal of what was asked, as the API answers it: its code, the field it is about, and a
// sentence.
struct Refusal {
    code: &'static str,
    field: &'static str,
    message: &'static str,
}

// Every refusal the application makes of what was asked, by its code, and what the API answers it
// with, written once. A number too large to be counted is refused by the application as not whole,
// so the route and the application are one table and cannot say different things of the same
// refusal.
fn answered_as(refused: &str) -> Option<Refusal> {
    let (code, field, message) = match refused {
        "TournamentsForApps.YearNotWhole" => (
            "Tournaments.YearNotWhole",
            "year",
            "The year is a whole number, such as 2026.",
        ),
        "TournamentsForApps.YearOutOfRange" => (
            "Tournaments.YearOutOfRange",
            "year",
            "No tournament starts in that year.",
        ),
        "TournamentsForApps.PageNotWhole" => (
            "Tournaments.PageNotWhole",
            "page",
            "The page is a whole number, from 1.",
        ),
        "TournamentsForApps.PageOutOfRange" => (
            "Tournaments.PageOutOfRange",
            "page",
            "The first page is page 1.",
        ),
        "TournamentsForApps.PageSizeNotWhole" => (
            "Tournaments.PageSizeNotWhole",
            "pageSize",
            "The page size is a whole number, up to 100.",
        ),
        "TournamentsForApps.PageSizeOutOfRange" => (
            "Tournaments.PageSizeOutOfRange",
            "pageSize",
            "A page holds at least one tournament.",
        ),
        // Refused by the route before the application is asked, so no scenario reaches this. It is
        // here so that, should the two ever differ on what a website offers, the answer is still
        // the refusal and not the server failing, which is how issue 1557 was first seen.
        "TournamentFilter.SportNotOffered" => {
            ("Tournaments.SportUnknown", "sport", SPORT_NOT_OFFERED)
        }
        _ => return None,
    };
    Some(Refusal {
        code,
        field,
        message,
    })
}

fn refused_as(refused: &str) -> Response {
    let Refusal {
        code,
        field,
        message,
    } = answered_as(refused).expect("Only a refusal in the table is answered by it.");
    refusal(StatusCode::BAD_REQUEST, code, message, Some(field))
}

fn refused_asked(code: &str, field: &str, message: &str) -> Response {
    refusal(StatusCode::BAD_REQUEST, code, message, Some(field))
}

/// What the address asks, by name. A name given more than once is read as a list, its members
/// joined by commas: a list is never a whole number, a sport or a moment, so it is refused as the
/// text would be.
#[must_use]
pub fn asked_in(query: Option<&str>) -> HashMap<String, String> {
    let mut asked: HashMap<String, String> = HashMap::new();
    for (name, value) in form_urlencoded::parse(query.unwrap_or_default().as_bytes()) {
        asked
            .entry(name.into_owned())
            .and_modify(|before| {
                before.push(',');
                before.push_str(&value);
            })
            .or_insert_with(|| value.into_owned());
    }
    asked
}

/// Whether `written` is a whole number as digits and nothing else, so that "2e3", "0x10" and " 7 "
/// are not read as numbers an app never meant.
#[must_use]
pub fn is_whole_number(written: &str) -> bool {
    let digits = written.strip_prefix('-').unwrap_or(written);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

// The page size where none is asked for: the most a page holds, which is a hundred and so is
// exactly a double.
#[expect(clippy::cast_precision_loss, reason = "a hundred is exactly a double")]
pub(crate) const MOST_ASKED: f64 = MOST_IN_A_PAGE as f64;

// A whole number as JavaScript's `Number` reads it, which is a double: one too large to be counted
// exactly is read as near as a double comes, and the application refuses it as not whole.
pub(crate) fn number_of(written: &str) -> f64 {
    written.parse().unwrap_or(f64::NAN)
}

/// The moment `written` is, written out whole, with its zone, since one without is read in the
/// server's own and would mean something different where the site is run elsewhere: the year, the
/// month and the day, `T`, the hour and the minute, the second and its fraction where they are, and
/// `Z` or an offset. A day there is not, such as the 30th of February, is not a moment, which a
/// date that is only parsed would quietly move to March. Read as JavaScript's `Date.parse` reads
/// it, as the API always has: `T` and `Z` in either case, an hour of 24 where it is the end of the
/// day, and a fraction cut to the millisecond.
#[must_use]
pub fn moment_of(written: &str) -> Option<ReadOnlyDate> {
    let bytes = written.as_bytes();
    let number = |from: usize, to: usize| -> Option<i64> {
        let part = written.get(from..to)?;
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| part.parse().ok())?
    };
    let at = |index: usize| bytes.get(index).copied();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    if at(4) != Some(b'-') || at(7) != Some(b'-') || !matches!(at(10), Some(b'T' | b't')) {
        return None;
    }
    let (hour, minute) = (number(11, 13)?, number(14, 16)?);
    if at(13) != Some(b':') {
        return None;
    }
    let mut next = 16;
    let (mut second, mut fraction) = (0, String::new());
    if at(next) == Some(b':') {
        second = number(17, 19)?;
        next = 19;
        if at(next) == Some(b'.') {
            let digits = bytes[next + 1..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            if digits == 0 {
                return None;
            }
            written[next + 1..next + 1 + digits].clone_into(&mut fraction);
            next += 1 + digits;
        }
    }
    let offset = match &written[next..] {
        "Z" | "z" => 0,
        zone => {
            let sign = match zone.as_bytes().first() {
                Some(b'+') => 1,
                Some(b'-') => -1,
                _ => return None,
            };
            if zone.len() != 6 || zone.as_bytes()[3] != b':' {
                return None;
            }
            let (hours, minutes) = (number(next + 1, next + 3)?, number(next + 4, next + 6)?);
            if hours > 23 || minutes > 59 {
                return None;
            }
            sign * (hours * 60 + minutes)
        }
    };
    // The fraction, cut and not rounded to the millisecond, as JavaScript reads it.
    let milliseconds: i64 = format!("{fraction:0<3}")[..3].parse().ok()?;
    let end_of_day = hour == 24 && minute == 0 && second == 0 && milliseconds == 0;
    if (hour > 23 && !end_of_day) || minute > 59 || second > 59 {
        return None;
    }
    let date = jiff::civil::Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(month).ok()?,
        i8::try_from(day).ok()?,
    )
    .ok()?;
    let midnight = date
        .duration_since(jiff::civil::Date::constant(1970, 1, 1))
        .as_millis();
    let midnight = i64::try_from(midnight).ok()?;
    ReadOnlyDate::from_millis(
        midnight + hour * 3_600_000 + minute * 60_000 + second * 1000 + milliseconds
            - offset * 60_000,
    )
    .ok()
}

/// A year's tournaments, a page at a time. A key that was sent and does not work is refused, since
/// an app that thinks it is sending one needs to be told it is not. Having none is not refused:
/// reading is for anybody, and a key only says whose allowance.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says. Otherwise never in practice: only a refusal the API's table of
/// them names is answered by it.
pub async fn tournaments(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match counted(&mediator, &allowances, &parts, Asks::Read).await {
            Ok(counted) => counted,
            Err(refused) => return refused,
        };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let asked = asked_in(parts.uri.query());
    let answer = match asked_of(&asked, website_of(&parts.extensions)) {
        Err(refused) => refused,
        Ok(query) => {
            match mediator.query(query).await {
                Ok(page) => send_conditionally(&parts.headers, said(&page), page.changed_at),
                // What was asked was written as whole numbers but is out of the range there is,
                // or too large to be one the site can count.
                Err(failure) => match failure.downcast_ref::<Refused>().map(Refused::code) {
                    Some(code) if answered_as(code).is_some() => refused_as(code),
                    // Answered as any failure is, with what the count says of the allowance on it
                    // as on every other answer, since the request was counted.
                    _ => Failed(failure).into_response(),
                },
            }
        }
    };
    with_headers(answer, &headers)
}

// The query `asked` makes of `website`, or the answer that refuses it, each checked in a fixed
// order, so that a request wrong in two ways is always told the same of it.
fn asked_of(
    asked: &HashMap<String, String>,
    website: Website,
) -> Result<TournamentsForApps, Response> {
    let field = |name: &str| asked.get(name).map(String::as_str);
    let year = match field("year") {
        None | Some("") => {
            return Err(refused_asked(
                "Tournaments.YearMissing",
                "year",
                "Say which year, as year=2026.",
            ));
        }
        Some(year) => year,
    };
    if !is_whole_number(year) {
        return Err(refused_as("TournamentsForApps.YearNotWhole"));
    }
    // A sport of the other website is refused as a sport there is not (tournaments.feature). It is
    // refused here, with the sport, rather than left to the application, which would refuse it
    // only after the fields that come after the sport had been checked.
    let sport = field("sport");
    let offered = sports_offered(website.site());
    if sport.is_some_and(|sport| !offered.iter().any(|each| each.code() == sport)) {
        return Err(refused_asked(
            "Tournaments.SportUnknown",
            "sport",
            SPORT_NOT_OFFERED,
        ));
    }
    let changed_since = match field("changedSince") {
        None => None,
        Some(written) => Some(moment_of(written).ok_or_else(|| {
            refused_asked(
                "Tournaments.ChangedSinceNotAMoment",
                "changedSince",
                "changedSince is a moment, written as 2026-03-01T10:00:00Z.",
            )
        })?),
    };
    let page = field("page");
    if page.is_some_and(|page| !is_whole_number(page)) {
        return Err(refused_as("TournamentsForApps.PageNotWhole"));
    }
    let page_size = field("pageSize");
    if page_size.is_some_and(|size| !is_whole_number(size)) {
        return Err(refused_as("TournamentsForApps.PageSizeNotWhole"));
    }
    Ok(TournamentsForApps {
        website: website.host().to_owned(),
        year: number_of(year),
        sport: sport.map(str::to_owned),
        changed_since,
        page: page.map_or(1.0, number_of),
        page_size: page_size.map_or(MOST_ASKED, number_of),
    })
}

// The page as the API says it. Answered unchanged by its mark alone, and not by its date, though
// it says one: a list that has lost a tournament has no newer date to say so by, and a date that
// goes back would have an app keep what is gone. An app asks what changed by `changedSince`.
fn said(page: &TournamentsForAppsPage) -> String {
    let tournaments: Vec<String> = page
        .tournaments
        .iter()
        .map(|each| {
            let tournament = &each.tournament;
            marked(&[
                ("id", text(&tournament.id)),
                ("name", text(&tournament.name)),
                ("starts", text(&tournament.starts)),
                ("finishes", text(&tournament.finishes)),
                ("country", text(&tournament.country)),
                ("region", or_null(tournament.region.as_deref().map(text))),
                ("sport", text(&tournament.sport)),
                ("uri", text(&uri_of(&tournament.address))),
                ("href", text(&tournament_href(&tournament.id))),
                ("national", tournament.national.to_string()),
                ("international", tournament.international.to_string()),
                ("changedAt", text(&each.changed_at.to_iso_string())),
            ])
        })
        .collect();
    object(&[
        ("tournaments", format!("[{}]", tournaments.join(","))),
        ("total", page.total.to_string()),
        ("page", page.page.to_string()),
        ("pageSize", page.page_size.to_string()),
        ("next", or_null(page.next.map(|next| next.to_string()))),
    ])
}
