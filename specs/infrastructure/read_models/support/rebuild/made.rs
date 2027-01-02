//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: what it made.

use cucumber::then;

use super::{RANKED, Rebuild};

/// How many events the rebuild made the read models again from.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed.
pub(super) fn read(world: &Rebuild) -> u64 {
    match world.outcome.as_ref().expect("Nothing was made again.") {
        Ok(events) => *events,
        Err(failure) => panic!("The rebuild failed: {failure}"),
    }
}

/// What each read model holds of what the events of the outline's scene say, found where it keeps
/// it.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no tournament was made, or the
/// account, competition, note or commentary the read model holds was not; where `read_model` is not
/// one the steps know; where the database cannot be asked; or where the read model holds nothing of
/// it.
#[then(regex = r"^(.+) holds what the events say$")]
async fn holds_what_the_events_say(world: &mut Rebuild, read_model: String) {
    read(world);
    let tournament = world.tournament();
    let (table, column, value) = match read_model.as_str() {
        "accounts by email address" => ("accounts_by_email_address", "account_id", world.account()),
        "account names" => ("account_names", "account_id", world.account()),
        "accounts by Google account" => {
            ("accounts_by_google_account", "account_id", world.account())
        }
        "accounts by API key" => ("accounts_by_api_key", "account_id", world.account()),
        "accounts by role" => ("accounts_by_role", "account_id", world.account()),
        "confirmed accounts" => ("confirmed_accounts", "account_id", world.account()),
        "tournaments" => ("tournaments", "tournament_id", tournament),
        "tournaments by address" => ("tournaments_by_address", "tournament_id", tournament),
        "tournaments by account" => ("tournaments_by_account", "tournament_id", tournament),
        "search by website" => (
            "search_by_website_tournament_names",
            "tournament_id",
            tournament,
        ),
        // The player every scenario of the outline adds to the tournament.
        "people by website" => ("people_by_website", "person", "sam-someone".to_owned()),
        "tournament contents" => ("tournament_players", "tournament_id", tournament),
        "competition games" => (
            "competition_entries",
            "competition_id",
            world.competition.clone().expect("a competition"),
        ),
        "manager notes by tournament" => (
            "manager_notes_by_tournament",
            "note_id",
            world.note.clone().expect("a note"),
        ),
        "commentaries by tournament" => (
            "commentaries_by_tournament",
            "commentary_id",
            world.commentary.clone().expect("a commentary"),
        ),
        _ => panic!("No read model is called {read_model}."),
    };
    assert!(
        world.rows_in(table, column, &value).await > 0,
        "{read_model} holds nothing of it."
    );
}

/// Checks the player `name` has the world rankings' id.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was added called
/// `name`, or has no row; or where the player has another id or none.
#[then(expr = "the player {string} has the world rankings' id")]
async fn has_the_ranked_id(world: &mut Rebuild, name: String) {
    read(world);
    let player = world.players.get(&name).expect("a player").clone();
    let id: Option<String> = world
        .one(
            "select ac_world_ranking_id from tournament_players where player_id = $1",
            &player,
        )
        .await;
    assert_eq!(id.as_deref(), Some(RANKED));
}

/// Checks the account is named `name`.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no account was made, or it has no
/// name; or where it is named otherwise.
#[then(expr = "the account is named {string}")]
async fn is_named(world: &mut Rebuild, name: String) {
    read(world);
    let account = world.account();
    let named: String = world
        .one(
            "select name from account_names where account_id = $1",
            &account,
        )
        .await;
    assert_eq!(named, name);
}

/// Checks the last tournament made is archived.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no tournament was made, or it is
/// not in tournaments; or where it is not archived.
#[then(expr = "the tournament is archived")]
async fn is_archived(world: &mut Rebuild) {
    read(world);
    let tournament = world.tournament();
    let archived: bool = world
        .one(
            "select archived from tournaments where tournament_id = $1",
            &tournament,
        )
        .await;
    assert!(archived, "The tournament is not archived.");
}

/// Checks the player's line of the standings says they have played nothing.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was entered, or has
/// no line of the standings; or where the line says they have played.
#[then(expr = "the player's line of the standings says they have played nothing")]
async fn line_as_the_events_say(world: &mut Rebuild) {
    read(world);
    let entered = world.entered();
    let line: (i32, i32, i32) = sqlx::query_as(
        "select played, won, net_hoops from competition_standings where entry_id = $1",
    )
    .bind(&entered)
    .fetch_optional(&world.database().await.pool())
    .await
    .expect("read")
    .expect("The player has no line of the standings.");
    assert_eq!(line, (0, 0, 0));
}

/// Checks the competition is said to have nobody level on matches won.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no competition was made, or its
/// standings are not said to be kept; or where it is said to have players level.
#[then(expr = "the competition is said to have nobody level")]
async fn nobody_level(world: &mut Rebuild) {
    read(world);
    let competition = world.competition.clone().expect("a competition");
    let level: bool = world
        .one(
            "select level_on_matches_won from competition_standings_kept
              where competition_id = $1",
            &competition,
        )
        .await;
    assert!(!level);
}

/// Checks the competition is not said to have its standings kept.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no competition was made; or
/// where its standings are said to be kept.
#[then(expr = "the competition is not said to have its standings kept")]
async fn standings_not_kept(world: &mut Rebuild) {
    read(world);
    let competition = world.competition.clone().expect("a competition");
    assert_eq!(
        world
            .rows_in("competition_standings_kept", "competition_id", &competition)
            .await,
        0
    );
}

/// Checks the player no event says was entered has no line of the standings.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no player was entered; or where
/// the player has a line.
#[then(expr = "that player has no line of the standings")]
async fn no_line(world: &mut Rebuild) {
    read(world);
    let entered = world.entered();
    assert_eq!(
        world
            .rows_in("competition_standings", "entry_id", &entered)
            .await,
        0
    );
}

/// Checks the tournament no event says there is is not in tournaments.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where no such tournament was made; or
/// where it is still there.
#[then(expr = "that tournament is not in tournaments")]
async fn the_stray_is_not_in(world: &mut Rebuild) {
    read(world);
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        0
    );
}

/// Checks the tournament no event says there is is in tournaments.
///
/// # Panics
///
/// Where no such tournament was made, or the database cannot be asked, or it is not there.
#[then(expr = "that tournament is in tournaments")]
async fn the_stray_is_in(world: &mut Rebuild) {
    let stray = world.stray();
    assert_eq!(
        world.rows_in("tournaments", "tournament_id", &stray).await,
        1
    );
}

/// Checks tournaments holds `count` tournaments.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where the database cannot be asked; or
/// where it holds another number.
#[then(expr = "there are {int} tournaments in tournaments")]
async fn so_many_tournaments(world: &mut Rebuild, count: i64) {
    read(world);
    let found: i64 = sqlx::query_scalar("select count(*) from tournaments")
        .fetch_one(&world.database().await.pool())
        .await
        .expect("counted");
    assert_eq!(found, count);
}
