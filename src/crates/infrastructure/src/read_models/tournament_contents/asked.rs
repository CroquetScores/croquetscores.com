//! What is in each tournament, as `read_models/tournament_contents.rs` keeps it: what the
//! public API asks of a tournament and of one of its competitions, read from these tables and the
//! tournaments' read model.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::operations::tournaments::itself::tournament_contents::{
    CompetitionForApps, CompetitionHead, CompetitionOfApps, PlayerForApps, TeamForApps,
    TeamPlayerForApps, TournamentContents as Asked, TournamentForAppsRead,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::by_name;
use sqlx::PgConnection;

use super::TournamentContents;

// Where a competition's page is on the public site. A test has its own part of the tournament's
// address, as its page does.
fn address_of(tournament: &str, kind: &str, slug: &str) -> String {
    let part = if kind == "test" {
        "tests"
    } else {
        "competitions"
    };
    format!("{tournament}/{part}/{slug}")
}

pub(super) fn moment(millis: i64) -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(millis).map_err(as_refusal)?)
}

type TournamentRow = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    bool,
    bool,
    i64,
);

// A player in use: their id, name, world ranking name, handicap, what they represent, and their
// order as the tournament keeps it, which a player added by a build from before it was kept has
// none of.
type PlayerRow = (
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
);

// A tournament's address, and a competition of it where it has the one asked for, with the rounds
// a block is played in, which no other kind keeps.
type CompetitionRow = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<bool>,
    Option<i64>,
    Option<i32>,
);

// Every team's players are read at once and shared out, so that a tournament of many teams is two
// questions of the database rather than one for each team.
async fn teams_for_apps(
    connection: &mut PgConnection,
    tournament: &str,
) -> Result<Vec<TeamForApps>, Failure> {
    let teams: Vec<(String, String, String)> = sqlx::query_as(
        "select team_id, name, short_name from tournament_teams
          where tournament_id = $1 and not archived
          order by position, team_id",
    )
    .bind(tournament)
    .fetch_all(&mut *connection)
    .await?;
    let team_players: Vec<(String, String, String, String)> = sqlx::query_as(
        "select p.player_id, p.team_id, p.name, p.world_ranking_name
           from tournament_team_players p
           join tournament_teams t on t.team_id = p.team_id
          where t.tournament_id = $1 and not p.archived",
    )
    .bind(tournament)
    .fetch_all(&mut *connection)
    .await?;

    Ok(teams
        .into_iter()
        .map(|(id, name, short_name)| {
            let mut players: Vec<TeamPlayerForApps> = team_players
                .iter()
                .filter(|(_, team, _, _)| *team == id)
                .map(|(id, _, name, world_ranking_name)| TeamPlayerForApps {
                    id: id.clone(),
                    name: name.clone(),
                    world_ranking_name: world_ranking_name.clone(),
                })
                .collect();
            players.sort_by(|one, other| by_name(&one.name, &other.name));
            TeamForApps {
                id,
                name,
                short_name,
                players,
            }
        })
        .collect())
}

#[async_trait]
impl Asked for TournamentContents {
    /// The tournament `tournament`, by its id as it is written, of the website `website`, with its
    /// competitions in use, its players and its teams; nothing where there is none there, or it is
    /// archived, and nothing for what is no id at all.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `by_name` does, and it says why it does not.
    async fn tournament(
        &self,
        website: &str,
        tournament: &str,
    ) -> Result<Option<TournamentForAppsRead>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // The days as text, since a day is what is kept, and the moments in milliseconds.
        let row: Option<TournamentRow> = sqlx::query_as(
            "select t.tournament_id, t.name, to_char(t.starts, 'YYYY-MM-DD'),
                    to_char(t.finishes, 'YYYY-MM-DD'), t.country, t.region, t.sport, t.address,
                    t.national, t.international,
                    round(extract(epoch from t.changed_at) * 1000)::bigint
               from tournaments t
              where t.tournament_id = $1 and t.website = $2 and not t.archived",
        )
        .bind(tournament)
        .bind(website)
        .fetch_optional(&mut *connection.get())
        .await?;
        let Some((
            id,
            name,
            starts,
            finishes,
            country,
            region,
            sport,
            address,
            national,
            international,
            changed_at,
        )) = row
        else {
            return Ok(None);
        };

