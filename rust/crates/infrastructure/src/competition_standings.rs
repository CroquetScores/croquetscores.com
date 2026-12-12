//! The standings of each block and Swiss, worked out when the competition changes and kept, so that
//! whatever reads them reads the same rows (competition_standings.feature).
//!
//! It is not a projection of its own. The two read models whose rows the standings are worked out
//! of call it after every event that can change them: the games', for a competition's own events,
//! which say its players, what they carry forward and its games, and the contents', for the
//! tournament's events that say what a block is played as. Worked out afresh each time, from the
//! rows as they are, so that it does not matter which stream is read first, and doing it twice
//! does what once did.
//!
//! The TypeScript site keeps the same rows of the same database the same way, so a competition
//! changed through either site is stood as the other would have stood it.
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::competition_games::{
    Carried, EntryKept, GameKept,
};
use croquetscores_application::operations::tournaments::competition_standings::{
    CompetitionStandings as Asked, StandingRead, StandingsKept,
};
use croquetscores_application::operations::tournaments::standings_of_block::stand_block;
use croquetscores_application::operations::tournaments::standings_of_swiss::stand_swiss;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;

use crate::unit_of_work::UnitOfWork;

// One player's line as the table keeps it. A Swiss keeps no games won and no net games, and a
// player with no place keeps none.
struct Line {
    entry_id: String,
    rank: i32,
    played: i32,
    won: i32,
    games_won: Option<i32>,
    net_games: Option<i32>,
    net_hoops: i32,
    place: Option<i32>,
    shared: bool,
}

// What is worked out of a competition, to be kept.
struct Stood {
    lines: Vec<Line>,
    level_on_matches_won: bool,
}

// What a competition is: its kind, what each match is the best of, and its tie break. Each is
// nothing until the tournament's events have said it.
type Shape = (Option<String>, Option<i32>, Option<String>);

// A competition's id, then what it is.
type ShapeRow = (String, Option<String>, Option<i32>, Option<String>);

// A competition's id, then an entry: its id, the tournament's player, its order, whether it has
// withdrawn, and what it carries forward, as match wins and losses, game wins and losses, and
// hoops for and against.
type EntryRow = (
    String,
    String,
    String,
    i32,
    bool,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
);

// A competition's id, then a game: its id, the winner and their score, the loser and theirs,
// whether it is drawn, archived and withdrawn, and when it last changed and was added. The
// standings are worked out of neither moment, so a game kept with no moment of its last change is
// read as changed at the beginning rather than refused, which would refuse the event being kept.
type GameRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    bool,
    bool,
    i64,
    Option<i64>,
);

const SHAPES: &str = "select competition_id, kind, best_of, tie_break
   from competitions where competition_id = any($1)";
const ENTRIES: &str = "select competition_id, entry_id, tournament_player_id, position, withdrawn,
        coalesce(carry_match_wins, 0), coalesce(carry_match_losses, 0),
        coalesce(carry_game_wins, 0), coalesce(carry_game_losses, 0),
        coalesce(carry_hoops_for, 0), coalesce(carry_hoops_against, 0)
   from competition_entries where competition_id = any($1)
  order by competition_id, position";
const GAMES: &str =
    "select competition_id, game_id, winner_id, winner_score, loser_id, loser_score,
        drawn, archived, withdrawn,
        coalesce(round(extract(epoch from changed_at) * 1000), 0)::bigint,
        round(extract(epoch from added_at) * 1000)::bigint
   from competition_games where competition_id = any($1)
  order by competition_id, position";

