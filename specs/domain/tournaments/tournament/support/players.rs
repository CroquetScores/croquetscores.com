//! The steps of the tournament's features about its players: what a player is to be added as or
//! updated to, what happened to the stream's players, what is asked of a player, and what the
//! players are and what the tournament recorded of them.

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{
    Event, Number, TeamPlayerUpdated, TournamentPlayerAdded, TournamentPlayerMoved,
    TournamentPlayerUpdated, TournamentPlayersSpacedOut,
};
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::{RenameToFollow, Tournament};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};
use cucumber::{given, then, when};

use super::{
    PlayerSaid, Tournaments, code_of, direction_of, first_recorded_is, position_of, team_having,
    team_player_named,
};

/// The player of `tournament` called `name`.
///
/// # Panics
///
/// Where `tournament` has no player called `name`.
fn player_named(tournament: &Tournament, name: &str) -> TournamentPlayer {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("the tournament has no player {name}"))
        .clone()
}

/// The tournament player id written as `written`.
///
/// # Panics
///
/// Where `written` is not a tournament player id.
fn player_id(written: &str) -> TournamentPlayerId {
    TournamentPlayerId::from_str(written).expect("a tournament player id")
}

impl Tournaments {
    /// The player called `name` of the tournament the stream makes, where `player_named` is the
    /// player of a tournament in hand.
    ///
    /// # Panics
    ///
    /// Where the stream does not make a tournament, as `stream` says or by being refused, or the
    /// tournament has no player called `name`.
    fn player_of(&mut self, name: &str) -> TournamentPlayer {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        player_named(&tournament, name)
    }
}

#[given(expr = "the tournament player id {string}")]
fn the_tournament_player_id(world: &mut Tournaments, id: String) {
    world.player.id = Some(id);
}

#[given(expr = "the player is to represent {string}")]
fn the_player_is_to_represent(world: &mut Tournaments, representing: String) {
    world.player.representing = Some(representing);
}

#[given(expr = "the player is to fly the flag {string}")]
fn the_player_is_to_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.player.flag = Some(flag);
}

