//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: the scene: tournaments,
//! accounts, players, notes, commentaries, blocks and games kept as events.

use cucumber::given;
use serde_json::{Value, json};

use super::{BY, RANKED, Rebuild, stream_of};

/// A tournament, kept straight in the events table.
///
/// # Panics
///
/// As `Rebuild::keep` does.
async fn a_tournament_kept(world: &mut Rebuild) {
    let stream = stream_of("tournament");
    let address = format!("2026/ac/spring-open-{}", world.tournaments.len());
    world
        .keep(
            &stream,
            "tournament-created",
            &json!({
                "website": "croquetscores.com",
                "name": "Spring Open",
                "starts": "2026-10-03T00:00:00.000Z",
                "finishes": "2026-10-04T00:00:00.000Z",
                "format": "Standard",
                "sport": "ac",
                "country": "au",
                "national": false,
                "international": false,
                "address": address,
            }),
        )
        .await;
    world.tournaments.push(stream);
}

/// Keeps a tournament straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "a tournament whose events are kept")]
async fn a_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

/// Keeps another tournament straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "another tournament whose events are kept")]
async fn another_tournament(world: &mut Rebuild) {
    a_tournament_kept(world).await;
}

/// Keeps `count` tournaments straight in the events table.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the event, as `Rebuild::keep`
/// says.
#[given(expr = "{int} tournaments whose events are kept")]
async fn many_tournaments(world: &mut Rebuild, count: usize) {
    for _ in 0..count {
        a_tournament_kept(world).await;
    }
}

/// Archives the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "the tournament is archived")]
pub(super) async fn archived(world: &mut Rebuild) {
    let stream = world.tournament();
    world.keep(&stream, "tournament-archived", &json!({})).await;
}

/// The tournament's events written again, the archiving first, so that the database holds them in
/// the order they were not kept in.
///
/// # Panics
///
/// Where no tournament was made, or its creation cannot be read back, or where the scenario's
/// database does not take the events written again.
#[given(expr = "the tournament is archived, with its event held before the event that created it")]
async fn archived_held_first(world: &mut Rebuild) {
    let stream = world.tournament();
    let created: Value = world
        .one(
            "select data from events where stream_id = $1 and version = 1",
            &stream,
        )
        .await;
    world
        .write("delete from events where stream_id = $1", &[&stream])
        .await;
    world
        .keep_as(&stream, 2, "tournament-archived", &json!({}))
        .await;
    world
        .keep_as(&stream, 1, "tournament-created", &created)
        .await;
    world.versions.insert(stream, 2);
}

/// Registers an account through the site's store.
///
/// # Panics
///
/// As `Rebuild::append_to_account` does: where the scenario's database cannot be made, or the
/// store does not append the event.
#[given(expr = "an account whose events are kept")]
async fn an_account(world: &mut Rebuild) {
    world.account = Some(stream_of("account"));
    world
        .append_to_account(
            "account-registered",
            &json!({
                "emailAddress": "someone@example.com",
                "emailAddressHash": "a hash of someone's email address",
            }),
        )
        .await;
}

/// Confirms the account's email address, naming it `name`.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account's email address is confirmed with the name {string}")]
pub(super) async fn confirmed(world: &mut Rebuild, name: String) {
    world
        .append_to_account("account-email-address-confirmed", &json!({ "name": name }))
        .await;
}

/// Links a Google account to the account.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account links a Google account")]
async fn links_google(world: &mut Rebuild) {
    world
        .append_to_account(
            "account-google-account-linked",
            &json!({ "subject": "a Google account's subject" }),
        )
        .await;
}

/// Has the account make an API key.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account makes an API key")]
async fn makes_a_key(world: &mut Rebuild) {
    world
        .append_to_account(
            "account-api-key-created",
            &json!({
                "keyId": stream_of("api-key"),
                "keyHash": "a hash of the key",
                "label": "The scoreboard",
                "scope": "read",
                "perMinute": 60,
                "perDay": 1000,
            }),
        )
        .await;
}

/// Gives the account the role `role`.
///
/// # Panics
///
/// Where no account was made, or as `Rebuild::append_to_account` does: the scenario's database
/// cannot be made, or the store does not append the event.
#[given(expr = "the account is given the role {string}")]
async fn given_a_role(world: &mut Rebuild, role: String) {
    world
        .append_to_account("account-role-added", &json!({ "role": role }))
        .await;
}

/// Writes the world rankings' player `name` straight into the rankings' table, as keeping the
/// rankings' players does.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or does not take the statement, as
/// `Rebuild::write` says.
#[given(expr = "a player of the world rankings called {string}")]
async fn ranked(world: &mut Rebuild, name: String) {
    world
        .write(
            "insert into ac_world_ranking_players
               (name, ac_world_ranking_id, world_ranking_id, changed_at)
             values ($1, $2, 1, now())",
            &[&name, RANKED],
        )
        .await;
}

