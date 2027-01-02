//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: the
//! games of several competitions read back together, with how many questions that asked of the
//! database and how much was read to answer them.

use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames as _, GamesKept,
};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use cucumber::{given, then, when};
use sqlx::postgres::PgPoolOptions;

use crate::held_tournaments::{HeldTournaments, TableRead};
use crate::kept_people::{read_since, read_so_far, with_no_workers};
use crate::questions::counted;

/// What one reading back of several competitions' games came to.
struct ReadTogether {
    /// What is kept of each, by its id.
    kept: HashMap<String, GamesKept>,
    /// How many questions it asked of the database.
    asked: usize,
    /// What was read of each table to answer them.
    read: Vec<TableRead>,
}

/// Reads back the games of the competitions `ids` together from `games`, over `unit_of_work`, in a
/// request of their own.
///
/// # Panics
///
/// Where the database cannot be reached, or the reading fails.
async fn read_together(
    unit_of_work: &UnitOfWork,
    games: &CompetitionGames,
    ids: &[String],
) -> ReadTogether {
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    unit_of_work
        .in_read_only_transaction(|| async {
            with_no_workers(unit_of_work).await;
            let before = read_so_far(unit_of_work).await;
            let (kept, asked) = counted(games.games_kept_of_each(&ids)).await;
            Ok(ReadTogether {
                kept: kept?,
                asked,
                read: read_since(unit_of_work, &before).await,
            })
        })
        .await
        .expect("read back")
}

impl HeldTournaments {
    /// The ids of every competition of `tournament`.
    ///
    /// # Panics
    ///
    /// Where none was made in it.
    fn ids_of_every_competition(&self, tournament: &str) -> Vec<String> {
        let ids: Vec<String> = self
            .competitions_made
            .iter()
            .filter(|made| made.tournament == tournament)
            .map(|made| made.id.clone())
            .collect();
        assert!(!ids.is_empty(), "{tournament} has no competitions.");
        ids
    }

    /// Reads back the games of the competitions `ids` together, and keeps what that came to.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, or as `read_together` does.
    async fn games_read_together(&mut self, ids: &[String]) {
        let standing = self.standing().await;
        let read = read_together(&standing.unit_of_work, &standing.games, ids).await;
        self.keep_read_together(read);
    }

    /// Keeps what reading back several competitions' games came to, each by what the scenario calls
    /// it.
    fn keep_read_together(&mut self, read: ReadTogether) {
        let kept = read
            .kept
            .into_iter()
            .map(|(id, kept)| {
                let made = self.competitions_made.iter().find(|made| made.id == id);
                (made.map_or(id, |made| made.name.clone()), kept)
            })
            .collect();
        self.games.kept_of_each = Some(kept);
        self.games.questions_asked = Some(read.asked);
        self.people.read = read.read;
    }

    /// What each competition was read back as keeping.
    ///
    /// # Panics
    ///
    /// Where the games of several have not been read back together yet.
    fn kept_of_each(&self) -> &HashMap<String, GamesKept> {
        self.games
            .kept_of_each
            .as_ref()
            .expect("The games of several competitions have not been read back together.")
    }

    /// What `competition` was read back as keeping, among several.
    ///
    /// # Panics
    ///
    /// Where the games of several have not been read back together yet, or nothing was answered of
    /// it.
    fn kept_of(&self, competition: &str) -> &GamesKept {
        self.kept_of_each()
            .get(competition)
            .unwrap_or_else(|| panic!("Nothing is answered of {competition}."))
    }
}

// Reading back -----------------------------------------------------------------------------------

/// Reads back the games of every competition of `tournament` together.
///
/// # Panics
///
/// Where no competition was made in `tournament`, or as `HeldTournaments::games_read_together`
/// does.
#[when(expr = "the games of every competition of {string} are read back together")]
async fn every_competition(world: &mut HeldTournaments, tournament: String) {
    let ids = world.ids_of_every_competition(&tournament);
    world.games_read_together(&ids).await;
}

/// Notes `competition` of `tournament` as one whose games are to be read back with others'.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the games of {string} of {string} are to be read back")]
fn to_be_read_back(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    world.games.to_read_back.push(id.value().to_owned());
}

