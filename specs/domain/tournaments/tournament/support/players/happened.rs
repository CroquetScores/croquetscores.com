//! The steps of the tournament's features about its players, in `support/players.rs`: what
//! happened to the stream's players, and what the last thing kept holds of them.

use super::{Tournaments, code_of, team_having, team_player_named};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{
    Event, Number, TeamPlayerUpdated, TournamentPlayerAdded, TournamentPlayerMoved,
    TournamentPlayerUpdated, TournamentPlayersSpacedOut,
};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use cucumber::given;

use super::player_id;

/// Says the player `name` was added to the stream's tournament as `id`, as the scenario says the
/// player is to be.
///
/// # Panics
///
/// Where adding the player is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::add_player` says never happens in practice.
pub(super) fn add_player_as(world: &mut Tournaments, name: &str, id: TournamentPlayerId) {
    let said = world.player.clone();
    world.happened(|tournament, by, at| {
        tournament
            .add_player(
                id,
                &TournamentPlayerDetails {
                    name,
                    representing: said.representing.as_deref(),
                    handicap: said.handicap.as_deref(),
                    flag: said.flag.as_deref(),
                    world_ranking_name: said.world_ranking_name.as_deref(),
                    world_ranking_player_id: said.world_ranking_player_id.as_deref(),
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Says the player `name` was added to the stream's tournament.
///
/// # Panics
///
/// As `add_player_as` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was added to it")]
fn the_player_was_added_to_it(world: &mut Tournaments, name: String) {
    add_player_as(world, &name, TournamentPlayerId::mint());
}

/// Says the player `name` was added to the stream's tournament as `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `add_player_as` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was added to it as {string}")]
fn the_player_was_added_to_it_as(world: &mut Tournaments, name: String, id: String) {
    // Said of the player by their name only, as the feature says.
    let said = std::mem::take(&mut world.player);
    add_player_as(world, &name, player_id(&id));
    world.player = said;
}

/// Says the player `name` was added to the stream's tournament as `id`, representing, flying the
/// flag and known in the world rankings as the scenario says the player is to be.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `add_player_as` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was added to it as {string} with what they are to be")]
fn the_player_was_added_to_it_as_with_what_they_are_to_be(
    world: &mut Tournaments,
    name: String,
    id: String,
) {
    // A step of its own rather than a change to the one above, which scenarios rely on adding the
    // player by their name only: this is what lets an update by id be shown to keep what the player
    // represents, the flag they fly and their world ranking name.
    add_player_as(world, &name, player_id(&id));
}

/// Says the player `name` was archived.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or archiving them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::archive_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was archived")]
fn the_player_was_archived(world: &mut Tournaments, name: String) {
    let id = world.player_of(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .archive_player(&id, false, by, at)
            .map_err(code_of)
    });
}

/// Says the player `name` was anonymised.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or anonymising them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::anonymise_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was anonymised")]
fn the_player_was_anonymised(world: &mut Tournaments, name: String) {
    let id = world.player_of(&name).id().clone();
    world.happened(|tournament, by, at| tournament.anonymise_player(&id, by, at).map_err(code_of));
}

/// Says the player `name` was restored.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or restoring them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::restore_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was restored")]
fn the_player_was_restored(world: &mut Tournaments, name: String) {
    let id = world.player_of(&name).id().clone();
    world.happened(|tournament, by, at| tournament.restore_player(&id, by, at).map_err(code_of));
}

/// Says the player `name` was updated to be called `called`.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or updating them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::update_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was updated to be called {string}")]
fn the_player_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let id = world.player_of(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_player(
                &id,
                &TournamentPlayerDetails {
                    name: &called,
                    ..TournamentPlayerDetails::default()
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Says the player `name` was updated to be known in the world rankings as `known`.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or updating them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::update_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was updated to be known in the world rankings as {string}")]
fn the_player_was_updated_to_be_known_as(world: &mut Tournaments, name: String, known: String) {
    let id = world.player_of(&name).id().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_player(
                &id,
                &TournamentPlayerDetails {
                    name: &name,
                    world_ranking_name: Some(&known),
                    ..TournamentPlayerDetails::default()
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Says the player `name` was updated to be tied to the world ranking player `id`, and to be as
/// they were otherwise.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or updating them is refused, or as
/// `happened` does; or the domain panics on it, which `Tournament::update_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was updated to be tied to the world ranking player {string}")]
fn the_player_was_updated_to_be_tied_to(world: &mut Tournaments, name: String, id: String) {
    let player = world.player_of(&name);
    let flag = player.flag().map(ToString::to_string);
    let known = player.world_ranking_name().map(ToString::to_string);
    world.happened(|tournament, by, at| {
        tournament
            .update_player(
                player.id(),
                &TournamentPlayerDetails {
                    name: &name,
                    representing: player.representing(),
                    handicap: player.handicap(),
                    flag: flag.as_deref(),
                    world_ranking_name: known.as_deref(),
                    world_ranking_player_id: Some(&id),
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Kept as nothing asked of the tournament would have kept it, which the site is held to reading.
///
/// # Panics
///
/// Where the stream does not make a tournament, as `stream` says or by being refused; where neither
/// the tournament nor any of its teams has a player called `name`; or where no account or no moment
/// has been named.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was kept as updated to be called {string}")]
fn the_player_was_kept_as_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    called: String,
) {
    // A player of the tournament, or else of the team that holds one of that name, as a team's
    // player's update is kept.
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    if !tournament
        .players()
        .iter()
        .any(|player| player.name().as_str() == name)
    {
        let team = team_having(&tournament, &name);
        let player = team_player_named(&team, &name);
        let (by, at) = world.kept_by();
        world.push_kept(Event::TeamPlayerUpdated(TeamPlayerUpdated {
            created_by: by,
            occurred_at: at,
            team_id: team.id().to_string(),
            player_id: player.id().to_string(),
            name: called,
            world_ranking_name: None,
            world_ranking_player_id: None,
        }));
        return;
    }
    let id = world.player_of(&name).id().to_string();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TournamentPlayerUpdated(TournamentPlayerUpdated {
        created_by: by,
        occurred_at: at,
        player_id: id,
        name: called,
        representing: None,
        handicap: None,
        flag: None,
        world_ranking_name: None,
        world_ranking_player_id: None,
    }));
}

/// Keeps the player `name` as moved to the order `order`, whether or not asking the tournament
/// would have moved them there.
///
/// # Panics
///
/// Where the stream does not make a tournament, as `stream` says or by being refused, or the
/// tournament has no player called `name`; or where no account or no moment has been named.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was moved to the order {int}")]
fn the_player_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let id = world.player_of(&name).id().to_string();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TournamentPlayerMoved(TournamentPlayerMoved {
        created_by: by,
        occurred_at: at,
        player_id: id,
        order: Number::from(order),
    }));
}

/// Kept as nothing asked of the tournament would have kept it.
///
/// # Panics
///
/// Where no account or no moment has been named.
#[given(expr = "the player {string} was kept as added as {string}")]
fn the_player_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = world.kept_by();
    world.push_kept(Event::TournamentPlayerAdded(TournamentPlayerAdded {
        created_by: by,
        occurred_at: at,
        player_id: id,
        name,
        slug: "a-player".to_owned(),
        representing: None,
        handicap: None,
        flag: None,
        world_ranking_name: None,
        world_ranking_player_id: None,
        order: Number::from(50_000),
    }));
}

/// Keeps the stream's tournament's players as spaced out, lowest order first.
///
/// # Panics
///
/// Where the stream does not make a tournament, as `stream` says or by being refused, or no account
/// or no moment has been named.
#[given("the players were spaced out")]
fn the_players_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    // In the order the domain spaces them out in: lowest order first, the archived among them.
    let mut players = tournament.players();
    players.sort_by_key(|player| player.order());
    let player_ids = players
        .iter()
        .map(|player| player.id().to_string())
        .collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TournamentPlayersSpacedOut(
        TournamentPlayersSpacedOut {
            created_by: by,
            occurred_at: at,
            player_ids,
        },
    ));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} has played no games")]
fn the_player_has_played_no_games(world: &mut Tournaments, name: String) {
    world.players_with_games.remove(&name);
}

#[given(expr = "the player {string} has played games")]
fn the_player_has_played_games(world: &mut Tournaments, name: String) {
    world.players_with_games.insert(name);
}

#[given(expr = "the update calls the player {string}")]
fn the_update_calls_the_player(world: &mut Tournaments, name: String) {
    world.player_update.name = Some(name);
}

#[given(expr = "the update has the player represent {string}")]
fn the_update_has_the_player_represent(world: &mut Tournaments, representing: String) {
    world.player_update.representing = Some(representing);
}

#[given(expr = "the update has the player fly the flag {string}")]
fn the_update_has_the_player_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.player_update.flag = Some(flag);
}

#[given(expr = "the update gives the player the handicap {string}")]
fn the_update_gives_the_player_the_handicap(world: &mut Tournaments, handicap: String) {
    world.player_update.handicap = Some(handicap);
}

#[given(expr = "the update gives the player the world ranking name {string}")]
fn the_update_gives_the_player_the_world_ranking_name(world: &mut Tournaments, name: String) {
    world.player_update.world_ranking_name = Some(name);
}

/// Has whoever asks ask as a world ranking officer for the sport `sport`.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named.
#[given(expr = "that account is a world ranking officer for {string}")]
fn that_account_is_a_world_ranking_officer_for(world: &mut Tournaments, sport: String) {
    let account = world.by().account().clone();
    world.asker = Some(Asker::WorldRankingOfficer {
        account,
        sports: vec![sport],
    });
}

/// What was kept, written over after the fact, said of a player's events.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or nothing has been kept in it; where the last thing
/// kept has no `thing` of a player that the step can write over; or where an order is not a number,
/// or is not finite.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the last thing kept has the player {word} {string}")]
fn the_last_thing_kept_has_the_player(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let order = || {
        let written = kept.parse::<f64>().expect("an order");
        Number::from_f64(written)
            .map(|number| {
                // A whole number is written as one, as the events keep it.
                if number.as_f64().is_some_and(|value| value.fract() == 0.0) {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "a kept order or number is a small whole number here, which an i64 holds exactly"
                    )]
                    Number::from(written as i64)
                } else {
                    number
                }
            })
            .expect("an order")
    };
    match (last, thing.as_str()) {
        (Event::TournamentPlayerAdded(event), "id") => event.player_id = kept,
        (Event::TournamentPlayerAdded(event), "name") => event.name = kept,
        (Event::TournamentPlayerAdded(event), "flag") => event.flag = Some(kept),
        (Event::TournamentPlayerAdded(event), "slug") => event.slug = kept,
        (Event::TournamentPlayerAdded(event), "order") => event.order = order(),
        (Event::TournamentPlayerAdded(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerUpdated(event), "id") => event.player_id = kept,
        (Event::TournamentPlayerUpdatedV2(event), "id") => event.player_id = kept,
        (Event::TournamentPlayerUpdated(event), "name") => event.name = kept,
        (Event::TournamentPlayerUpdatedV2(event), "name") => event.name = kept,
        (Event::TournamentPlayerUpdated(event), "flag") => event.flag = Some(kept),
        (Event::TournamentPlayerUpdatedV2(event), "flag") => event.flag = Some(kept),
        (Event::TournamentPlayerUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerUpdatedV2(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerArchived(event), "order") => event.order = order(),
        (Event::TournamentPlayerArchived(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerMoved(event), "order") => event.order = order(),
        (Event::TournamentPlayerMoved(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayerRestored(event), "moment") => event.occurred_at = kept,
        (Event::TournamentPlayersSpacedOut(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// Writes over the last thing kept so that it is of a player the tournament does not have.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or nothing has been kept in it; or where the last
/// thing kept is not of a player, or is the players being spaced out with none among them.
#[given("the last thing kept is of a player the tournament does not have")]
fn the_last_thing_kept_is_of_a_player_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TournamentPlayerId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TournamentPlayerUpdated(event) => event.player_id = nobody,
        Event::TournamentPlayerUpdatedV2(event) => event.player_id = nobody,
        Event::TournamentPlayerArchived(event) => event.player_id = nobody,
        Event::TournamentPlayerRestored(event) => event.player_id = nobody,
        Event::TournamentPlayerMoved(event) => event.player_id = nobody,
        Event::TournamentPlayersSpacedOut(event) => event.player_ids[0] = nobody,
        other => panic!("not what is kept of a player: {other:?}"),
    }
    world.kept = Some(stream);
}
