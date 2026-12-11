//! What the public pages of a tournament show of it that no page's own data says: its header, the
//! competitions its section bar leads to, and who plays in it. It keeps nothing itself: it asks
//! what the tournaments' read model and `TournamentContents` keep, in the request that asks it.
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CompetitionOfTournament, GroupOfTest, TeamsOfTest,
};
use croquetscores_application::operations::tournaments::tournament_pages::{
    CompetitionInUse, CompetitionOfPage, PeopleOfTournament, PlayerOfPage, PlayerOfTournamentPage,
    TeamOfTournamentPage, TeamPlayerOfTournamentPage, TournamentOfPage, TournamentPages as Asked,
};
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentPages {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentPages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentPages")
            .finish_non_exhaustive()
    }
}

impl TournamentPages {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// A test's group as its page says it, with the slug the page is found at made of its name, and so
// never kept beside it to disagree. A name with nothing in it to make a slug from has no group
// page, and says none.
fn group_of(name: Option<String>) -> Option<GroupOfTest> {
    let name = name?;
    let slug = TestGroup::new(&name).ok()??.slug()?.to_string();
    Some(GroupOfTest { name, slug })
}

// A page links to a player by their slug, so a player a reader is sent to without one would link
// to the wrong page: the read models are not whole, and are to be made again. An archived player is
// sent to by nobody, so one without a slug is no reason to refuse the page of everybody else.
fn slug_of(player: &str, slug: Option<String>, archived: bool) -> Result<Option<String>, Failure> {
    match slug {
        None if !archived => Err(format!(
            "The player {player} has no slug kept: the read models are to be made again."
        )
        .into()),
        slug => Ok(slug),
    }
}

type TournamentRow = (
    String,
    String,
    Option<String>,
    String,
    bool,
    String,
    Option<String>,
    String,
    String,
    Option<String>,
    bool,
);

type CompetitionRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

type CompetitionPageRow = (
    String,
    String,
    String,
    Option<i32>,
    Option<i32>,
    Option<String>,
    Option<i32>,
    bool,
    bool,
);

type CompetitionInUseRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<i32>,
    Option<i32>,
);

type EntryPageRow = (
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    bool,
);