// Every line in one statement, since a block has a line a player. A line that comes out as it was
// keeps the moment it had, so that a moment moves only when an event changes that line; any other
// is given the moment of the event, in milliseconds, and no later than now, as a read model's
// moments never are. Written in the order of their ids and not of their ranks, so that two
// requests standing one competition at once take its lines in the same order, and neither waits
// on the other for ever.
const LINES_STOOD: &str = "insert into competition_standings
       (entry_id, rank, played, won, games_won, net_games, net_hoops, place, shared, changed_at)
     select entry_id, rank, played, won, games_won, net_games, net_hoops, place, shared,
            least(to_timestamp($10 / 1000.0), now())
       from unnest($1::text[], $2::int[], $3::int[], $4::int[], $5::int[], $6::int[], $7::int[],
                   $8::int[], $9::boolean[])
            as t(entry_id, rank, played, won, games_won, net_games, net_hoops, place, shared)
      order by entry_id
     on conflict (entry_id) do update
       set rank = excluded.rank, played = excluded.played, won = excluded.won,
           games_won = excluded.games_won, net_games = excluded.net_games,
           net_hoops = excluded.net_hoops, place = excluded.place, shared = excluded.shared,
           changed_at = case
             when competition_standings.changed_at is not null
              and (competition_standings.rank, competition_standings.played,
                   competition_standings.won, competition_standings.games_won,
                   competition_standings.net_games, competition_standings.net_hoops,
                   competition_standings.place, competition_standings.shared)
                  is not distinct from
                  (excluded.rank, excluded.played, excluded.won, excluded.games_won,
                   excluded.net_games, excluded.net_hoops, excluded.place, excluded.shared)
             then competition_standings.changed_at
             else excluded.changed_at end";

// The same lines as a rebuild writes them, into tables it has emptied. The tenth list is the
// competition each line is of, which finds the moment noted for it.
const LINES_MADE: &str = "insert into competition_standings
       (entry_id, rank, played, won, games_won, net_games, net_hoops, place, shared, changed_at)
     select t.entry_id, t.rank, t.played, t.won, t.games_won, t.net_games, t.net_hoops, t.place,
            t.shared, n.at
       from unnest($1::text[], $2::int[], $3::int[], $4::int[], $5::int[], $6::int[], $7::int[],
                   $8::int[], $9::boolean[], $10::text[])
            as t(entry_id, rank, played, won, games_won, net_games, net_hoops, place, shared,
                 competition_id)
       join standings_to_make n on n.competition_id = t.competition_id";

const LINES_GONE: &str = "delete from competition_standings
  where entry_id in (select entry_id from competition_entries where competition_id = any($1))";

// The competitions a rebuild is to stand once every stream is handed over, each with the moment of
// the last event that could change its standings. Kept in the database for the length of the
// transaction a rebuild is, and not in memory, so that the two read models that note them and
// whichever makes them are speaking of the same list without being handed one, and so that a
// rebuild that fails leaves no list behind.
const TO_MAKE: &str = "create temporary table if not exists standings_to_make
    (competition_id text primary key, at timestamptz not null) on commit drop";

// How many competitions a rebuild works out in one reading of their rows.
const COMPETITIONS_TO_A_READING: usize = 300;

fn whole(count: i64) -> Result<i32, Failure> {
    Ok(i32::try_from(count)?)
}

fn moment(millis: i64) -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(millis).map_err(as_refusal)?)
}

// The rows of several competitions, each under its own.
fn by_competition<T>(rows: Vec<(String, T)>) -> HashMap<String, Vec<T>> {
    let mut grouped: HashMap<String, Vec<T>> = HashMap::new();
    for (competition, row) in rows {
        grouped.entry(competition).or_default().push(row);
    }
    grouped
}

fn entries_of(rows: Vec<EntryRow>) -> HashMap<String, Vec<EntryKept>> {
    by_competition(
        rows.into_iter()
            .map(
                |(
                    competition,
                    id,
                    tournament_player_id,
                    order,
                    withdrawn,
                    match_wins,
                    match_losses,
                    game_wins,
                    game_losses,
                    hoops_for,
                    hoops_against,
                )| {
                    let entry = EntryKept {
                        id,
                        tournament_player_id,
                        order: i64::from(order),
                        withdrawn,
                        carried: Carried {
                            match_wins: i64::from(match_wins),
                            match_losses: i64::from(match_losses),
                            game_wins: i64::from(game_wins),
                            game_losses: i64::from(game_losses),
                            hoops_for: i64::from(hoops_for),
                            hoops_against: i64::from(hoops_against),
                        },
                    };
                    (competition, entry)
                },
            )
            .collect(),
    )
}

