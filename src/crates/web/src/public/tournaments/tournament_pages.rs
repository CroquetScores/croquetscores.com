//! What the pages of a tournament a reader follows share, whichever of its sections they show: the
//! shell they are drawn in, with the section bar, what they answer an address they have moved on
//! from with, how a player is shown, and how a game is.
//!
//! Notes and Commentary are marked as holding something new to the reader while any note or
//! commentary is one they have not read as it is now, which their browser says (read.rs), on every
//! page of the tournament (notes.feature, commentaries.feature).

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use axum::http::header::LOCATION;
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::PlayerInGame;
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::{
    CompetitionOfTournament, GroupOfTest,
};
use croquetscores_application::operations::tournaments::public_pages::tournament_of_page::TournamentHeading;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::flags::Flags;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::layout::{Frame, Section, Shell, Tournament, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::site_pages::read::{Reads, reads_of};
use crate::readers::reader::{has_password, reader_known, signed_in};
use crate::serving::assets::Assets;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::dates::dated_with_year;
use crate::writing::escape::{encode_uri, escape};
use crate::writing::handicap_shown::handicap_shown;

/// The tournament's sections, by the address it is found at now: Recent, which is its page, then
/// Players, Notes and Commentary, then each of its competitions in use. A tournament played by
/// teams has the same, with Summary after Recent, the place its teams' standing is shown, and its
/// competitions its tests, each said as its teams' short names with "vs" between, as "AUS vs
/// ENG", in the reader's language. A test in a group is not a section of its own: the group is,
/// once, where the first of its tests would be, leading to the group's page, and a tournament with
/// a group has no Summary, each group's page being where its teams' standing is shown. Notes and
/// Commentary are marked as new where any of the tournament's notes or commentaries is one `reads`
/// says the reader has not read as it is now.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn sections_of(
    tournament: &TournamentHeading,
    played_by_teams: bool,
    speaking: &Speaking<'_>,
    reads: &Reads,
) -> Vec<Section> {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let here = format!("/{}", tournament.address);
    let grouped = tournament
        .competitions
        .iter()
        .any(|competition| competition.group.is_some());
    let section = |href: String, label: String| Section {
        href,
        label,
        ..Section::default()
    };
    let mut sections = vec![section(here.clone(), say("tournament.recent"))];
    if played_by_teams && !grouped {
        sections.push(section(
            format!("{here}/summary"),
            say("tournament.summary"),
        ));
    }
    sections.push(section(
        format!("{here}/players"),
        say("tournament.players"),
    ));
    sections.push(Section {
        is_new: reads.notes.any_unread(
            tournament
                .manager_notes
                .iter()
                .map(|note| (note.id.as_str(), note.changed_at)),
        ),
        ..section(format!("{here}/notes"), say("tournament.notes"))
    });
    sections.push(Section {
        is_new: reads.commentaries.any_unread(
            tournament
                .commentaries_changed
                .iter()
                .map(|commentary| (commentary.id.as_str(), commentary.changed_at)),
        ),
        ..section(format!("{here}/commentaries"), say("tournament.commentary"))
    });
    // Each competition in use, a test in a group said as its group, once, where the first of the
    // group's tests is.
    let mut groups_offered = HashSet::new();
    for competition in &tournament.competitions {
        let (href, label) = match &competition.group {
            None => (
                format!("/{}", competition.address),
                competition_named(competition, speaking),
            ),
            Some(group) => {
                if !groups_offered.insert(group.slug.as_str()) {
                    continue;
                }
                (
                    group_address(&tournament.address, &group.slug),
                    group.name.clone(),
                )
            }
        };
        sections.push(Section {
            href,
            label,
            competition: true,
            is_new: false,
        });
    }
    sections
}

/// A year is four digits, the first not a nought, as it is in a tournament's address. An address
/// of a tournament's page with anything else in its place is not one: the year is held to that
/// pattern.
#[must_use]
pub fn is_a_year(written: &str) -> bool {
    let digits = written.as_bytes();
    digits.len() == 4 && digits.iter().all(u8::is_ascii_digit) && digits.first() != Some(&b'0')
}

/// Whether `failure` is a refusal with one of `codes`, which a page answers as not there.
#[must_use]
pub fn refused_as(failure: &Failure, codes: &[&str]) -> bool {
    failure
        .downcast_ref::<Refused>()
        .is_some_and(|refused| codes.contains(&refused.code()))
}