/// Reads back together the games of the competitions the scenario named.
///
/// # Panics
///
/// As `HeldTournaments::games_read_together` does.
#[when(expr = "those games are read back together")]
async fn those_named(world: &mut HeldTournaments) {
    let ids = std::mem::take(&mut world.games.to_read_back);
    world.games_read_together(&ids).await;
}

/// Reads back the games of no competitions.
///
/// # Panics
///
/// As `HeldTournaments::games_read_together` does.
#[when(expr = "the games of no competitions are read back together")]
async fn no_competitions(world: &mut HeldTournaments) {
    world.games_read_together(&[]).await;
}

// What each keeps --------------------------------------------------------------------------------

impl HeldTournaments {
    /// What the scenario calls each of the `kind` kept of `competition`, in the order they are kept:
    /// its games, its players, or its players withdrawn.
    ///
    /// # Panics
    ///
    /// Where nothing was answered of it.
    fn names_kept_of(&self, competition: &str, kind: &str) -> Vec<String> {
        let kept = self.kept_of(competition);
        match kind {
            "game" => kept
                .games
                .iter()
                .map(|each| self.label_of(&each.id))
                .collect(),
            "player" => kept
                .entries
                .iter()
                .map(|each| self.name_of(&each.id))
                .collect(),
            _ => kept
                .withdrawals
                .iter()
                .map(|each| self.name_of(each))
                .collect(),
        }
    }
}

/// Checks which game, player or player withdrawn is kept of `competition` at a place among them.
///
/// # Panics
///
/// Where nothing was answered of it, or another is kept there, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (first|second) (game|player|player withdrawn) kept of "([^"]*)" is "([^"]*)"$"#
)]
fn kept_in_place(
    world: &mut HeldTournaments,
    which: String,
    kind: String,
    competition: String,
    name: String,
) {
    let kept = world.names_kept_of(&competition, &kind);
    let place = usize::from(which == "second");
    assert_eq!(kept.get(place), Some(&name), "{kept:?}");
}

/// Checks how many games, players or players withdrawn are kept of `competition`.
///
/// # Panics
///
/// Where nothing was answered of it, or another number are kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^(\d+) (game|player)s?( withdrawn)? (?:is|are) kept of "([^"]*)"$"#)]
fn so_many_kept(
    world: &mut HeldTournaments,
    count: usize,
    kind: String,
    withdrawn: String,
    competition: String,
) {
    let kept = world.names_kept_of(&competition, &format!("{kind}{withdrawn}"));
    assert_eq!(kept.len(), count, "{kept:?}");
}

/// Checks no games are kept of `competition`, which is answered all the same.
///
/// # Panics
///
/// Where nothing was answered of it, or a game is kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no games are kept of {string}")]
fn no_games_kept_of(world: &mut HeldTournaments, competition: String) {
    assert_eq!(world.kept_of(&competition).games, Vec::new());
}

/// Checks one bye is kept of `competition`.
///
/// # Panics
///
/// Where nothing was answered of it, or another number are kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "1 bye is kept of {string}")]
fn one_bye_kept_of(world: &mut HeldTournaments, competition: String) {
    let byes = &world.kept_of(&competition).byes;
    assert_eq!(byes.len(), 1, "{byes:?}");
}

/// Checks no byes are kept of `competition`.
///
/// # Panics
///
/// Where nothing was answered of it, or one is kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no byes are kept of {string}")]
fn no_byes_kept_of(world: &mut HeldTournaments, competition: String) {
    assert_eq!(world.kept_of(&competition).byes, Vec::<i64>::new());
}

/// Checks a draw is kept of `competition`, or none is.
///
/// # Panics
///
/// Where nothing was answered of it, or it is the other way about.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^(a|no) draw is kept of "([^"]*)"$"#)]
fn draw_kept_of(world: &mut HeldTournaments, whether: String, competition: String) {
    let draw = &world.kept_of(&competition).draw;
    assert_eq!(draw.is_some(), whether == "a", "{draw:?}");
}

/// Checks nothing was answered of `competition`.
///
/// # Panics
///
/// Where the games of several have not been read back together yet, or something was.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "nothing is answered of {string}")]
fn nothing_answered_of(world: &mut HeldTournaments, competition: String) {
    assert_eq!(world.kept_of_each().get(&competition), None);
}