        // A test's name is its teams' short names as they are now, which the view makes. A row
        // with no kind is one the tournaments' read model made that nothing has said what is yet.
        let competitions: Vec<(String, String, String, String, i64)> = sqlx::query_as(
            "select c.competition_id, n.name, c.kind, c.slug,
                    round(extract(epoch from c.changed_at) * 1000)::bigint
               from competitions c
               join competition_names n on n.competition_id = c.competition_id
              where c.tournament_id = $1 and not c.archived and c.kind is not null
              order by c.position, c.competition_id",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        let mut players: Vec<PlayerRow> = sqlx::query_as(
            "select player_id, name, world_ranking_name, trim_scale(handicap)::text,
                    representing, position::bigint
               from tournament_players
              where tournament_id = $1 and not archived",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;

        let competitions = competitions
            .into_iter()
            .map(|(id, name, kind, slug, changed_at)| {
                Ok(CompetitionForApps {
                    address: address_of(&address, &kind, &slug),
                    id,
                    name,
                    kind,
                    changed_at: moment(changed_at)?,
                })
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        // In the tournament's order, with a player kept with none after those kept with one, and
        // by name in the order a reader looks for one in a list where two have the same order,
        // which the tournament never gives but nothing here can rule out. The place is counted
        // among the players in use, so an archived player takes none.
        players.sort_by(|one, other| {
            (one.5.is_none(), one.5)
                .cmp(&(other.5.is_none(), other.5))
                .then_with(|| by_name(&one.1, &other.1))
        });
        let players: Vec<PlayerForApps> = (1..)
            .zip(players)
            .map(
                |(position, (id, name, world_ranking_name, handicap, representing, _))| {
                    PlayerForApps {
                        id,
                        name,
                        world_ranking_name,
                        handicap,
                        representing,
                        position,
                    }
                },
            )
            .collect();
        let teams = teams_for_apps(connection.get(), tournament).await?;

        Ok(Some(TournamentForAppsRead {
            id,
            name,
            starts,
            finishes,
            country,
            region,
            sport,
            address,
            national,
            international,
            changed_at: moment(changed_at)?,
            competitions,
            players,
            teams,
        }))
    }

    /// The competition `competition` of the tournament `tournament` of the website `website`, not
    /// archived, or why there is none.
    async fn competition(
        &self,
        website: &str,
        tournament: &str,
        competition: &str,
    ) -> Result<CompetitionOfApps, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // The tournament first and the competition joined to it, so that a tournament with no such
        // competition is told apart from no tournament at all.
        let row: Option<CompetitionRow> = sqlx::query_as(
            "select t.address, c.competition_id, n.name, c.kind, c.slug, c.archived,
                    round(extract(epoch from c.changed_at) * 1000)::bigint, c.rounds
               from tournaments t
               left join competitions c
                 on c.competition_id = $3 and c.tournament_id = t.tournament_id
               left join competition_names n on n.competition_id = c.competition_id
              where t.tournament_id = $1 and t.website = $2 and not t.archived",
        )
        .bind(tournament)
        .bind(website)
        .bind(competition)
        .fetch_optional(&mut *connection.get())
        .await?;
        let Some((address, id, name, kind, slug, archived, changed_at, rounds)) = row else {
            return Ok(CompetitionOfApps::NoTournament);
        };
        let (Some(id), Some(name), Some(kind), Some(slug), Some(false), Some(changed_at)) =
            (id, name, kind, slug, archived, changed_at)
        else {
            return Ok(CompetitionOfApps::NoCompetition);
        };
        Ok(CompetitionOfApps::Competition {
            address: address_of(&address, &kind, &slug),
            rounds: rounds.and_then(|rounds| u64::try_from(rounds).ok()),
            head: CompetitionHead {
                id,
                name,
                kind,
                changed_at: moment(changed_at)?,
            },
        })
    }
}