fn games_of(rows: Vec<GameRow>) -> Result<HashMap<String, Vec<GameKept>>, Failure> {
    let games = rows
        .into_iter()
        .map(
            |(
                competition,
                id,
                winner,
                winner_score,
                loser,
                loser_score,
                drawn,
                archived,
                withdrawn,
                changed_at,
                added_at,
            )| {
                let game = GameKept {
                    id,
                    winner,
                    winner_score,
                    loser,
                    loser_score,
                    drawn,
                    archived,
                    withdrawn,
                    changed_at: moment(changed_at)?,
                    added_at: added_at.map(moment).transpose()?,
                };
                Ok((competition, game))
            },
        )
        .collect::<Result<Vec<_>, Failure>>()?;
    Ok(by_competition(games))
}

// Whether what a competition is says it has standings to keep.
fn has_standings(shape: Option<&Shape>) -> bool {
    matches!(shape, Some((Some(kind), _, _)) if kind == "block" || kind == "swiss")
}

// The standings of a competition of this `shape`, its `entries` and its `games`, or nothing where
// it has none to keep: it is not a block or a Swiss, or it is a block whose rules, which only its
// tournament's events say, are not known yet.
fn standings_of(
    shape: Option<&Shape>,
    entries: &[EntryKept],
    games: &[GameKept],
) -> Result<Option<Stood>, Failure> {
    let Some((Some(kind), best_of, tie_break)) = shape else {
        return Ok(None);
    };
    if kind == "swiss" {
        // Nobody shares a place in a Swiss: the order is the places, of those who have not
        // withdrawn.
        let mut place = 0;
        let mut lines = Vec::with_capacity(entries.len());
        for (rank, standing) in (1..).zip(stand_swiss(entries, games)?) {
            if !standing.withdrawn {
                place += 1;
            }
            lines.push(Line {
                entry_id: standing.entry_id,
                rank,
                played: whole(standing.games_played)?,
                won: whole(standing.games_won)?,
                games_won: None,
                net_games: None,
                net_hoops: whole(standing.net_hoops)?,
                place: (!standing.withdrawn).then_some(place),
                shared: false,
            });
        }
        return Ok(Some(Stood {
            lines,
            level_on_matches_won: false,
        }));
    }
    let (Some(best_of), Some(tie_break)) = (best_of, tie_break) else {
        return Ok(None);
    };
    if kind != "block" {
        return Ok(None);
    }
    let tie_break = TieBreak::from_str(tie_break).map_err(as_refusal)?;
    let stood = stand_block(entries, games, u32::try_from(*best_of)?, tie_break)?;
    let mut lines = Vec::with_capacity(stood.ranked.len());
    for (rank, standing) in (1..).zip(stood.ranked) {
        lines.push(Line {
            entry_id: standing.entry_id,
            rank,
            played: whole(standing.matches_won + standing.matches_lost)?,
            won: whole(standing.matches_won)?,
            games_won: Some(whole(standing.games_won)?),
            net_games: Some(whole(standing.net_games)?),
            net_hoops: whole(standing.net_hoops)?,
            place: standing
                .placing
                .map(|placing| i32::try_from(placing.place))
                .transpose()?,
            shared: standing.placing.is_some_and(|placing| placing.shared),
        });
    }
    Ok(Some(Stood {
        lines,
        level_on_matches_won: stood.level_on_matches_won,
    }))
}