/// Checks no competitions were answered.
///
/// # Panics
///
/// Where the games of several have not been read back together yet, or one was.
#[then(expr = "no competitions are answered")]
fn none_answered(world: &mut HeldTournaments) {
    assert_eq!(world.kept_of_each(), &HashMap::new());
}

// What is asked and read -------------------------------------------------------------------------

/// Reads back the games of `competition` of `tournament` alone, and counts what that asks of the
/// database.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, the scenario's database
/// cannot be made, or the reading fails.
#[given(
    expr = "the questions asked of the database for the games of {string} of {string} are counted"
)]
async fn questions_counted(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let standing = world.standing().await;
    let games = &standing.games;
    let asked = standing
        .unit_of_work
        .in_read_only_transaction(|| async {
            let (kept, asked) = counted(games.games_kept(id.value())).await;
            kept.map(|_| asked)
        })
        .await
        .expect("read back");
    // Where nothing was counted, asking nothing for many would be held to be as good as this.
    assert_ne!(asked, 0, "No questions were counted.");
    world.games.questions_counted = Some(asked);
}

/// Checks the last reading back asked as many questions as were counted before.
///
/// # Panics
///
/// Where it asked more or fewer, or none were counted.
#[then(expr = "the database is asked as many questions as were counted")]
fn as_many_as_counted(world: &mut HeldTournaments) {
    let counted = world.games.questions_counted;
    assert!(counted.is_some(), "No questions were counted.");
    assert_eq!(world.games.questions_asked, counted);
}

/// Keeps `count` games of competitions no scenario names, ten in each, written straight into the
/// table, since making as many by events takes far longer and how they came to be there is not what
/// the scenario is about. Postgres is then told how big the table is, as it comes to be told of the
/// site's.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the rows.
#[given(expr = "{int} games of other competitions are kept")]
async fn others_kept(world: &mut HeldTournaments, count: i32) {
    let pool = world.standing().await.database.pool();
    sqlx::query(
        "insert into competition_games
           (game_id, competition_id, position, winner_id, winner_score, loser_id, loser_score,
            drawn, changed_at)
         select 'game/other-' || n, 'competition/other-' || n / 10, n, 'one', '26', 'another', '17',
                false, now()
           from generate_series(1, $1) n",
    )
    .bind(count)
    .execute(&pool)
    .await
    .expect("the games");
    sqlx::raw_sql("analyze competition_games")
        .execute(&pool)
        .await
        .expect("told");
}

/// Reads back the games of every competition of `tournament` together `times` times, on a
/// connection that is then kept for the scenario to read them back on again.
///
/// # Panics
///
/// Where no competition was made in `tournament`, the scenario's database cannot be made or
/// reached, or as `read_together` does.
#[given(
    expr = "the games of every competition of {string} have been read back together {int} times on one connection"
)]
async fn read_back_many_times(world: &mut HeldTournaments, tournament: String, times: u32) {
    let ids = world.ids_of_every_competition(&tournament);
    let url = world.standing().await.database.url();
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .expect("a connection");
    let unit_of_work = Arc::new(UnitOfWork::new(pool));
    let games = Arc::new(CompetitionGames::new(Arc::clone(&unit_of_work)));
    for _ in 0..times {
        read_together(&unit_of_work, &games, &ids).await;
    }
    world.games.on_one_connection = Some((unit_of_work, games));
}

/// Reads back the games of every competition of `tournament` together on the connection they were
/// read back on before.
///
/// # Panics
///
/// Where they were not read back on one before, or as `read_together` does.
#[when(
    expr = "the games of every competition of {string} are read back together on that connection"
)]
async fn read_back_again(world: &mut HeldTournaments, tournament: String) {
    let ids = world.ids_of_every_competition(&tournament);
    let (unit_of_work, games) = world
        .games
        .on_one_connection
        .clone()
        .expect("a connection they were read back on");
    let read = read_together(&unit_of_work, &games, &ids).await;
    world.keep_read_together(read);
}

/// Checks no more than `most` games were read.
///
/// # Panics
///
/// Where nothing was asked that counts what it read, or more were.
#[then(expr = "no more than {int} games are read to answer it")]
fn few_games_read(world: &mut HeldTournaments, most: i64) {
    let rows = world.table_read("competition_games").rows;
    assert!(rows <= most, "{rows} were read: {:?}", world.tables_read());
}
