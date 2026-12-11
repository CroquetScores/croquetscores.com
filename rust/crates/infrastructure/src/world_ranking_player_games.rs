//! The games of each world ranking player of a sport, read from what the competitions' and
//! tournaments' read models already keep, as `WorldRankingPlayerGames.ts` reads them for the
//! TypeScript site (`worldRankingPlayerGames.feature` of the API), so nothing is projected for it
//! and nothing is asked of the events.
//!
//! A tournament's players are kept with the id of the world ranking player they are
//! (`ac_world_ranking_id` or `gc_world_ranking_id`, by the sport), which is found by the name the
//! tournament says the rankings know them by and, where two players have it, by who they represent
//! and where the tournament is played (tournament_contents.rs). So a game is a ranking player's
//! where one of its sides has their id, whether or not the competition counts towards the rankings.
//!
//! A side that has no id is nobody's, as a side the rankings' names did not tell apart is: an
//! opponent of that kind is told by their name and with no id.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_application::world_ranking_players::{
    KeptWorldRankingPlayerGame, WorldRankingPlayerGamesKept,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use sqlx::AssertSqlSafe;

use crate::unit_of_work::UnitOfWork;

// Statements here are built with `AssertSqlSafe`, since a table's name cannot be a bound value.
// Every name in one is written out below and chosen by the sport's enum, so nothing a caller or a
// reader typed is ever part of a statement.
const fn table_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_players",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_players",
    }
}

// The column the players' table, a tournament's players and a team's players each keep the world
// ranking player's id in.
const fn identifier_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_id",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_id",
    }
}

/// The games, read on the connection of the request being served.
#[derive(Debug)]
pub struct WorldRankingPlayerGames {
    unit_of_work: Arc<UnitOfWork>,
}

impl WorldRankingPlayerGames {
    /// The games read over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// A game as the statement reads it, its moments in milliseconds: the game, its tournament and its
// competition, whether the player's side is the winner's, the two scores as typed, whether it was
// drawn, archived and withdrawn, when it was added and when it last changed, and the opponent's id
// and name.
type GameRow = (
    String,
    String,
    String,
    bool,
    String,
    String,
    bool,
    bool,
    bool,
    Option<i64>,
    i64,
    Option<String>,
    String,
);

#[async_trait]
impl WorldRankingPlayerGamesKept for WorldRankingPlayerGames {
    /// The games of the player of `sport` the site gave `player_id`, archived and withdrawn ones
    /// too, in the order they were added in, and only those that changed after `changed_since`
    /// where one is given.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn changed_after(
        &self,
        sport: WorldRankingSport,
        player_id: &str,
        changed_since: Option<ReadOnlyDate>,
    ) -> Result<Option<Vec<KeptWorldRankingPlayerGame>>, Failure> {
        let (table, id) = (table_of(sport), identifier_of(sport));
        let mut connection = self.unit_of_work.connection()?;
        let known: Option<(bool,)> = sqlx::query_as(AssertSqlSafe(format!(
            "select true from {table} where {id} = $1"
        )))
        .bind(player_id)
        .fetch_optional(connection.get())
        .await?;
        if known.is_none() {
            return Ok(None);
        }
        // A game names its sides by the id the competition gives a player, or by a team player's
        // id in a test. Only the sides that are this player's are found by their world ranking id,
        // and the other side of each game is looked up by its entry, so that nothing is read of the
        // players who are nobody's concern here.
        //
        // Where both sides of a game are this player's, which two tournament players of one world
        // ranking name can make, the winner's side is the one told of, so that the game is listed
        // once.
        //
        // In the order the games were added, and by nothing else, so that an app that reads them
        // in pages meets a game later than every one it has read. One added before the website
        // kept when has none, and is the oldest.
        //
        // A game of an archived competition or tournament says it is archived and changed when
        // that was done, so that an app that kept it is told it no longer counts. A competition is
        // only given a moment when something changed in it, so that of an archived one is the
        // latest it knows. One restored after is not told again, since nothing marks the moment.
        //
        // The moments are read as milliseconds and the microseconds Postgres keeps are dropped
        // rather than rounded, as the TypeScript site's driver drops them, so that both say the
        // same moment to an app.
        let rows: Vec<GameRow> = sqlx::query_as(AssertSqlSafe(format!(
            "with mine as (
               select e.competition_id, e.entry_id as side_id
                 from tournament_players p
                 join competition_entries e on e.tournament_player_id = p.player_id
                where p.{id} = $1
               union all
               select c.competition_id, t.player_id as side_id
                 from tournament_team_players t
                 join competitions c
                   on t.team_id in (c.first_team_id, c.second_team_id)
                where t.{id} = $1
             ),
             told as (
               select g.*, c.tournament_id,
                      c.archived or t.archived or g.archived as told_archived,
                      greatest(g.changed_at,
                               case when c.archived then c.changed_at end,
                               t.archived_at) as told_changed_at,
                      me.side_id = g.winner_id as is_winner,
                      case when me.side_id = g.winner_id
                           then g.loser_id else g.winner_id end as other_id
                 from mine me
                 join competition_games g
                   on g.competition_id = me.competition_id
                  and me.side_id in (g.winner_id, g.loser_id)
                 join competitions c on c.competition_id = g.competition_id
                 join tournaments t on t.tournament_id = c.tournament_id
                where me.side_id = g.winner_id
                   or not exists (select 1 from mine other
                                   where other.competition_id = g.competition_id
                                     and other.side_id = g.winner_id)
             )
             select told.game_id, told.tournament_id, told.competition_id,
                    told.is_winner, told.winner_score, told.loser_score,
                    told.drawn, told.told_archived, told.withdrawn,
                    floor(extract(epoch from told.added_at) * 1000)::bigint,
                    floor(extract(epoch from told.told_changed_at) * 1000)::bigint,
                    opponent.{id},
                    coalesce(opponent.name, other.name)
               from told
               cross join lateral (
                 select p.{id} as world_ranking_player_id, p.name
                   from competition_entries e
                   join tournament_players p on p.player_id = e.tournament_player_id
                  where e.entry_id = told.other_id
                 union all
                 select t.{id}, t.name
                   from tournament_team_players t
                  where t.player_id = told.other_id
               ) other
               left join {table} opponent
                 on opponent.{id} = other.world_ranking_player_id
              where $2::bigint is null or told.told_changed_at > to_timestamp($2 / 1000.0)
              order by told.added_at nulls first"
        )))
        .bind(player_id)
        .bind(changed_since.map(ReadOnlyDate::to_millis))
        .fetch_all(connection.get())
        .await?;
        let games = rows
            .into_iter()
            .map(
                |(
                    id,
                    tournament_id,
                    competition_id,
                    is_winner,
                    winner_score,
                    loser_score,
                    drawn,
                    archived,
                    withdrawn,
                    added_at,
                    changed_at,
                    opponent_id,
                    opponent_name,
                )| {
                    let (score, opponent_score) = if is_winner {
                        (winner_score, loser_score)
                    } else {
                        (loser_score, winner_score)
                    };
                    Ok::<_, Failure>(KeptWorldRankingPlayerGame {
                        id,
                        tournament_id,
                        competition_id,
                        won: is_winner && !drawn,
                        score,
                        opponent_score,
                        opponent_id,
                        opponent_name,
                        drawn,
                        archived,
                        withdrawn,
                        added_at: added_at.map(ReadOnlyDate::from_millis).transpose()?,
                        changed_at: ReadOnlyDate::from_millis(changed_at)?,
                    })
                },
            )
            .collect::<Result<Vec<_>, Failure>>()?;
        Ok(Some(games))
    }
}
