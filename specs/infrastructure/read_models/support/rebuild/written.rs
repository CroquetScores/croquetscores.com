//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: how often each table was
//! written to, and what a rebuild that fails says.

use cucumber::then;

use super::Rebuild;
use super::made::read;

/// Checks the games of the block were written in `count` messages.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the games were written in another number of messages.
#[then(regex = r"^the block's games were written in (\d+) messages?$")]
async fn games_written_in(world: &mut Rebuild, count: i64) {
    read(world);
    let messages: i64 = sqlx::query_scalar(
        "select count(distinct sent_at) from noted.writes where table_name = 'competition_games'",
    )
    .fetch_one(&world.database().await.pool())
    .await
    .expect("counted");
    assert_eq!(messages, count);
}

/// Checks the tournament's players were written in `count` messages.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the players were written in another number of messages.
#[then(regex = r"^the tournament's players were written in (\d+) messages?$")]
async fn players_written_in(world: &mut Rebuild, count: i64) {
    read(world);
    let messages: i64 = sqlx::query_scalar(
        "select count(distinct sent_at) from noted.writes where table_name = 'tournament_players'",
    )
    .fetch_one(&world.database().await.pool())
    .await
    .expect("counted");
    assert_eq!(messages, count);
}

/// How many times rows of `table` were written in each rebuild, the first rebuild first.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or what was written was not noted.
async fn written_to_in_each(world: &mut Rebuild, table: &str) -> Vec<i64> {
    sqlx::query_scalar(
        "select count(*) from noted.writes where table_name = $1
          group by made_in order by made_in",
    )
    .bind(table)
    .fetch_all(&world.database().await.pool())
    .await
    .expect("counted")
}

/// Checks the block's games were written `count` times, all told, where the scenario made every
/// read model again once.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted;
/// or where the games were written another number of times.
#[then(regex = r"^the block's games were written to (\d+) times?$")]
async fn games_written_to(world: &mut Rebuild, count: i64) {
    read(world);
    assert_eq!(
        written_to_in_each(world, "competition_games").await,
        vec![count]
    );
}

/// Checks the block, the scenario's only competition, was written as many times in the last rebuild
/// as in the one before it.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where what was written was not noted,
/// or was not made again twice; or where the two wrote it different numbers of times.
#[then(expr = "the block was written to as often as when it was made before")]
async fn block_written_to_as_often(world: &mut Rebuild) {
    read(world);
    let each = written_to_in_each(world, "competitions").await;
    assert_eq!(each.len(), 2, "Made again {} times.", each.len());
    assert_eq!(each[0], each[1]);
}

/// Checks what the rebuild failed with names `words`.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild did not fail or failed without naming `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the rebuild failed naming {string}")]
fn failed_naming(world: &mut Rebuild, words: String) {
    match world.outcome.as_ref().expect("Nothing was made again.") {
        Ok(_) => panic!("The rebuild did not fail."),
        Err(failure) => assert!(failure.contains(&words), "It failed with {failure}."),
    }
}

/// Checks the rebuild read `count` events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed, or read another number of events.
#[then(expr = "the rebuild read {int} events")]
fn read_events(world: &mut Rebuild, count: u64) {
    assert_eq!(read(world), count);
}

/// Checks the rebuild failed.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild did not fail.
#[then(expr = "the rebuild fails")]
pub(super) fn fails(world: &mut Rebuild) {
    assert!(
        world
            .outcome
            .as_ref()
            .expect("Nothing was made again.")
            .is_err(),
        "The rebuild did not fail."
    );
}