// The lines bound to a statement that writes them, as a list for each column, in the columns'
// order.
fn bound<'a>(
    statement: &'static str,
    lines: &[&Line],
) -> sqlx::query::Query<'a, sqlx::Postgres, sqlx::postgres::PgArguments> {
    sqlx::query(statement)
        .bind(
            lines
                .iter()
                .map(|line| line.entry_id.clone())
                .collect::<Vec<_>>(),
        )
        .bind(lines.iter().map(|line| line.rank).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.played).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.won).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.games_won).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.net_games).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.net_hoops).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.place).collect::<Vec<_>>())
        .bind(lines.iter().map(|line| line.shared).collect::<Vec<_>>())
}

/// The standings of the block or Swiss `competition`, worked out of what the read models keep of
/// it and written, in place of what was kept before. `at` is the moment, in milliseconds, of the
/// event that could have changed them: a line that comes out as it was keeps the moment it had.
///
/// Where the competition is not yet known to be a block or a Swiss, or is a block whose rules are
/// not kept yet, which only the tournament's events say, nothing is kept of it: that event is still
/// to come, and stands it. So what was kept when it could be stood is not read as if it still
/// held.
///
/// # Errors
///
/// The database's own failure, or a row that cannot be stood.
///
/// # Panics
///
/// Never in practice: a request being served holds its transaction until it is over.
pub(crate) async fn stand_competition(
    unit_of_work: &UnitOfWork,
    competition: &str,
    at: i64,
) -> Result<(), Failure> {
    let mut connection = unit_of_work.connection()?;
    let only = vec![competition.to_owned()];
    let shape: Option<ShapeRow> = sqlx::query_as(SHAPES)
        .bind(&only)
        .fetch_optional(connection.get())
        .await?;
    let shape: Option<Shape> =
        shape.map(|(_, kind, best_of, tie_break)| (kind, best_of, tie_break));
    let stood = if has_standings(shape.as_ref()) {
        let entries: Vec<EntryRow> = sqlx::query_as(ENTRIES)
            .bind(&only)
            .fetch_all(connection.get())
            .await?;
        let games: Vec<GameRow> = sqlx::query_as(GAMES)
            .bind(&only)
            .fetch_all(connection.get())
            .await?;
        standings_of(
            shape.as_ref(),
            entries_of(entries)
                .get(competition)
                .map_or(&[], Vec::as_slice),
            games_of(games)?.get(competition).map_or(&[], Vec::as_slice),
        )?
    } else {
        None
    };
    let Some(stood) = stood else {
        sqlx::query(LINES_GONE)
            .bind(&only)
            .execute(connection.get())
            .await?;
        sqlx::query("delete from competition_standings_kept where competition_id = $1")
            .bind(competition)
            .execute(connection.get())
            .await?;
        return Ok(());
    };
    // Every player of the competition has a line, and a line goes with its player, so there is no
    // line to take away before these are written over what was kept.
    if !stood.lines.is_empty() {
        bound(LINES_STOOD, &stood.lines.iter().collect::<Vec<_>>())
            .bind(at)
            .execute(connection.get())
            .await?;
    }
    // Its moment moves only when what it says does, as a line's does.
    sqlx::query(
        "insert into competition_standings_kept
           (competition_id, level_on_matches_won, changed_at)
         values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
         on conflict (competition_id) do update
           set level_on_matches_won = excluded.level_on_matches_won,
               changed_at = case
                 when competition_standings_kept.level_on_matches_won
                        = excluded.level_on_matches_won
                      and competition_standings_kept.changed_at is not null
                 then competition_standings_kept.changed_at
                 else excluded.changed_at end",
    )
    .bind(competition)
    .bind(stood.level_on_matches_won)
    .bind(at)
    .execute(connection.get())
    .await?;
    Ok(())
}

/// The competitions whose standings a rebuild of the read models is to make, and when each last
/// had an event that could change them.
///
/// A rebuild writes every competition's players and games in one stream and what a block is played
/// as in another, and each says the standings are to be worked out again. Worked out after each,
/// they would be worked out two or three times for every competition, with the tables not yet
/// whole. Noted instead, they are worked out once, from the whole, many competitions to a reading.
/// Each line's moment is the last of the moments noted, where made after every event it is the
/// moment of the last that changed the line, which a rebuild in another order would have made
/// another.
pub(crate) struct StandingsToMake;

