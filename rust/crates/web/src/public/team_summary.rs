//! A tournament played by teams has a summary of how its teams stand, as `teamSummary.ts` draws
//! it for the TypeScript site (teamSummary.feature), at the tournament's address followed by
//! "summary", as the old site's was: one table, a row for each team ranked, said by its name, since
//! the summary is where a reader looks for each team as a whole, and beside it, grouped under
//! Tests, Games and Hoops, the tests it has won, lost and drawn, the games it has won and lost,
//! and its hoops for, against and net; and, where any test has matches the best of more than 1,
//! under Matches after the tests, the matches it has won and lost. A tournament in the Interstate
//! Shield format also shows its net matches and net games, which its rules rank its teams by. Its
//! sections are the tournament's, with Summary marked.
//!
//! A Standard tournament has no summary, any more than a tournament a reader is not sent to has,
//! and nor has one with a test in a group, as the old site's had none: each group's page shows
//! how the teams of that group stand (group.rs). An address the tournament has moved on from leads
//! to the summary where it is now.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_team_summary_of_tournament::{
    PublicTeamSummaryOfTournament, TeamSummaryToRead,
};
use croquetscores_application::operations::tournaments::team_standings::TeamStanding;

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::language::{Speaking, speaking_of};
use crate::numbers::number_in;
use crate::public::PublicPages;
use crate::public::tournament_lists::sent_page;
use crate::public::tournament_pages::{
    TournamentPage, is_a_year, moved_on, refused_as, tournament_page_drawn,
};
use crate::site::website_of;

// The page, by the tournament's year, sport and name. The year is not held to being one by the
// route, as Fastify's pattern holds it, so the page says so itself.
const SUMMARY_PATH: &str = "/{year}/{sport}/{slug}/summary";

// What answers the page as one that is not there.
const NOT_THERE: &[&str] = &[
    "PublicTeamSummaryOfTournament.NoSuchTournament",
    "PublicTeamSummaryOfTournament.NotPlayedByTeams",
];

// A column of the table, with what it says of a team.
struct Column {
    word: &'static str,
    of: fn(&TeamStanding) -> i64,
}

// A group of the table's columns.
struct Group {
    word: &'static str,
    columns: Vec<Column>,
}

// The groups of the table's columns: the tests, then, where any match is more than one game, the
// matches, as the teams are ranked by them after their tests, then the games and the hoops. A
// net of matches and of games comes last in its group where `shows_nets`.
fn groups_of(best_of_more_than_one: bool, shows_nets: bool) -> Vec<Group> {
    let mut groups = vec![Group {
        word: "teamSummary.tests",
        columns: vec![
            Column {
                word: "teamSummary.wins",
                of: |team| team.tests_won,
            },
            Column {
                word: "teamSummary.losses",
                of: |team| team.tests_lost,
            },
            Column {
                word: "teamSummary.draws",
                of: |team| team.tests_drawn,
            },
        ],
    }];
    // A match the best of 1 is its one game, so where every test's are, its matches would only
    // say its games again.
    if best_of_more_than_one {
        let mut columns = vec![
            Column {
                word: "teamSummary.wins",
                of: |team| team.matches_won,
            },
            Column {
                word: "teamSummary.losses",
                of: |team| team.matches_lost,
            },
        ];
        if shows_nets {
            columns.push(Column {
                word: "teamSummary.net",
                of: TeamStanding::net_matches,
            });
        }
        groups.push(Group {
            word: "teamSummary.matches",
            columns,
        });
    }
    let mut games = vec![
        Column {
            word: "teamSummary.wins",
            of: |team| team.games_won,
        },
        Column {
            word: "teamSummary.losses",
            of: |team| team.games_lost,
        },
    ];
    if shows_nets {
        games.push(Column {
            word: "teamSummary.net",
            of: TeamStanding::net_games,
        });
    }
    groups.push(Group {
        word: "teamSummary.games",
        columns: games,
    });
    groups.push(Group {
        word: "teamSummary.hoops",
        columns: vec![
            Column {
                word: "teamSummary.for",
                of: |team| team.hoops_for,
            },
            Column {
                word: "teamSummary.against",
                of: |team| team.hoops_against,
            },
            Column {
                word: "teamSummary.net",
                of: TeamStanding::net_hoops,
            },
        ],
    });
    groups
}

// Where a column begins its group, a thick line parts it from the group before.
fn start_class(starts: bool) -> &'static str {
    if starts { " team-summary-starts" } else { "" }
}