#[async_trait]
impl Asked for TournamentPages {
    /// The tournament `id`, as it is written, or nothing where there is none.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn tournament(&self, id: &str) -> Result<Option<TournamentOfPage>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // The days cast to text, since they are kept as dates and a page shows the day as it was
        // given.
        let found: Option<TournamentRow> = sqlx::query_as(
            "select website, name, subtitle, address, archived, sport, country,
                    starts::text, finishes::text, format, level_tests_drawn
               from tournaments where tournament_id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *connection.get())
        .await?;
        let Some((
            website,
            name,
            subtitle,
            address,
            archived,
            sport,
            country,
            starts,
            finishes,
            format,
            level_tests_drawn,
        )) = found
        else {
            return Ok(None);
        };
        // The competitions in use, each with what its section is said as: a test by its teams'
        // short names as they are now, and its group.
        let competitions: Vec<CompetitionRow> = sqlx::query_as(
            "select c.competition_id, n.name, c.kind, c.slug,
                    f.short_name, s.short_name, c.group_name
               from competitions c
               join competition_names n on n.competition_id = c.competition_id
               left join tournament_teams f on f.team_id = c.first_team_id
               left join tournament_teams s on s.team_id = c.second_team_id
              where c.tournament_id = $1 and not c.archived and c.kind is not null
              order by c.position",
        )
        .bind(id)
        .fetch_all(&mut *connection.get())
        .await?;
        let competitions = competitions
            .into_iter()
            .map(|(competition, name, kind, slug, first, second, group)| {
                let test = kind == "test";
                // A test has its own part of the tournament's address, as its page does.
                let part = if test { "tests" } else { "competitions" };
                CompetitionOfTournament {
                    id: competition,
                    name,
                    address: format!("{address}/{part}/{slug}"),
                    teams: test.then(|| TeamsOfTest {
                        first: first.unwrap_or_default(),
                        second: second.unwrap_or_default(),
                    }),
                    group: if test { group_of(group) } else { None },
                }
            })
            .collect();
        Ok(Some(TournamentOfPage {
            id: id.to_owned(),
            website,
            name,
            subtitle,
            address,
            archived,
            sport,
            country: country.unwrap_or_default(),
            starts,
            finishes,
            competitions,
            format,
            level_tests_drawn,
        }))
    }

    /// What the tournament `tournament` calls each of its own players, archived or not, by their
    /// ids as they are written: as a line of a standing names a player, which asks nothing else of
    /// them, so a player kept with no slug is named too.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn names_of_players(&self, tournament: &str) -> Result<HashMap<String, String>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let names: Vec<(String, String)> = sqlx::query_as(
            "select player_id, name from tournament_players where tournament_id = $1",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        Ok(names.into_iter().collect())
    }

    /// Every player of the tournament `tournament`, and of each of its teams, archived or not: an
    /// archived one is not found by a reader but is still named as the opponent in a game that was
    /// played.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn people_of(&self, tournament: &str) -> Result<PeopleOfTournament, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let players: Vec<(
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            bool,
        )> = sqlx::query_as(
            "select player_id, name, world_ranking_name, representing,
                    trim_scale(handicap)::text, flag, slug, archived
               from tournament_players where tournament_id = $1",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        let teams: Vec<(String, String, String, Option<String>, bool)> = sqlx::query_as(
            "select team_id, name, short_name, flag, archived
               from tournament_teams where tournament_id = $1
              order by position",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        let team_players: Vec<(String, String, String, String, Option<String>, bool)> =
            sqlx::query_as(
                "select p.player_id, p.team_id, p.name, p.world_ranking_name, p.slug, p.archived
                   from tournament_team_players p
                   join tournament_teams t on t.team_id = p.team_id
                  where t.tournament_id = $1
                  order by p.position",
            )
            .bind(tournament)
            .fetch_all(&mut *connection.get())
            .await?;
        let players = players
            .into_iter()
            .map(
                |(
                    player_id,
                    name,
                    world_ranking_name,
                    representing,
                    handicap,
                    flag,
                    slug,
                    archived,
                )| {
                    Ok(PlayerOfTournamentPage {
                        slug: slug_of(&player_id, slug, archived)?,
                        player_id,
                        name,
                        world_ranking_name,
                        representing,
                        handicap,
                        flag,
                        archived,
                    })
                },
            )
            .collect::<Result<Vec<_>, Failure>>()?;
        let teams = teams
            .into_iter()
            .map(|(id, name, short_name, flag, archived)| {
                let players = team_players
                    .iter()
                    .filter(|player| player.1 == id)
                    .map(|(player_id, _, name, world_ranking_name, slug, archived)| {
                        Ok(TeamPlayerOfTournamentPage {
                            slug: slug_of(player_id, slug.clone(), *archived)?,
                            player_id: player_id.clone(),
                            name: name.clone(),
                            world_ranking_name: world_ranking_name.clone(),
                            archived: *archived,
                        })
                    })
                    .collect::<Result<Vec<_>, Failure>>()?;
                Ok(TeamOfTournamentPage {
                    id,
                    name,
                    short_name,
                    flag,
                    archived,
                    players,
                })
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        Ok(PeopleOfTournament { players, teams })
    }

    /// Every competition in use of the tournament `tournament`, in the tournament's order.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn competitions_in_use(
        &self,
        tournament: &str,
    ) -> Result<Vec<CompetitionInUse>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let found: Vec<CompetitionInUseRow> = sqlx::query_as(
            "select competition_id, kind, first_team_id, second_team_id, best_of,
                    expected_matches
               from competitions
              where tournament_id = $1 and not archived and kind is not null
              order by position",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        let whole = |count: Option<i32>| count.map(u32::try_from).transpose();
        found
            .into_iter()
            .map(
                |(id, kind, first_team, second_team, best_of, expected_matches)| {
                    // Only a test's teams are stood by these, and a block's best-of is its
                    // page's to say.
                    let test = kind == "test";
                    Ok(CompetitionInUse {
                        id,
                        kind,
                        first_team,
                        second_team,
                        best_of: if test { whole(best_of)? } else { None },
                        expected_matches: if test { whole(expected_matches)? } else { None },
                    })
                },
            )
            .collect()
    }

    /// The competition of the tournament `tournament` found by `slug`, or nothing where it has none
    /// in use: an archived one is none, since a reader is not sent to it.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn competition(
        &self,
        tournament: &str,
        slug: &str,
    ) -> Result<Option<CompetitionOfPage>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let found: Option<CompetitionPageRow> = sqlx::query_as(
            "select c.competition_id, n.name, c.kind, c.best_of, c.rounds, c.tie_break,
                    c.maximum_hoops, c.maximum_hoops_said, c.advantage
               from competitions c
               join competition_names n on n.competition_id = c.competition_id
              where c.tournament_id = $1 and c.slug = $2 and not c.archived
                and c.kind is not null",
        )
        .bind(tournament)
        .bind(slug)
        .fetch_optional(&mut *connection.get())
        .await?;
        let whole = |count: Option<i32>| count.map(u32::try_from).transpose();
        let Some((id, name, kind, best_of, rounds, tie_break, maximum_hoops, said, advantage)) =
            found
        else {
            return Ok(None);
        };
        Ok(Some(CompetitionOfPage {
            id,
            name,
            kind,
            best_of: whole(best_of)?,
            rounds: whole(rounds)?,
            tie_break,
            // Said as none is kept as said, with no most; never said is left to the sport.
            maximum_hoops: if said {
                Some(whole(maximum_hoops)?)
            } else {
                None
            },
            advantage,
        }))
    }

    /// The players entered in the competition `competition`, in its order.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn players_of(&self, competition: &str) -> Result<Vec<PlayerOfPage>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let found: Vec<EntryPageRow> = sqlx::query_as(
            "select e.entry_id, p.player_id, p.name, p.representing,
                    trim_scale(p.handicap)::text, p.flag, p.slug, e.withdrawn
               from competition_entries e
               join tournament_players p on p.player_id = e.tournament_player_id
              where e.competition_id = $1
              order by e.position",
        )
        .bind(competition)
        .fetch_all(&mut *connection.get())
        .await?;
        found
            .into_iter()
            .map(
                |(entry_id, player_id, name, representing, handicap, flag, slug, withdrawn)| {
                    // A page leads to a player by it, so one without it would lead nowhere: the
                    // read models are not whole, and are to be made again.
                    let slug = slug.ok_or_else(|| {
                        format!(
                            "The player {player_id} has no slug kept: the read models are to be made again."
                        )
                    })?;
                    Ok(PlayerOfPage {
                        entry_id,
                        player_id,
                        name,
                        representing,
                        handicap,
                        flag,
                        slug,
                        withdrawn,
                    })
                },
            )
            .collect()
    }
}
