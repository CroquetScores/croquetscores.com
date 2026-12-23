//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: its
//! competitions and their players.

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, when};

use crate::held_tournaments::{HeldTournaments, millis_of};

use super::found;

/// A block of one round and a knockout of four places, each match the best of 1.
///
/// # Panics
///
/// Where `name` is not one a competition can have; or where no tournament called `tournament` was
/// created, it cannot be read back or refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to_at` says. Where `block_made` does, as it says. Otherwise
/// never in practice: only where `CompetitionName::new` or `Tournament::add_knockout` does, and
/// each says why it does not.
#[given(
    regex = r#"^an? (block|knockout) named "([^"]*)"( that allows drawn results)? is made in "([^"]*)"$"#
)]
async fn competition_made(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    draws: String,
    tournament: String,
) {
    if kind == "block" {
        block_made(
            world,
            &name,
            &tournament,
            !draws.is_empty(),
            HeldTournaments::moment(),
        )
        .await;
        return;
    }
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let called = CompetitionName::new(&name).expect("a name");
            let draw = KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("a draw");
            each.add_knockout(&id, &called, &draw, None, by, at)
        })
        .await;
}

/// A block of one round, each match the best of 1, that allows drawn results where `draws` says,
/// added at `at`.
///
/// # Panics
///
/// Where `name` is not one a competition can have, or, as `done_to_at` does, no tournament called
/// `tournament` was created, it refuses the block, or the read models do not take what it records.
/// Otherwise never in practice: only where `CompetitionName::new` or `Tournament::add_block` does,
/// and each says why it does not.
async fn block_made(
    world: &mut HeldTournaments,
    name: &str,
    tournament: &str,
    draws: bool,
    at: ReadOnlyDate,
) {
    let id = world.competition_remembered(name, tournament);
    world
        .done_to_at(tournament, at, |each, by, at| {
            let called = CompetitionName::new(name).expect("a name");
            let one = BestOf::new(1.0).expect("a best of");
            let rules = CompetitionRulesSaid {
                draws_allowed: Some(true),
                ..CompetitionRulesSaid::default()
            };
            each.add_block(
                &id,
                &called,
                one,
                Rounds::new(1.0).expect("rounds"),
                draws.then_some(&rules),
                None,
                by,
                at,
            )
        })
        .await;
}

/// A block of one round, each match the best of 1, added at `moment`, where when it was added is
/// what a scenario is about.
///
/// # Panics
///
/// Where `moment` is not a moment, or `name` is not one a competition can have; or where no
/// tournament called `tournament` was created, it cannot be read back or refuses the change, or the
/// read models do not take what it records, as `HeldTournaments::done_to_at` says. Where
/// `block_made` does, as it says.
#[given(expr = "a block named {string} is made in {string} at {string}")]
async fn block_made_at(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    moment: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    block_made(world, &name, &tournament, false, at).await;
}

/// Adds a player called `name` to `tournament`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Otherwise never in practice: only where `Tournament::add_player` does, and it says why it does
/// not.
#[given(expr = "the player {string} is made in {string}")]
async fn player_made(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = TournamentPlayerId::mint();
    world
        .games
        .players
        .push((format!("{name} of {tournament}"), id.clone()));
    world
        .done_to(&tournament, |each, by, at| {
            let details = TournamentPlayerDetails {
                name: &name,
                representing: None,
                handicap: None,
                flag: None,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            each.add_player(id, &details, by, at)
        })
        .await;
}

/// Enters the player `player` of `tournament` in `competition`.
///
/// # Panics
///
/// Where no player called `player` was added to `tournament`, or is not in it; or where no
/// competition called `competition` was made in `tournament`, either cannot be read from what it
/// recorded, the competition refuses what is done to it, or the read models do not take what it
/// records, as `HeldTournaments::done_to_competition_at` says. Where `entered_at` does, as it says.
#[given(expr = "the player {string} is entered in {string} of {string}")]
async fn player_entered(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
) {
    entered_at(
        world,
        &player,
        &competition,
        &tournament,
        HeldTournaments::moment(),
    )
    .await;
}

/// At `moment`, where when it was done is what a scenario is about.
///
/// # Panics
///
/// Where `moment` is not a moment; where no player called `player` was added to `tournament`, or is
/// not in it; or where no competition called `competition` was made in `tournament`, either cannot
/// be read from what it recorded, the competition refuses what is done to it, or the read models do
/// not take what it records, as `HeldTournaments::done_to_competition_at` says. Where `entered_at`
/// does, as it says.
#[given(expr = "the player {string} is entered in {string} of {string} at {string}")]
#[when(expr = "the player {string} is entered in {string} of {string} at {string}")]
async fn player_entered_at(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    moment: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    entered_at(world, &player, &competition, &tournament, at).await;
}

/// `player` of `tournament` entered in `competition` at `at`.
///
/// # Panics
///
/// Where no player called `player` was added to `tournament`, or is not in it, or as
/// `done_to_competition_at` does: where no competition called `competition` was made in
/// `tournament`, either cannot be read from what it recorded, the competition refuses what is done
/// to it, or the read models do not take what it records. Otherwise never in practice: only where
/// `Competition::enter_player` does, and it says why it does not.
async fn entered_at(
    world: &mut HeldTournaments,
    player: &str,
    competition: &str,
    tournament: &str,
    at: ReadOnlyDate,
) {
    let of = found(&world.games.players, &format!("{player} of {tournament}")).clone();
    let id = CompetitionPlayerId::mint();
    world.games.entries.push((
        format!("{player} in {competition} of {tournament}"),
        id.clone(),
    ));
    world
        .done_to_competition_at(competition, tournament, at, |each, with| {
            let order = with
                .tournament
                .players()
                .into_iter()
                .find(|one| *one.id() == of)
                .unwrap_or_else(|| panic!("{player} is not in {tournament}."))
                .order();
            #[expect(
                clippy::cast_precision_loss,
                reason = "a player's order is a small count, which a float holds exactly"
            )]
            let order = order as f64;
            each.enter_player(&id, &of, order, with.told, with.by, with.at)
        })
        .await;
}