#[given(expr = "the player is to have the handicap {string}")]
fn the_player_is_to_have_the_handicap(world: &mut Tournaments, handicap: String) {
    world.player.handicap = Some(handicap);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn the_player_is_to_have_the_world_ranking_name(world: &mut Tournaments, name: String) {
    world.player.world_ranking_name = Some(name);
}

/// Says the player is to be tied to nobody, whatever the scenario said before.
#[given("the player is to be tied to no world ranking player")]
fn the_player_is_to_be_tied_to_nobody(world: &mut Tournaments) {
    world.player.world_ranking_player_id = None;
}

#[given(expr = "the world ranking player renamed was called {string}")]
fn the_world_ranking_player_renamed_was_called(world: &mut Tournaments, was: String) {
    world.renamed_was = was;
}

/// Says the rankings knew the player called `name` by name as the world ranking player renamed.
///
/// # Panics
///
/// As `Tournaments::player_of` says: where the stream makes no tournament, or it has no player
/// called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the rankings knew the player {string} by name as the world ranking player renamed")]
fn the_rankings_knew_the_player_by_name(world: &mut Tournaments, name: String) {
    let id = world.player_of(&name).id().value().to_owned();
    world.known_by_name.push(id);
}

/// Says the rankings renamed the world ranking player whose id is `id` to `renamed`, and the
/// stream's tournament followed it.
///
/// # Panics
///
/// As `Tournaments::happened` says: where the stream makes no tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the rename of {string} to {string} was followed")]
fn the_rename_was_followed(world: &mut Tournaments, id: String, renamed: String) {
    let (was, known_by_name) = (world.renamed_was.clone(), world.known_by_name.clone());
    world.happened(|tournament, _, at| {
        tournament.follow_world_ranking_rename(
            &RenameToFollow {
                world_ranking_player_id: &id,
                was: &was,
                name: &renamed,
                known_by_name: &known_by_name,
            },
            at,
        );
        Ok(())
    });
}

/// Has the tournament follow the rankings' rename of the world ranking player whose id is `id` to
/// `renamed`, which nobody asks for.
///
/// # Panics
///
/// Where the scenario has no tournament or names no moment, as `Tournaments::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the rename of {string} to {string} is followed")]
fn the_rename_is_followed(world: &mut Tournaments, id: String, renamed: String) {
    let (was, known_by_name) = (world.renamed_was.clone(), world.known_by_name.clone());
    world.ask(|tournament, _, at| {
        tournament.follow_world_ranking_rename(
            &RenameToFollow {
                world_ranking_player_id: &id,
                was: &was,
                name: &renamed,
                known_by_name: &known_by_name,
            },
            at,
        );
        Ok(())
    });
}

#[given(expr = "the player is to be tied to the world ranking player {string}")]
fn the_player_is_to_be_tied_to(world: &mut Tournaments, id: String) {
    world.player.world_ranking_player_id = Some(id);
}

#[given(expr = "the update ties the player to the world ranking player {string}")]
fn the_update_ties_the_player_to(world: &mut Tournaments, id: String) {
    world.player_update.world_ranking_player_id = Some(id);
}

#[given(expr = "the change ties the player to the world ranking player {string}")]
fn the_change_ties_the_player_to(world: &mut Tournaments, id: String) {
    world.change_ties_to = Some(id);
}

/// Says the player `name` was added to the stream's tournament as `id`, as the scenario says the
/// player is to be.
///
/// # Panics
///
/// Where adding the player is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::add_player` says never happens in practice.
fn add_player_as(world: &mut Tournaments, name: &str, id: TournamentPlayerId) {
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

// What it is asked of a player ------------------------------------------------------

/// Asks the tournament to add the player `name`, as the scenario says the player is to be.
///
/// # Panics
///
/// Where the id the scenario gives the player is not a tournament player id, or the scenario has no
/// tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics on it,
/// which `Tournament::add_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is added")]
fn the_player_is_added(world: &mut Tournaments, name: String) {
    let said = world.player.clone();
    let id = said
        .id
        .as_deref()
        .map_or_else(TournamentPlayerId::mint, player_id);
    world.ask(|tournament, by, at| {
        tournament
            .add_player(
                id,
                &TournamentPlayerDetails {
                    name: &name,
                    representing: said.representing.as_deref(),
                    handicap: None,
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

/// What `player` is, said again with what the scenario's update changes.
fn update_details<'a>(
    said: &'a PlayerSaid,
    player: Option<&'a TournamentPlayer>,
    flag: Option<&'a str>,
    name: &'a str,
) -> TournamentPlayerDetails<'a> {
    TournamentPlayerDetails {
        name: said.name.as_deref().unwrap_or(name),
        representing: said
            .representing
            .as_deref()
            .or(player.and_then(TournamentPlayer::representing)),
        handicap: said
            .handicap
            .as_deref()
            .or(player.and_then(TournamentPlayer::handicap)),
        flag: said.flag.as_deref().or(flag),
        world_ranking_name: said.world_ranking_name.as_deref(),
        // Said again only where the update says it, as a dialog sends it only where it was
        // chosen: an update that does not says the player is tied to nobody.
        world_ranking_player_id: said.world_ranking_player_id.as_deref(),
    }
}

/// Asks the tournament to update the player known by `id` as the scenario's update says, keeping
/// what it does not say as that player has it.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::update_player` says never happens in practice.
fn update_the_player(world: &mut Tournaments, id: &TournamentPlayerId) {
    let said = world.player_update.clone();
    world.ask(|tournament, by, at| {
        // The player is read from the tournament in hand, whichever player the id is, so that an
        // update by id keeps what that player has rather than what another does. Where the
        // tournament has no such player there is nothing of theirs to keep, and the domain refuses
        // the id before it reads the name, so no name is given.
        let player = tournament
            .players()
            .into_iter()
            .find(|player| player.id() == id)
            .cloned();
        let name = player
            .as_ref()
            .map_or_else(String::new, |player| player.name().to_string());
        let flag = player
            .as_ref()
            .and_then(|player| player.flag().map(ToString::to_string));
        let world_ranking_name = player
            .as_ref()
            .and_then(|player| player.world_ranking_name().map(ToString::to_string));
        let mut details = update_details(&said, player.as_ref(), flag.as_deref(), &name);
        details.world_ranking_name = said
            .world_ranking_name
            .as_deref()
            .or(world_ranking_name.as_deref());
        tournament
            .update_player(id, &details, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to update the player `name` as the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or as
/// `update_the_player` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is updated")]
fn the_player_is_updated(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    update_the_player(world, &id);
}

/// Asks the tournament to update the player known by `id` as the scenario's update says.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `update_the_player` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is updated by their id")]
fn the_player_is_updated_by_their_id(world: &mut Tournaments, id: String) {
    update_the_player(world, &player_id(&id));
}

/// Asks the tournament to anonymise the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is anonymised")]
fn the_player_is_anonymised(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    world.ask(|tournament, by, at| tournament.anonymise_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to anonymise the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment,
/// or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is anonymised by their id")]
fn the_player_is_anonymised_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| tournament.anonymise_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to archive the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::archive_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is archived")]
fn the_player_is_archived(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let has_games = world.players_with_games.contains(&name);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, has_games, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to archive the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::archive_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is archived by their id")]
fn the_player_is_archived_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, false, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to restore the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::restore_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is restored")]
fn the_player_is_restored(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    world.ask(|tournament, by, at| tournament.restore_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to restore the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::restore_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is restored by their id")]
fn the_player_is_restored_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| tournament.restore_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to move the player `name` up or down.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::move_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is moved (up|down)$"#)]
fn the_player_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let direction = direction_of(&direction);
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, direction, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to put the player `name` in the place `ordinal` names among those in use.
///
/// # Panics
///
/// Where the tournament has no player called `name`, `ordinal` names no place, or the scenario has
/// no tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics on
/// it, which `Tournament::place_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#)]
fn the_player_is_put_in_the_place(world: &mut Tournaments, name: String, ordinal: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let place = i64::try_from(position_of(&ordinal) + 1).expect("five places fit");
    world.ask(|tournament, by, at| tournament.place_player(&id, place, by, at).map_err(code_of));
}

/// Asks the tournament to move the player known by `id` up.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::move_player`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is moved up by their id")]
fn the_player_is_moved_up_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, Direction::Up, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to change the world ranking name of the player `name` to `changed`.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::change_world_ranking_name` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the world ranking name of the player {string} is changed to {string}")]
fn the_world_ranking_name_of_the_player_is_changed_to(
    world: &mut Tournaments,
    name: String,
    changed: String,
) {
    // A player there is not is found by a name the tournament has no player of, and so by an
    // id it has none of.
    let id = world
        .tournament()
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map_or_else(TournamentPlayerId::mint, |player| player.id().clone());
    let tie = world.change_ties_to.clone();
    world.ask(|tournament, by, at| {
        tournament
            .change_world_ranking_name(&id, &changed, tie.as_deref(), by, at)
            .map_err(code_of)
    });
}

// What it recorded, and what the players are ------------------------------------------

/// Checks that the first thing the tournament recorded is a player being added.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being added")]
fn the_first_thing_it_recorded_is_a_player_being_added(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerAdded(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being updated")]
fn the_first_thing_it_recorded_is_a_player_being_updated(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerUpdatedV2(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated, and that it says
/// the account `account` caused it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first thing it recorded is a player being updated, caused by the account {string}"
)]
fn the_first_thing_it_recorded_is_a_player_being_updated_by(
    world: &mut Tournaments,
    account: String,
) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerUpdatedV2(updated)
            if updated.created_by.as_deref() == Some(account.as_str()))
    });
}

/// Checks that the first thing the tournament recorded is a player being updated, in the kind of
/// update that can say no account caused it, and that it says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being updated, caused by no account")]
fn the_first_thing_it_recorded_is_a_player_being_updated_by_nobody(world: &mut Tournaments) {
    first_recorded_is(
        world,
        |event| matches!(event, Event::TournamentPlayerUpdatedV2(updated) if updated.created_by.is_none()),
    );
}

/// Checks that the first thing the tournament recorded is a player being anonymised.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being anonymised")]
fn the_first_thing_it_recorded_is_a_player_being_anonymised(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerAnonymised(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being archived")]
fn the_first_thing_it_recorded_is_a_player_being_archived(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerArchived(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being restored.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being restored")]
fn the_first_thing_it_recorded_is_a_player_being_restored(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerRestored(_))
    });
}

/// Checks that the first thing the tournament recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player being moved")]
fn the_first_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayerMoved(_))
    });
}

/// Checks that the first thing the tournament recorded is its players being spaced out.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is the players being spaced out")]
fn the_first_thing_it_recorded_is_the_players_being_spaced_out(world: &mut Tournaments) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TournamentPlayersSpacedOut(_))
    });
}

/// Checks that the second thing the tournament recorded is a player being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a player being
/// moved.
#[then("the second thing it recorded is a player being moved")]
fn the_second_thing_it_recorded_is_a_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TournamentPlayerMoved(_))),
        "{recorded:?}"
    );
}

/// Checks that the tournament has no players.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then("the tournament has no players")]
fn the_tournament_has_no_players(world: &mut Tournaments) {
    assert!(world.tournament().players().is_empty());
}

/// Checks that the tournament has the player `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has the player {string}")]
fn the_tournament_has_the_player(world: &mut Tournaments, name: String) {
    player_named(world.tournament(), &name);
}

/// Checks that the tournament has no player called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has no player {string}")]
fn the_tournament_has_no_player(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .players()
            .iter()
            .all(|player| player.name().as_str() != name)
    );
}

/// Checks that the tournament's player `name` is known by the id `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is known
/// by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is known by {string}")]
fn the_tournaments_player_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(player_named(world.tournament(), &name).id().value(), id);
}

/// Checks that the tournament's player `name` represents `representing`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player
/// represents another or nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} represents {string}")]
fn the_tournaments_player_represents(world: &mut Tournaments, name: String, representing: String) {
    assert_eq!(
        player_named(world.tournament(), &name).representing(),
        Some(representing.as_str())
    );
}

/// Checks that the tournament's player `name` flies the flag `flag`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player flies
/// another flag or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} flies the flag {string}")]
fn the_tournaments_player_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks that the tournament's player `name` has the world ranking name `known`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another world ranking name or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the world ranking name {string}")]
fn the_tournaments_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    known: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the tournament's player `name` is tied to the world ranking player `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is tied
/// to another world ranking player or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is tied to the world ranking player {string}")]
fn the_tournaments_player_is_tied_to(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(
        player_named(world.tournament(), &name).world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks that the tournament's player `name` is tied to no world ranking player.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is tied
/// to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} is tied to no world ranking player")]
fn the_tournaments_player_is_tied_to_nobody(world: &mut Tournaments, name: String) {
    assert_eq!(
        player_named(world.tournament(), &name).world_ranking_player_id(),
        None
    );
}

/// Checks that the tournament's player `name` has the handicap `handicap`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another handicap or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the handicap {string}")]
fn the_tournaments_player_has_the_handicap(
    world: &mut Tournaments,
    name: String,
    handicap: String,
) {
    assert_eq!(
        player_named(world.tournament(), &name).handicap(),
        Some(handicap.as_str())
    );
}

/// Checks that the tournament's player `name` has no handicap.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has a
/// handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has no handicap")]
fn the_tournaments_player_has_no_handicap(world: &mut Tournaments, name: String) {
    // Said of a player added with none, so that a handicap given to another player by an update
    // and landing on this one is seen.
    assert_eq!(player_named(world.tournament(), &name).handicap(), None);
}

/// Checks that the tournament's player `name` has the slug `slug`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the slug {string}")]
fn the_tournaments_player_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(
        player_named(world.tournament(), &name).slug().as_str(),
        slug
    );
}

/// Checks that the tournament's player `name` has the order `order`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player has
/// another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's player {string} has the order {int}")]
fn the_tournaments_player_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(player_named(world.tournament(), &name).order(), order);
}

/// Checks that the tournament's player `name` is, or is not, archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or the player is not
/// what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's player "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_player_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        player_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

/// Checks that the tournament's player at `index`, the first being 0, is called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player there, or the one there is called
/// otherwise.
fn nth_player_is(world: &Tournaments, index: usize, name: &str) {
    let players = world.tournament().players();
    assert_eq!(
        players.get(index).map(|player| player.name().as_str()),
        Some(name)
    );
}

/// Checks that the tournament's first player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no first player, or the first is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's first player is {string}")]
fn the_tournaments_first_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 0, &name);
}

/// Checks that the tournament's second player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no second player, or the second is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's second player is {string}")]
fn the_tournaments_second_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 1, &name);
}

/// Checks that the tournament's third player is `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no third player, or the third is called
/// otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's third player is {string}")]
fn the_tournaments_third_player_is(world: &mut Tournaments, name: String) {
    nth_player_is(world, 2, &name);
}

// The side of a pair a step names, as it writes it.
fn side_named(written: &str) -> PairSide {
    match written {
        "first" => PairSide::First,
        "second" => PairSide::Second,
        other => panic!("{other} is no side of a pair"),
    }
}

/// Says the `side` side of the pair `name` was anonymised.
///
/// # Panics
///
/// Where the stream's tournament has no player called `name`, or anonymising the side is refused,
/// or as `happened` does; or the domain panics on it, which `Tournament::anonymise_pair_side` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (first|second) side of the player "([^"]*)" was anonymised$"#)]
fn the_side_of_the_player_was_anonymised(world: &mut Tournaments, side: String, name: String) {
    let id = world.player_of(&name).id().clone();
    let side = side_named(&side);
    world.happened(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, side, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to anonymise the `side` side of the pair `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_pair_side` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the (first|second) side of the player "([^"]*)" is anonymised$"#)]
fn the_side_of_the_player_is_anonymised(world: &mut Tournaments, side: String, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let side = side_named(&side);
    world.ask(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, side, by, at)
            .map_err(code_of)
    });
}

// The pair with the long partner, by the start of its name, which is all of it a scenario can say.
const LONG_PAIR: &str = "Al & ";

/// Says a pair of `first` and a partner of `count` letters was added to the stream's tournament as
/// `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `add_player_as` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} paired with a partner whose name is {int} letters long was added to it as {string}"
)]
fn the_long_pair_was_added(world: &mut Tournaments, first: String, count: usize, id: String) {
    let name = format!("{first} & {}", "b".repeat(count));
    let said = std::mem::take(&mut world.player);
    add_player_as(world, &name, player_id(&id));
    world.player = said;
}

/// Asks the tournament to anonymise the first side of the pair with the long partner.
///
/// # Panics
///
/// Where the tournament has no such pair, or as `ask` says.
#[when("the first side of the pair with the long partner is anonymised")]
fn the_side_of_the_long_pair_is_anonymised(world: &mut Tournaments) {
    let id = world
        .tournament()
        .players()
        .into_iter()
        .find(|player| player.name().as_str().starts_with(LONG_PAIR))
        .expect("the pair with the long partner")
        .id()
        .clone();
    world.ask(|tournament, by, at| {
        tournament
            .anonymise_pair_side(&id, PairSide::First, by, at)
            .map_err(code_of)
    });
}