impl StandingsToMake {
    /// Forgets what was noted, as a read model emptied for a rebuild begins with nothing noted.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub(crate) async fn forget(unit_of_work: &UnitOfWork) -> Result<(), Failure> {
        let mut connection = unit_of_work.connection()?;
        sqlx::query(TO_MAKE).execute(connection.get()).await?;
        sqlx::query("truncate standings_to_make")
            .execute(connection.get())
            .await?;
        Ok(())
    }

    /// Notes that the standings of `competition` are to be made, as of `at` in milliseconds, which
    /// is kept no later than now. The later of two moments noted for one competition is the one
    /// kept.
    ///
    /// # Errors
    ///
    /// The database's own failure, and where nothing was forgotten first in this transaction,
    /// which is what makes the list.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub(crate) async fn note(
        unit_of_work: &UnitOfWork,
        competition: &str,
        at: i64,
    ) -> Result<(), Failure> {
        sqlx::query(
            "insert into standings_to_make (competition_id, at)
             values ($1, least(to_timestamp($2 / 1000.0), now()))
             on conflict (competition_id) do update
               set at = greatest(standings_to_make.at, excluded.at)",
        )
        .bind(competition)
        .bind(at)
        .execute(unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    /// Makes every standing noted, and forgets them, so that making them again makes nothing.
    ///
    /// # Errors
    ///
    /// The database's own failure, or a row that cannot be stood.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    pub(crate) async fn make_all(unit_of_work: &UnitOfWork) -> Result<(), Failure> {
        let mut connection = unit_of_work.connection()?;
        sqlx::query(TO_MAKE).execute(connection.get()).await?;
        let noted: Vec<String> =
            sqlx::query_scalar("select competition_id from standings_to_make order by 1")
                .fetch_all(connection.get())
                .await?;
        for competitions in noted.chunks(COMPETITIONS_TO_A_READING) {
            let shapes: Vec<ShapeRow> = sqlx::query_as(SHAPES)
                .bind(competitions)
                .fetch_all(connection.get())
                .await?;
            let entries: Vec<EntryRow> = sqlx::query_as(ENTRIES)
                .bind(competitions)
                .fetch_all(connection.get())
                .await?;
            let games: Vec<GameRow> = sqlx::query_as(GAMES)
                .bind(competitions)
                .fetch_all(connection.get())
                .await?;
            let shapes: HashMap<String, Shape> = shapes
                .into_iter()
                .map(|(competition, kind, best_of, tie_break)| {
                    (competition, (kind, best_of, tie_break))
                })
                .collect();
            let entries = entries_of(entries);
            let games = games_of(games)?;

            let mut lines: Vec<(Line, &str)> = Vec::new();
            let mut kept: Vec<(&str, bool)> = Vec::new();
            for competition in competitions {
                let stood = standings_of(
                    shapes.get(competition),
                    entries.get(competition).map_or(&[], Vec::as_slice),
                    games.get(competition).map_or(&[], Vec::as_slice),
                )?;
                let Some(stood) = stood else {
                    continue;
                };
                lines.extend(
                    stood
                        .lines
                        .into_iter()
                        .map(|line| (line, competition.as_str())),
                );
                kept.push((competition, stood.level_on_matches_won));
            }
            // What was kept of them before goes, as it does when they are worked out one at a
            // time: a rebuild of one read model alone leaves the rest as it was.
            sqlx::query(LINES_GONE)
                .bind(competitions)
                .execute(connection.get())
                .await?;
            sqlx::query("delete from competition_standings_kept where competition_id = any($1)")
                .bind(competitions)
                .execute(connection.get())
                .await?;
            if !lines.is_empty() {
                bound(
                    LINES_MADE,
                    &lines.iter().map(|(line, _)| line).collect::<Vec<_>>(),
                )
                .bind(
                    lines
                        .iter()
                        .map(|(_, competition)| (*competition).to_owned())
                        .collect::<Vec<_>>(),
                )
                .execute(connection.get())
                .await?;
            }
            if !kept.is_empty() {
                sqlx::query(
                    "insert into competition_standings_kept
                       (competition_id, level_on_matches_won, changed_at)
                     select t.competition_id, t.level_on_matches_won, n.at
                       from unnest($1::text[], $2::boolean[])
                            as t(competition_id, level_on_matches_won)
                       join standings_to_make n on n.competition_id = t.competition_id",
                )
                .bind(
                    kept.iter()
                        .map(|(competition, _)| (*competition).to_owned())
                        .collect::<Vec<_>>(),
                )
                .bind(kept.iter().map(|(_, level)| *level).collect::<Vec<_>>())
                .execute(connection.get())
                .await?;
            }
        }
        sqlx::query("truncate standings_to_make")
            .execute(connection.get())
            .await?;
        Ok(())
    }
}