/// How the teams of `asked` stand, as a table whose first heading, above the teams, is `heading`,
/// as the old site's was: the tournament's name on its summary, a group's on the group's page
/// (group.rs). The page is headed by it too, for whatever reads the page aloud, without showing it
/// twice. Each number is written as the reader's language writes one, grouped as the old site
/// grouped a thousand or more, as "1,970".
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn team_summary_table(
    heading: &str,
    asked: &TeamSummaryToRead,
    speaking: &Speaking<'_>,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let groups = groups_of(asked.best_of_more_than_one, asked.shows_nets);
    let columns: Vec<(&Column, bool)> = groups
        .iter()
        .flat_map(|group| {
            group
                .columns
                .iter()
                .enumerate()
                .map(|(at, column)| (column, at == 0))
        })
        .collect();
    let by_id: HashMap<&str, &TeamStanding> = asked
        .teams
        .iter()
        .map(|team| (team.id.as_str(), team))
        .collect();
    let language = speaking.language.tag;
    let rows: Vec<String> = asked
        .ranked
        .iter()
        .filter_map(|id| by_id.get(id.as_str()))
        .map(|team| {
            let numbers: Vec<String> = columns
                .iter()
                .map(|(column, starts)| {
                    format!(
                        r#"                <td class="team-summary-number{}">{}</td>"#,
                        start_class(*starts),
                        escape(&number_in((column.of)(team), language))
                    )
                })
                .collect();
            format!(
                "              <tr>\n                <th scope=\"row\" class=\"team-summary-team\">{}</th>\n{}\n              </tr>",
                escape(&team.name),
                numbers.join("\n")
            )
        })
        .collect();
    let group_headings: Vec<String> = groups
        .iter()
        .map(|group| {
            format!(
                r#"                <th scope="colgroup" colspan="{}" class="team-summary-group team-summary-starts">{}</th>"#,
                group.columns.len(),
                escape(&say(group.word))
            )
        })
        .collect();
    let column_headings: Vec<String> = columns
        .iter()
        .map(|(column, starts)| {
            format!(
                r#"                <th scope="col" class="team-summary-heading{}">{}</th>"#,
                start_class(*starts),
                escape(&say(column.word))
            )
        })
        .collect();
    format!(
        r#"          <h1 id="team-summary-heading" class="visually-hidden">{}</h1>
          <div class="team-summary-scroll" role="region" aria-labelledby="team-summary-heading" tabindex="0">
          <table class="team-summary">
            <thead>
              <tr>
                <th scope="col" class="team-summary-corner" rowspan="2">{}</th>
{}
              </tr>
              <tr>
{}
              </tr>
            </thead>
            <tbody>
{}
            </tbody>
          </table>
          </div>"#,
        escape(heading),
        escape(heading),
        group_headings.join("\n"),
        column_headings.join("\n"),
        rows.join("\n"),
    )
}

/// The router given, with the page on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_team_summary_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    router.route(
        SUMMARY_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String)>, PathRejection>,
                  request: Request| async move {
                let Ok(Path((year, sport, slug))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                team_summary_page(&pages, &mediator, &address, &parts).await
            },
        ),
    )
}

async fn team_summary_page(
    pages: &PublicPages,
    mediator: &Mediator,
    address: &str,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let asked = match mediator
        .query(PublicTeamSummaryOfTournament {
            website: website.host().to_owned(),
            address: address.to_owned(),
        })
        .await
    {
        Ok(asked) => asked,
        Err(failure) if refused_as(&failure, NOT_THERE) => return Ok(not_there()),
        Err(failure) => return Err(Failed(failure)),
    };
    let tournament = &asked.tournament;
    // A tournament with a test in a group has no summary, as the old site's had none: each group's
    // page shows how the teams of that group stand.
    if tournament
        .competitions
        .iter()
        .any(|competition| competition.group.is_some())
    {
        return Ok(not_there());
    }
    if let Some(moved) = moved_on(tournament, address, "/summary") {
        return Ok(moved);
    }
    let speaking = speaking_of(&request.extensions);
    let here = format!("/{}/summary", tournament.address);
    let body = team_summary_table(&tournament.name, &asked, &speaking);
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: true,
            title: &tournament.name,
            description: None,
            current_section: &here,
        },
        &body,
    );
    Ok(sent_page(&request.headers, drawn))
}