/// Adds the player `name` to the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "the player {string} is added to the tournament")]
async fn player_added(world: &mut Rebuild, name: String) {
    let stream = world.tournament();
    let player = stream_of("tournament-player");
    world
        .keep(
            &stream,
            "tournament-player-added",
            &json!({
                "playerId": player,
                "name": name,
                "slug": name.to_lowercase().replace(' ', "-"),
                "worldRankingName": name,
                "order": 1,
            }),
        )
        .await;
    world.players.insert(name, player);
}

/// Adds a manager note on the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a manager note on the tournament")]
async fn a_note(world: &mut Rebuild) {
    let stream = stream_of("manager-note");
    let tournament = world.tournament();
    world
        .keep(
            &stream,
            "manager-note-added",
            &json!({
                "tournamentId": tournament,
                "title": "Lawns",
                "description": "Lawn 3 is closed.",
                "slug": "lawns",
            }),
        )
        .await;
    world.note = Some(stream);
}

/// Starts a commentary on the last tournament made.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a commentary on the tournament")]
async fn a_commentary(world: &mut Rebuild) {
    let stream = stream_of("commentary");
    let tournament = world.tournament();
    world
        .keep(
            &stream,
            "commentary-started",
            &json!({
                "tournamentId": tournament,
                "title": "The final",
                "slug": "the-final",
                "writer": BY,
            }),
        )
        .await;
    world.commentary = Some(stream);
}

/// A block of the tournament, each match the best of 1 and its tie break the usual one, said by the
/// tournament's stream as the site keeps it.
///
/// # Panics
///
/// Where no tournament was made, or as `Rebuild::keep` does: the scenario's database cannot be
/// made, or does not take the event.
#[given(expr = "a block of the tournament")]
async fn a_block(world: &mut Rebuild) {
    let stream = stream_of("competition");
    let tournament = world.tournament();
    world
        .keep(
            &tournament,
            "tournament-block-added",
            &json!({
                "competitionId": stream,
                "name": "Block A",
                "slug": "block-a",
                "order": 1000,
                "bestOf": 1,
                "rounds": 1,
                "handicap": false,
                "drawsAllowed": false,
                "worldRankings": false,
                "tieBreak": "net-games-net-hoops-who-beat-who",
            }),
        )
        .await;
    world.competition = Some(stream);
}

/// Enters a player in the block, said by the competition's own stream, as the site keeps it.
///
/// # Panics
///
/// As `player_entered` does: where no competition was made, or the scenario's database cannot be
/// made or does not take the event.
#[given(expr = "a player entered in the block")]
async fn a_player_in_the_block(world: &mut Rebuild) {
    player_entered(world).await;
}

/// Makes a competition with a player entered in it.
///
/// # Panics
///
/// As `Rebuild::keep` does: where the scenario's database cannot be made, or does not take the
/// event.
#[given(expr = "a competition with a player entered")]
async fn a_competition(world: &mut Rebuild) {
    world.competition = Some(stream_of("competition"));
    player_entered(world).await;
}

/// A player entered in the competition made, kept straight in the events table, after those
/// entered before.
///
/// # Panics
///
/// Where no competition was made, or as `Rebuild::keep` does.
async fn player_entered(world: &mut Rebuild) {
    let stream = world.competition.clone().expect("No competition was made.");
    let entered = stream_of("competition-player");
    world
        .keep(
            &stream,
            "competition-player-entered",
            &json!({
                "playerId": entered,
                "tournamentPlayerId": stream_of("tournament-player"),
                "order": world.entries.len() + 1,
            }),
        )
        .await;
    world.entries.push(entered.clone());
    world.entered = Some(entered);
}

/// Enters a second player in the block.
///
/// # Panics
///
/// As `player_entered` does.
#[given(expr = "another player entered in the block")]
async fn another_player_in_the_block(world: &mut Rebuild) {
    player_entered(world).await;
}

/// A game of the block won by the first player entered over the second, said by the
/// competition's own stream.
///
/// # Panics
///
/// Where no competition was made, or fewer than two players entered in it, or as `Rebuild::keep`
/// does.
async fn game_played(world: &mut Rebuild) {
    let stream = world.competition.clone().expect("No competition was made.");
    let [winner, loser, ..] = world.entries.as_slice() else {
        panic!("Two players were not entered.");
    };
    let said = json!({
        "gameId": stream_of("game"),
        "winnerId": winner,
        "winnerScore": "26",
        "loserId": loser,
        "loserScore": "17",
        "winnerMarked": false,
    });
    world.keep(&stream, "competition-game-added", &said).await;
}

/// A game of the block between its two players.
///
/// # Panics
///
/// As `game_played` does.
#[given(expr = "a game of the block between the two players")]
async fn a_game(world: &mut Rebuild) {
    game_played(world).await;
}

/// A second game of the block between its two players.
///
/// # Panics
///
/// As `game_played` does.
#[given(expr = "another game of the block between the two players")]
async fn another_game(world: &mut Rebuild) {
    game_played(world).await;
}