/// Where a page of the tournament asked for at `asked` is to send the reader, if anywhere: on to
/// the same page, `rest` after the tournament's address, where the tournament is found now, for
/// good, so that a link kept from before still works. Encoded, since a slug keeps letters of any
/// script. Nothing where it was asked for where it is.
#[must_use]
pub fn moved_on(tournament: &TournamentHeading, asked: &str, rest: &str) -> Option<Response> {
    if tournament.address == asked {
        return None;
    }
    let location = encode_uri(&format!("/{}{rest}", tournament.address));
    let mut response = StatusCode::MOVED_PERMANENTLY.into_response();
    if let Ok(location) = HeaderValue::from_str(&location) {
        response.headers_mut().insert(LOCATION, location);
    }
    Some(response)
}

/// What a page of a tournament is drawn with besides what it says.
#[derive(Debug, Clone, Copy)]
pub struct TournamentPage<'a> {
    /// What every page of the tournament shows of it.
    pub tournament: &'a TournamentHeading,
    /// Whether it is played by teams, which its section bar is drawn by.
    pub played_by_teams: bool,
    /// The page's title.
    pub title: &'a str,
    /// What the page says of itself for a search result and a link shared, where it says.
    pub description: Option<&'a str>,
    /// Where the section being read leads, as "/2026/ac/spring-open/players".
    pub current_section: &'a str,
}

/// `body` drawn in the shell as a page of the tournament `page` says, for `request`: the
/// tournament in the header, with its subtitle beneath, and its sections in the bar, marked by what
/// the reader's browser says they have read.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn tournament_page_drawn(
    pages: &PublicPages,
    request: &Parts,
    page: &TournamentPage<'_>,
    body: &str,
) -> String {
    tournament_page_drawn_having_read(pages, request, page, body, &reads_of(&request.headers))
}

/// As [`tournament_page_drawn`], with the sections marked by `reads`, for a page that is itself
/// the reading of a note or a commentary, so that the bar is drawn as what the reader has read is
/// once they have read it.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn tournament_page_drawn_having_read(
    pages: &PublicPages,
    request: &Parts,
    page: &TournamentPage<'_>,
    body: &str,
    reads: &Reads,
) -> String {
    let path = request
        .uri
        .path_and_query()
        .map_or(request.uri.path(), |written| written.as_str());
    tournament_page_drawn_at(pages, request, page, body, reads, path)
}

/// As [`tournament_page_drawn_having_read`], with `path` as the address the theme and the
/// language chosen on the page come back to, for a page drawn at an address that is no page to
/// come back to, as a commentary is drawn again where a comment sent to it was refused.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; or where a file it names is not among the site's, as `Assets::url`
/// does. Where the Markdown it draws holds markup that does not begin with a tag, as
/// `markdown_without_html` says, which is never so in practice.
#[must_use]
pub fn tournament_page_drawn_at(
    pages: &PublicPages,
    request: &Parts,
    page: &TournamentPage<'_>,
    body: &str,
    reads: &Reads,
    path: &str,
) -> String {
    let extensions = &request.extensions;
    let speaking = speaking_of(extensions);
    let tournament = page.tournament;
    let sections = sections_of(tournament, page.played_by_teams, &speaking, reads);
    render(
        &pages.assets,
        &Shell {
            title: page.title,
            description: page.description,
            header_title: None,
            tournament: Some(Tournament {
                name: &tournament.name,
                address: &tournament.address,
                subtitle: tournament.subtitle.as_deref(),
            }),
            sections: Some(&sections),
            current_section: Some(page.current_section),
            secondary: None,
            stylesheet: None,
            current_path: None,
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path,
            frame: Frame::Panel,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    )
}

/// A group's Summary and tests, in a row of their own above the page's heading on the group's page
/// and on each of its tests' pages: Summary leading to the group's page, then each test in use,
/// said as the section bar says a test, with the one at `current` marked as the one being read.
/// Named for the group, for a reader who cannot see it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn group_links(
    tournament: &str,
    group: &GroupOfTest,
    tests: &[&CompetitionOfTournament],
    current: &str,
    speaking: &Speaking<'_>,
) -> String {
    let link = |href: &str, label: &str| {
        format!(
            r#"              <li><a class="group-link" href="{}"{}>{}</a></li>"#,
            escape(href),
            if href == current {
                r#" aria-current="page""#
            } else {
                ""
            },
            escape(label)
        )
    };
    let summary = group_address(tournament, &group.slug);
    let mut links = vec![link(
        &summary,
        &speaking.say("tournament.summary", &HashMap::new()),
    )];
    links.extend(tests.iter().map(|test| {
        link(
            &format!("/{}", test.address),
            &competition_named(test, speaking),
        )
    }));
    format!(
        r#"          <nav class="group-links" aria-label="{}">
            <ul>
{}
            </ul>
          </nav>"#,
        escape(&group.name),
        links.join("\n")
    )
}

