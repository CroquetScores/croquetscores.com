//! How the teams of a tournament played by teams stand, counted from the tests asked about: every
//! test in use for the tournament's summary, a group's tests alone for a group's page. One
//! counting for both, so that a group's table and the summary can never come to count a test
//! differently.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use croquetscores_domain::tournaments::competition::value_objects::score::Score;

use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GameKept,
};
use crate::operations::tournaments::its_competitions::outcome_of_match::{
    GameOfMatch, outcome_of_match,
};
use crate::operations::tournaments::public_pages::tournament_of_page::format_of_page;
use crate::operations::tournaments::public_pages::tournament_pages::{
    TeamOfTournamentPage, TournamentOfPage, TournamentPages,
};

/// A test in use, with the games that count: those not archived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestToStand {
    /// Its id, as it is written.
    pub id: String,
    /// Its first team, by its id as it is written.
    pub first_team: String,
    /// Its second team, the same way.
    pub second_team: String,
    /// What each of its matches is the best of.
    pub best_of: u32,
    /// How many matches it is expected to have.
    pub expected_matches: u32,
    /// The slug of its group, nothing where it is in none or its group makes none.
    pub group: Option<String>,
    /// Its games in use, in the test's order of them.
    pub games: Vec<GameKept>,
}

/// What the teams' standings are counted from, of a tournament played by teams.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TeamsToStand {
    /// Every team, archived ones among them, in the tournament's order.
    pub teams: Vec<TeamOfTournamentPage>,
    /// The team each team player plays for, by their ids, archived players among them.
    pub team_of: HashMap<String, String>,
    /// Every test in use, in the tournament's order.
    pub tests: Vec<TestToStand>,
}

/// How one team of a tournament played by teams stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TeamStanding {
    /// What the tournament keeps the team by.
    pub id: String,
    /// What it is called now.
    pub name: String,
    /// What it is known for short as now.
    pub short_name: String,
    /// The tests it has won.
    pub tests_won: i64,
    /// The tests it has lost.
    pub tests_lost: i64,
    /// The tests it has drawn.
    pub tests_drawn: i64,
    /// The matches its players have won, each once it was decided.
    pub matches_won: i64,
    /// The matches its players have lost, each once it was decided.
    pub matches_lost: i64,
    /// The games its players have won.
    pub games_won: i64,
    /// The games its players have lost.
    pub games_lost: i64,
    /// The points its players scored.
    pub hoops_for: i64,
    /// The points scored against its players.
    pub hoops_against: i64,
}

// Each net is written once, since the summary shows it and the ranking compares it, and the two
// must not come to differ.
impl TeamStanding {
    /// The matches it has won less those it has lost.
    #[must_use]
    pub fn net_matches(&self) -> i64 {
        self.matches_won - self.matches_lost
    }

    /// The games it has won less those it has lost.
    #[must_use]
    pub fn net_games(&self) -> i64 {
        self.games_won - self.games_lost
    }

    /// The hoops it has scored less those scored against it.
    #[must_use]
    pub fn net_hoops(&self) -> i64 {
        self.hoops_for - self.hoops_against
    }
}

/// How the teams stand in the tests counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standings {
    /// Each team in use, in the tournament's order.
    pub teams: Vec<TeamStanding>,
    /// Whether any test counted has matches the best of more than 1.
    pub best_of_more_than_one: bool,
    /// The ids of the teams ranked: the more tests won first, then the more matches won, then the
    /// more net games, then the more net hoops, then in the tournament's order. A tournament in
    /// the Interstate Shield format ranks by the more net matches in place of the matches won, and
    /// puts teams still level in order by the tests they won against one another.
    pub ranked: Vec<String>,
    /// Whether the tournament's format has its nets shown and ranks by them.
    pub shows_nets: bool,
}

/// What the teams of `tournament` are counted from, read of the read models: its teams and who
/// plays for each, and its tests in use, each with its games in use.
///
/// # Errors
///
/// The read models' own failure, and a failure naming a test kept with no teams or rules, which
/// is one the read models were made before they were kept.
///
/// # Panics
///
/// Never in practice: only where the games of a competition asked for are not answered, and
/// `CompetitionGames::games_kept_of_each` answers every one.
pub async fn teams_to_stand(
    pages: &dyn TournamentPages,
    games: &dyn CompetitionGames,
    tournament: &TournamentOfPage,
) -> Result<TeamsToStand, Failure> {
    let people = pages.people_of(&tournament.id).await?;
    let team_of = people
        .teams
        .iter()
        .flat_map(|team| {
            team.players
                .iter()
                .map(|player| (player.player_id.clone(), team.id.clone()))
        })
        .collect();
    let mut shapes = pages.competitions_in_use(&tournament.id).await?;
    shapes.retain(|shape| shape.kind == "test");
    let ids: Vec<&str> = shapes.iter().map(|shape| shape.id.as_str()).collect();
    let mut games_of = games.games_kept_of_each(&ids).await?;
    let mut tests = Vec::new();
    for shape in shapes {
        let (Some(first_team), Some(second_team), Some(best_of), Some(expected_matches)) = (
            shape.first_team,
            shape.second_team,
            shape.best_of,
            shape.expected_matches,
        ) else {
            return Err(format!(
                "The test {} has no teams or rules kept: the read models are to be made again.",
                shape.id
            )
            .into());
        };
        let kept = games_of
            .remove(&shape.id)
            .expect("every competition asked for is answered");
        tests.push(TestToStand {
            // Its group as the tournament's section bar says it, so that a group's page and the
            // bar that leads to it cannot come to find a test in different groups.
            group: tournament
                .competitions
                .iter()
                .find(|each| each.id == shape.id)
                .and_then(|each| each.group.as_ref())
                .map(|group| group.slug.clone()),
            id: shape.id,
            first_team,
            second_team,
            best_of,
            expected_matches,
            games: kept
                .games
                .into_iter()
                .filter(|game| !game.archived)
                .collect(),
        });
    }
    Ok(TeamsToStand {
        teams: people.teams,
        team_of,
        tests,
    })
}