/// Enters a bye in `competition` of `tournament`.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, either cannot be read from
/// what it recorded, the competition refuses what is done to it, or the read models do not take
/// what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in practice:
/// only where `Competition::enter_bye` does, and it says why it does not.
#[given(expr = "a bye is entered in {string} of {string}")]
async fn bye_entered(world: &mut HeldTournaments, competition: String, tournament: String) {
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            each.enter_bye(with.told, with.by, with.at)
        })
        .await;
}

/// Moves the player `player` in `competition` of `tournament` down, or withdraws or removes them,
/// as `what` says.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`; or where no competition called
/// `competition` was made in `tournament`, either cannot be read from what it recorded, the
/// competition refuses what is done to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only where
/// `Competition::move_player`, `Competition::remove_player` or `Competition::withdraw_player` does,
/// and each says why it does not.
#[given(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" is (moved down|withdrawn|removed)$"#
)]
async fn player_changed(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            match what.as_str() {
                "moved down" => each.move_player(&id, Direction::Down, with.told, with.by, with.at),
                "withdrawn" => each.withdraw_player(&id, with.told, with.by, with.at),
                _ => each.remove_player(&id, with.told, with.by, with.at),
            }
        })
        .await;
}

/// At `moment`, where when it was done is what a scenario is about.
///
/// # Panics
///
/// Where `moment` is not a moment; where `player` was not entered in `competition` of `tournament`;
/// or where no competition called `competition` was made in `tournament`, either cannot be read
/// from what it recorded, the competition refuses what is done to it, or the read models do not
/// take what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in
/// practice: only where `Competition::withdraw_player` does, and it says why it does not.
#[given(expr = "the player {string} in {string} of {string} is withdrawn at {string}")]
#[when(expr = "the player {string} in {string} of {string} is withdrawn at {string}")]
async fn player_withdrawn_at(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    moment: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition_at(&competition, &tournament, at, |each, with| {
            each.withdraw_player(&id, with.told, with.by, with.at)
        })
        .await;
}

/// At `moment`, where when it was done is what a scenario is about. Said to have played no games,
/// though they may have: a player who has is refused archiving, and that refusal is not what these
/// scenarios are about.
///
/// # Panics
///
/// Where `moment` is not a moment; where no player called `player` was added to `tournament`; or
/// where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Otherwise never in practice: only where `Tournament::archive_player` does, and it says why it
/// does not.
#[given(expr = "the player {string} of {string} is archived at {string}")]
#[when(expr = "the player {string} of {string} is archived at {string}")]
async fn player_archived_at(
    world: &mut HeldTournaments,
    player: String,
    tournament: String,
    moment: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    let id = found(&world.games.players, &format!("{player} of {tournament}")).clone();
    world
        .done_to_at(&tournament, at, |each, by, at| {
            each.archive_player(&id, false, by, at)
        })
        .await;
}

/// Reverses the withdrawal of the player `player` in `competition` of `tournament`.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`; or where no competition called
/// `competition` was made in `tournament`, either cannot be read from what it recorded, the
/// competition refuses what is done to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only where
/// `Competition::reverse_withdrawal` does, and it says why it does not.
#[given(expr = "the withdrawal of the player {string} in {string} of {string} is reversed")]
async fn player_withdrawal_reversed(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            each.reverse_withdrawal(&id, with.told, with.by, with.at)
        })
        .await;
}

/// Moves the first bye of `competition` of `tournament` up, or removes it, as `what` says.
///
/// # Panics
///
/// Where the competition has no bye; or where no competition called `competition` was made in
/// `tournament`, either cannot be read from what it recorded, the competition refuses what is done
/// to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only where
/// `Competition::move_bye` or `Competition::remove_bye` does, and each says why it does not.
#[given(regex = r#"^the bye of "([^"]*)" of "([^"]*)" is (moved up|removed)$"#)]
async fn bye_changed(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    what: String,
) {
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let order = *each.bye_orders().first().expect("There is no bye.");
            if what == "moved up" {
                each.move_bye(order, Direction::Up, with.told, with.by, with.at)
            } else {
                each.remove_bye(order, with.told, with.by, with.at)
            }
        })
        .await;
}