/// Where a group of the tournament at `tournament` is found, by its slug.
#[must_use]
pub fn group_address(tournament: &str, slug: &str) -> String {
    format!("/{tournament}/groups/{slug}")
}

/// A competition as a tournament's pages say it: by its name, or a test by its two teams' short
/// names, as "AUS vs ENG", since a test is called by them.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn competition_named(competition: &CompetitionOfTournament, speaking: &Speaking<'_>) -> String {
    competition.teams.as_ref().map_or_else(
        || competition.name.clone(),
        |teams| {
            speaking.say(
                "tournament.test",
                &HashMap::from([
                    ("first", teams.first.as_str()),
                    ("second", teams.second.as_str()),
                ]),
            )
        },
    )
}

/// A player as a tournament's pages show them, whoever they are a player of.
#[derive(Debug, Clone, Copy)]
pub struct PlayerShown<'a> {
    /// What the tournament calls them.
    pub name: &'a str,
    /// What they represent, or nothing.
    pub representing: Option<&'a str>,
    /// Their handicap, or nothing.
    pub handicap: Option<&'a str>,
    /// The flag they fly, by its name, or nothing.
    pub flag: Option<&'a str>,
}

impl<'a> From<&'a PlayerInGame> for PlayerShown<'a> {
    fn from(player: &'a PlayerInGame) -> Self {
        Self {
            name: &player.name,
            representing: player.representing.as_deref(),
            handicap: player.handicap.as_deref(),
            flag: player.flag.as_deref(),
        }
    }
}

/// How a player is marked beside their name where a page shows them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Marking<'a> {
    /// Where their name leads, or nothing where it leads nowhere.
    pub href: Option<&'a str>,
    /// Whether they have withdrawn from the competition being shown, which strikes them through.
    /// Said by whoever shows a competition's player, rather than read off the player, so that a
    /// game's players, who are answered with whether they have withdrawn on some pages and not
    /// others, are never marked.
    pub withdrawn: bool,
    /// Whatever goes with the name, already escaped, as a mark that they have withdrawn, kept on
    /// the name's row where the meta-data is put beneath it.
    pub after: &'a str,
}

/// A player as a tournament's pages show them: their name, their handicap and what they represent
/// in brackets, and the flag they fly, named by what it is the flag of. Nothing is left in the
/// place of what they have none of. Each part is marked with `kind` and what it is, as
/// "game-name", so that a page can draw its own.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn player_shown(
    player: PlayerShown<'_>,
    kind: &str,
    speaking: &Speaking<'_>,
    assets: &Assets,
    marking: Marking<'_>,
) -> String {
    let flown = player.flag.and_then(|flag| Flags::there_are().find(flag));
    // One pair of brackets for both, with a comma only between the two there are. Kept in the
    // span that has always held what they represent, so that what styles or reads it need not know
    // there is more in it now.
    let about: Vec<&str> = [player.handicap.map(handicap_shown), player.representing]
        .into_iter()
        .flatten()
        .collect();
    let about = about.join(", ");
    let about = about.trim();
    let marked = if marking.withdrawn {
        " data-withdrawn"
    } else {
        ""
    };
    let name = escape(player.name);
    let shown = marking.href.map_or_else(
        || format!(r#"<span class="{kind}-name"{marked}>{name}</span>"#),
        |href| {
            format!(
                r#"<a class="{kind}-name"{marked} href="{}">{name}</a>"#,
                escape(href)
            )
        },
    );
    let mut meta_data = Vec::new();
    if !about.is_empty() {
        meta_data.push(format!(
            r#"<span class="{kind}-representing">({})</span>"#,
            escape(about)
        ));
    }
    if let Some(flag) = flown {
        meta_data.push(format!(
            r#"<img class="{kind}-flag" src="{}" alt="{}" />"#,
            escape(&assets.url(&format!("images/{}", flag.relative_path()))),
            escape(&speaking.say(&format!("country.{}", flag.name()), &HashMap::new()))
        ));
    }
    // What is known of the player besides their name is one thing to the page, which keeps it
    // whole and moves it as a piece (site.css), so that a line breaks between the name and it,
    // and never inside either.
    let after = marking.after;
    if meta_data.is_empty() {
        format!("{shown}{after}")
    } else {
        format!(
            r#"{shown}{after} <span class="{kind}-meta-data"{marked}>{}</span>"#,
            meta_data.join(" ")
        )
    }
}

/// How long before `now` the moment `then` was, as a reader would say it, already escaped:
/// seconds under a minute, minutes under an hour and hours under a day, each counted down to the
/// whole one, and from a day on the day itself, in UTC as a tournament's days are, with its month
/// named in the reader's language. The day is marked as one, so that what reads a page for its
/// words can tell it from them.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn ago(then: ReadOnlyDate, now: ReadOnlyDate, speaking: &Speaking<'_>) -> String {
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    let seconds = (now.to_millis() - then.to_millis()).div_euclid(1000);
    let counted = |key: &str, count: i64| {
        escape(&speaking.say(key, &HashMap::from([("count", count.to_string().as_str())])))
    };
    if seconds < MINUTE {
        return counted("tournament.ago.seconds", seconds);
    }
    if seconds < HOUR {
        return counted("tournament.ago.minutes", seconds / MINUTE);
    }
    if seconds < DAY {
        let hours = seconds / HOUR;
        return if hours == 1 {
            escape(&speaking.say("tournament.ago.hour", &HashMap::new()))
        } else {
            counted("tournament.ago.hours", hours)
        };
    }
    let written = then.to_iso_string();
    let day = written.get(0..10).unwrap_or_default();
    format!(
        r#"<span class="game-day">{}</span>"#,
        escape(&dated_with_year(day, day, speaking.language.tag))
    )
}