// The points of a score as it was typed, which are the digits it begins with.
fn points_of(typed: &str) -> Result<i64, Failure> {
    let points = Score::kept(typed, false).map_err(as_refusal)?.points();
    Ok(i64::try_from(points)?)
}

// The matches decided among `games`, each answered with the team player who won it, or nothing
// where it was shared. Two players meet in one match, whichever of them won its first game, of
// `best_of` games.
fn matches_of(games: &[GameKept], best_of: u32) -> Vec<Option<&str>> {
    let mut pairs: Vec<([&str; 2], Vec<GameOfMatch<'_>>)> = Vec::new();
    for game in games {
        let mut pair = [game.winner.as_str(), game.loser.as_str()];
        pair.sort_unstable();
        let played = GameOfMatch {
            winner: &game.winner,
            drawn: game.drawn,
        };
        match pairs.iter_mut().find(|(each, _)| *each == pair) {
            Some((_, games)) => games.push(played),
            None => pairs.push((pair, vec![played])),
        }
    }
    pairs
        .iter()
        .map(|(pair, played)| outcome_of_match(played, pair[0], pair[1], best_of))
        .filter(|outcome| outcome.decided)
        .map(|outcome| outcome.winner)
        .collect()
}

// The teams ranked: the more tests won first, then the more matches won, then the more net games,
// then the more net hoops, and otherwise as they were, since a sort that keeps the order of equals
// leaves them in the tournament's. By net matches in place of matches won where `shield`, since a
// lost match is then worse than a drawn one, which matches won cannot tell apart; and there, as
// rule 29.13 goes on to, by the tests won among the teams still level.
fn ranking_of(
    teams: &[TeamStanding],
    shield: bool,
    tests_won_by: &[(String, String)],
) -> Vec<String> {
    // What the teams are ranked by, in order: the more of each is the better. One list for both
    // the sort and the test for teams level, so that the two cannot come to rank by different
    // things.
    let key_of = |team: &TeamStanding| {
        [
            team.tests_won,
            if shield {
                team.net_matches()
            } else {
                team.matches_won
            },
            team.net_games(),
            team.net_hoops(),
        ]
    };
    let compare = |one: &&TeamStanding, other: &&TeamStanding| key_of(other).cmp(&key_of(one));
    let mut ranked: Vec<&TeamStanding> = teams.iter().collect();
    ranked.sort_by(compare);
    if shield {
        // Each run of teams level is put in order by the tests they won against one another, and
        // not by those they won against any other team, which the rule does not count. The sort
        // keeps the order of equals, so teams still level keep the tournament's.
        for run in ranked.chunk_by_mut(|one, other| compare(one, other) == Ordering::Equal) {
            let level: HashSet<&str> = run.iter().map(|team| team.id.as_str()).collect();
            let among_them = |team: &TeamStanding| {
                tests_won_by
                    .iter()
                    .filter(|(won, lost)| *won == team.id && level.contains(lost.as_str()))
                    .count()
            };
            run.sort_by_key(|team| std::cmp::Reverse(among_them(team)));
        }
    }
    ranked.into_iter().map(|team| team.id.clone()).collect()
}

/// How the teams of `tournament` stand, counting the tests of `kept` that `counts` says to, and no
/// others.
///
/// # Errors
///
/// A failure naming the tournament where no format was kept, and a score's own code where one
/// kept is no score.
pub fn standings_of(
    tournament: &TournamentOfPage,
    kept: &TeamsToStand,
    counts: impl Fn(&TestToStand) -> bool,
) -> Result<Standings, Failure> {
    let format = format_of_page(tournament)?;
    let team_of = |player: &str| kept.team_of.get(player).map(String::as_str);
    let mut tallies: HashMap<&str, TeamStanding> = kept
        .teams
        .iter()
        .map(|team| {
            (
                team.id.as_str(),
                TeamStanding {
                    id: team.id.clone(),
                    name: team.name.clone(),
                    short_name: team.short_name.clone(),
                    ..TeamStanding::default()
                },
            )
        })
        .collect();
    // Each test that was won, the team that won it then the team that lost it, for breaking a tie
    // by the test played between the teams in it. A drawn test is left out, since it favours
    // neither.
    let mut tests_won_by: Vec<(String, String)> = Vec::new();

    for test in kept.tests.iter().filter(|test| counts(test)) {
        let (first, second) = (test.first_team.as_str(), test.second_team.as_str());
        let (net, hoops) = tally_games(test, &team_of, &mut tallies)?;

        let matches = matches_of(&test.games, test.best_of);
        // A match counts for its teams once it is decided, whether or not the test is; a shared
        // one for neither.
        for winner in matches.iter().flatten() {
            let winners = team_of(winner);
            let losers = if winners == Some(first) {
                second
            } else {
                first
            };
            if let Some(won) = winners.and_then(|team| tallies.get_mut(team)) {
                won.matches_won += 1;
            }
            if let Some(lost) = tallies.get_mut(losers) {
                lost.matches_lost += 1;
            }
        }
        let matches_won = |team: &str| {
            matches
                .iter()
                .flatten()
                .filter(|winner| team_of(winner) == Some(team))
                .count()
        };
        let (first_won, second_won) = (matches_won(first), matches_won(second));
        // Not won, lost or drawn until every match it is expected to have is decided, since until
        // then its result is not known; unless a team has won more than half of them, which the
        // other can no longer match.
        let expected = test.expected_matches as usize;
        if matches.len() < expected && first_won.max(second_won) * 2 <= expected {
            continue;
        }
        if !tallies.contains_key(first) || !tallies.contains_key(second) {
            continue;
        }
        let decided_by = first_won.cmp(&second_won).then_with(|| {
            if tournament.level_tests_drawn {
                Ordering::Equal
            } else {
                net.cmp(&0).then(hoops.cmp(&0))
            }
        });
        let mut tally = |team: &str, count: fn(&mut TeamStanding) -> &mut i64| {
            if let Some(standing) = tallies.get_mut(team) {
                *count(standing) += 1;
            }
        };
        match decided_by {
            Ordering::Equal => {
                tally(first, |team| &mut team.tests_drawn);
                tally(second, |team| &mut team.tests_drawn);
            }
            won => {
                let (winners, losers) = if won == Ordering::Greater {
                    (first, second)
                } else {
                    (second, first)
                };
                tally(winners, |team| &mut team.tests_won);
                tally(losers, |team| &mut team.tests_lost);
                tests_won_by.push((winners.to_owned(), losers.to_owned()));
            }
        }
    }

    let teams: Vec<TeamStanding> = kept
        .teams
        .iter()
        .filter(|team| !team.archived)
        .filter_map(|team| tallies.remove(team.id.as_str()))
        .collect();
    // Shown where the format ranks by them, since a reader not shown a net takes it to be of no
    // account.
    let shows_nets = format.ranks_by_net_matches();
    Ok(Standings {
        best_of_more_than_one: kept
            .tests
            .iter()
            .any(|test| counts(test) && test.best_of > 1),
        ranked: ranking_of(&teams, shows_nets, &tests_won_by),
        teams,
        shows_nets,
    })
}

// Each game of `test` counted for its teams, answering the test's net games and net hoops, the
// first team's less the second's, for deciding it.
fn tally_games<'a>(
    test: &TestToStand,
    team_of: &impl Fn(&str) -> Option<&'a str>,
    tallies: &mut HashMap<&'a str, TeamStanding>,
) -> Result<(i64, i64), Failure> {
    let (first, second) = (test.first_team.as_str(), test.second_team.as_str());
    let (mut net, mut hoops) = (0_i64, 0_i64);
    for game in &test.games {
        let (Some(winner), Some(loser)) = (team_of(&game.winner), team_of(&game.loser)) else {
            continue;
        };
        let winner_points = points_of(&game.winner_score)?;
        let loser_points = points_of(&game.loser_score)?;
        if let Some(won) = tallies.get_mut(winner) {
            won.hoops_for += winner_points;
            won.hoops_against += loser_points;
            won.games_won += i64::from(!game.drawn);
        }
        if let Some(lost) = tallies.get_mut(loser) {
            lost.hoops_for += loser_points;
            lost.hoops_against += winner_points;
            lost.games_lost += i64::from(!game.drawn);
        }
        // The first team's net less the second's, added a side at a time as each team's own is, so
        // that a game one of them played against a team that is not the test's still counts once.
        for (team, sign) in [(winner, 1), (loser, -1)] {
            let side = if team == first {
                1
            } else if team == second {
                -1
            } else {
                continue;
            };
            hoops += side * sign * (winner_points - loser_points);
            net += side * sign * i64::from(!game.drawn);
        }
    }
    Ok((net, hoops))
}