/// What is read of the standings that `stand_competition` keeps. It keeps nothing itself: it is
/// not a projection, and is asked in the request that asks it.
pub struct CompetitionStandings {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for CompetitionStandings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompetitionStandings")
            .finish_non_exhaustive()
    }
}

impl CompetitionStandings {
    /// The standings kept, read over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

// A line as it is read: the entry, the tournament's player, the rank, played, won, the
// competition's kind, games won, net games, net hoops, whether withdrawn, the place and whether it
// is shared.
type LineRow = (
    String,
    String,
    i32,
    i32,
    i32,
    Option<String>,
    Option<i32>,
    Option<i32>,
    i32,
    bool,
    Option<i32>,
    bool,
);

#[async_trait]
impl Asked for CompetitionStandings {
    /// The standings kept of the competition `competition`, as its id is written: nothing is kept
    /// of one that is not a block or a Swiss, and no line for a player who is not there.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn standings_kept(&self, competition: &str) -> Result<StandingsKept, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        let lines: Vec<LineRow> = sqlx::query_as(
            "select s.entry_id, e.tournament_player_id, s.rank, s.played, s.won, c.kind,
                    s.games_won, s.net_games, s.net_hoops, e.withdrawn, s.place, s.shared
               from competition_standings s
               join competition_entries e on e.entry_id = s.entry_id
               join competitions c on c.competition_id = e.competition_id
              where e.competition_id = $1
              order by s.rank",
        )
        .bind(competition)
        .fetch_all(connection.get())
        .await?;
        let level: Option<bool> = sqlx::query_scalar(
            "select level_on_matches_won from competition_standings_kept
              where competition_id = $1",
        )
        .bind(competition)
        .fetch_optional(connection.get())
        .await?;
        Ok(StandingsKept {
            level_on_matches_won: level.unwrap_or(false),
            standings: lines
                .into_iter()
                .map(
                    |(
                        entry_id,
                        tournament_player_id,
                        rank,
                        played,
                        won,
                        kind,
                        games_won,
                        net_games,
                        net_hoops,
                        withdrawn,
                        place,
                        shared,
                    )| StandingRead {
                        entry_id,
                        tournament_player_id,
                        rank: i64::from(rank),
                        played: i64::from(played),
                        won: i64::from(won),
                        // Every match a block's player played they won or lost, and a Swiss says
                        // nothing of matches lost.
                        lost: (kind.as_deref() == Some("block")).then(|| i64::from(played - won)),
                        games_won: games_won.map(i64::from),
                        net_games: net_games.map(i64::from),
                        net_hoops: i64::from(net_hoops),
                        withdrawn,
                        place: place.map(i64::from),
                        shared,
                    },
                )
                .collect(),
        })
    }
}
