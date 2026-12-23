//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: what is noted of the
//! rebuild's writes, the standings it keeps, and the events it cannot read.

use croquetscores_infrastructure::read_models::rebuild::tables_made_again;
use cucumber::given;
use serde_json::json;

use super::{Rebuild, stream_of};

// Each row written to a table the rebuild fills notes the table, when the message that wrote it
// arrived, which is the same moment for every statement of one message and another for the next,
// and the transaction it was written in, which is the rebuild's. So how many messages a table was
// written in, and how many times its rows were written in each rebuild, are read from what was
// noted, with nothing put between the rebuild and its connection. Noted for each row rather than
// for each statement, since an insert that updates the row it finds instead is noted by Postgres
// as both an insert and an update, and is one write of one row. Noted in a schema of its own, so
// that it is not a table the rebuild fills.
const NOTING: &str = "create schema noted;
    create table noted.writes (table_name text not null, sent_at timestamptz not null,
                               made_in bigint not null);
    create function noted.write() returns trigger language plpgsql as $$
      begin
        insert into noted.writes values (tg_table_name, statement_timestamp(), txid_current());
        return null;
      end $$";

/// Notes, for every table the rebuild fills, each row written to it, the message that wrote it and
/// the transaction it was written in.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the triggers.
#[given(expr = "the messages the writes are sent in are noted")]
async fn messages_noted(world: &mut Rebuild) {
    let mut connection = world.database().await.connect().await;
    sqlx::raw_sql(NOTING)
        .execute(&mut connection)
        .await
        .expect("noting");
    let tables = tables_made_again(&mut connection)
        .await
        .expect("the tables");
    for table in tables {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "create trigger noted after insert or update or delete on {table}
               for each row execute function noted.write()"
        )))
        .execute(&mut connection)
        .await
        .expect("a trigger");
    }
}

/// Has the database refuse every player entered in a competition, as it refuses a write that
/// breaks one of its rules.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the trigger.
#[given(expr = "the database refuses to keep a player entered in a competition")]
async fn refuses_entries(world: &mut Rebuild) {
    let mut connection = world.database().await.connect().await;
    sqlx::raw_sql(
        "create function refused() returns trigger language plpgsql as $$
           begin
             raise exception 'The scenario refuses it.';
           end $$;
         create trigger refused before insert on competition_entries
           for each row execute function refused()",
    )
    .execute(&mut connection)
    .await
    .expect("refusing");
}

/// An entry and a line of the standings for it, written straight in, with figures no event says: a
/// player who has played two matches and won one, in a competition whose players are level. The
/// line goes with its entry, by the key.
///
/// # Panics
///
/// As `Rebuild::write` does.
async fn standings_for(world: &mut Rebuild, competition: &str, entered: &str) {
    world
        .write(
            "insert into competition_entries
               (entry_id, competition_id, tournament_player_id, position, changed_at)
             values ($1, $2, $3, 1, now())",
            &[entered, competition, &stream_of("tournament-player")],
        )
        .await;
    world
        .write(
            "insert into competition_standings
               (entry_id, rank, played, won, net_hoops, changed_at)
             values ($1, 1, 2, 1, 5, now())",
            &[entered],
        )
        .await;
    world
        .write(
            "insert into competition_standings_kept
               (competition_id, level_on_matches_won, changed_at)
             values ($1, true, now())",
            &[competition],
        )
        .await;
}

/// Writes a line of the standings for the player entered that no event says.
///
/// # Panics
///
/// Where no competition was made, or no player entered in it, or as `Rebuild::write` does.
#[given(expr = "standings of the competition that no event says")]
async fn standings_kept(world: &mut Rebuild) {
    let competition = world.competition.clone().expect("No competition was made.");
    let entered = world.entered();
    standings_for(world, &competition, &entered).await;
}

/// Writes a line of the standings for a player of a competition that no event says there is.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "the standings of a player no event says was entered")]
async fn standings_of_nobody(world: &mut Rebuild) {
    let competition = stream_of("competition");
    let entered = stream_of("competition-player");
    standings_for(world, &competition, &entered).await;
    world.competition = Some(competition);
    world.entered = Some(entered);
}

/// Writes a tournament straight into the read model, as nothing on the site writes it, for a row
/// the events never said.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "a tournament in the tournaments read model that no event says there is")]
async fn a_stray(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world
        .write(
            "insert into tournaments
               (tournament_id, website, name, starts, finishes, address, country, region, sport,
                national, international, changed_at, created_at)
             values ($1, 'croquetscores.com', 'Autumn Open', '2026-10-03', '2026-10-04',
                     '2026/ac/autumn-open', 'au', null, 'ac', false, false, now(), now())",
            &[&stream],
        )
        .await;
    world.stray = Some(stream);
}

/// Keeps a stream holding an event of a kind the site does not know.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "a stream holding an event of a kind the site does not know")]
async fn an_unknown_kind(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    world.keep(&stream, "no-such-kind", &json!({})).await;
}

#[given(expr = "the rebuild is to tell Postgres what has been written every {int} streams")]
pub(super) fn analysing_every(world: &mut Rebuild, streams: u64) {
    world.analysing_every = Some(streams);
}