/// A game as a tournament's pages list it.
#[derive(Debug, Clone, Copy)]
pub struct GameShown<'a> {
    /// Who won it, or of a drawn game, who was written first.
    pub winner: &'a PlayerInGame,
    /// The winner's score, as it was typed, as "26tp".
    pub winner_score: &'a str,
    /// Who lost it.
    pub loser: &'a PlayerInGame,
    /// The loser's score, as it was typed.
    pub loser_score: &'a str,
    /// Whether nobody won it.
    pub drawn: bool,
    /// Whether it was played but counts for nothing, so that it is struck through.
    pub withdrawn: bool,
    /// When it was added, or nothing where that was never kept.
    pub added_at: Option<ReadOnlyDate>,
}

/// A game as the pages that list games show it: the winner on one line, with their score and
/// "beat", or "drew with" where it was drawn, and the loser on the next with theirs. Beside the
/// winner is `beside`, already escaped, where there is anything to say there, and beside the loser
/// how long before `now` the game was added. A game is a row of a table where the page lists its
/// games as one, as `as_row` says, and an item of a list otherwise.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn game_shown(
    played: &GameShown<'_>,
    beside: Option<&str>,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
    as_row: bool,
) -> String {
    let nothing = HashMap::new();
    let result = speaking.say(
        if played.drawn {
            "tournament.drewWith"
        } else {
            "tournament.beat"
        },
        &nothing,
    );
    // Struck through, and said to be withdrawn for whatever reads the page aloud, as a block's
    // grid says it.
    let withdrawn = played.withdrawn;
    let marked = if withdrawn { " data-withdrawn" } else { "" };
    let said = if withdrawn {
        format!(
            "              <p class=\"visually-hidden\">{}</p>\n",
            escape(&speaking.say("block.gameWithdrawn", &nothing))
        )
    } else {
        String::new()
    };
    let shown = |player: &PlayerInGame| {
        player_shown(player.into(), "game", speaking, assets, Marking::default())
    };
    let winner = format!(
        r#"<p class="game-line game-winner">{} <span class="game-score">{}</span> <span class="game-result">{}</span></p>"#,
        shown(played.winner),
        escape(played.winner_score),
        escape(&result)
    );
    let loser = format!(
        r#"<p class="game-line game-loser">{} <span class="game-score">{}</span></p>"#,
        shown(played.loser),
        escape(played.loser_score)
    );
    let when = format!(
        r#"<p class="game-beside game-ago">{}</p>"#,
        played
            .added_at
            .map_or_else(String::new, |added_at| ago(added_at, now, speaking))
    );
    if as_row {
        let beside = beside.map_or_else(String::new, |beside| {
            format!(r#"<p class="game-beside game-competition">{beside}</p>"#)
        });
        return format!(
            r#"            <tr class="game"{marked}>
              <td class="game-players">{winner}{beside}{loser}
{said}              </td>
              <td class="game-when">{when}</td>
            </tr>"#
        );
    }
    let mut item = format!("            <li class=\"game\"{marked}>\n              {winner}\n");
    if let Some(beside) = beside {
        let _ = writeln!(
            item,
            r#"              <p class="game-beside game-competition">{beside}</p>"#
        );
    }
    let _ = write!(
        item,
        "              {loser}\n              {when}\n{said}            </li>"
    );
    item
}
