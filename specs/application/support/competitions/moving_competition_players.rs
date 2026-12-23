//! The steps of moving a competition's player up or down or to a place, over the world of the application's
//! features about accounts and tournaments: movings sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario names, or of a bye by its place or its
//! order, in the competition it names, in the tournament it asks about. The way to move, where the
//! scenario writes it, is moving a team's step, in `support/tournaments/its_teams/moving_teams.rs`;
//! the competition a request asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`; who the competition has, and in what order, is
//! read back as entering a player reads it, in `support/competitions/entering_players.rs`; and the
//! player named, and whether the competition recorded anything more, are found as every request
//! about a competition's player finds them, in `support/competitions/competition_requests.rs`.
//! Included by the steps of each feature that moves a competition's player.
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayer;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use cucumber::{given, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;
use crate::entering_players::place_counted;

/// Who a moving names: the player, as their id in the competition is written, and a bye's order.
struct Moved {
    player: String,
    bye_order: Option<i64>,
}

impl Accounts {
    /// Asks as `account` to move who `moved` names in the competition `competition` the way `way`,
    /// to the place `place` where it says one, noting what the competition recorded before, and keeps what was answered or why it was
    /// refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, it wrote no competition's id
    /// and the tournament has no competition called `competition`, the application's tournaments
    /// are not stood up or cannot be read, or the mediator
    /// panics on the request.
    async fn move_the_competition_player(
        &mut self,
        account: &str,
        competition: &str,
        moved: Moved,
        way: &str,
        place: Option<i64>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let command = MoveCompetitionPlayer::new(
            account,
            &tournament,
            &written,
            &moved.player,
            way,
            moved.bye_order,
            self.moment(),
        )
        .to_place(place);
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

fn named(player: String) -> Moved {
    Moved {
        player,
        bye_order: None,
    }
}

/// A bye, which every bye's id names, with the order it has.
///
/// # Panics
///
/// Never in practice: only where `CompetitionPlayerId::bye` does, and it says why it does not.
fn a_bye(order: Option<i64>) -> Moved {
    Moved {
        player: CompetitionPlayerId::bye().to_string(),
        bye_order: order,
    }
}

// Moving --------------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Moves the player `name` in `competition` the way `way` as the account registered at `address`,
/// and expects it moved.
///
/// # Panics
///
/// Where moving the player is refused, `address` is not an email address or no account was
/// registered at it, the tournament kept has no player called `name` in `competition`, or the
/// scenario neither wrote a tournament nor looks at one, it wrote no competition's id and the
/// tournament has no competition called `competition`, the application's tournaments are not stood
/// up or cannot be read, or the mediator panics on the request.
#[given(regex = r#"^"([^"]*)" has moved the player "([^"]*)" in "([^"]*)" (up|down)$"#)]
async fn has_moved(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(account.value(), &competition, named(player), &way, None)
        .await;
    assert_eq!(world.failure, None, "Moving the player was refused.");
}

/// Moves the player `name` in `competition` the way `way` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament kept
/// has no player called `name` in `competition`, or the scenario neither wrote a tournament nor
/// looks at one, it wrote no competition's id and the tournament has no competition called
/// `competition`, the application's tournaments are not stood up or cannot be read, or the mediator
/// panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn moves(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(account.value(), &competition, named(player), &way, None)
        .await;
}

/// Moves the player `name` in `competition` the way `way` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the tournament kept has no player called `name` in
/// `competition`, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// competition's id and the tournament has no competition called `competition`, the application's
/// tournaments are not stood up or cannot be read, or the
/// mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to that account moves the player "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(world: &mut Accounts, name: String, competition: String, way: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(&account, &competition, named(player), &way, None)
        .await;
}

/// Moves the player `name` in `competition` the way written, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament kept
/// has no player called `name` in `competition`, the scenario has written no way to move, or the
/// scenario neither wrote a tournament nor looks at one, it wrote no competition's id and the
/// tournament has no competition called `competition`, the application's tournaments are not stood
/// up or cannot be read, or the mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the player {string} in {string} the way written"
)]
async fn moves_the_way_written(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    let way = world.way_written();
    world
        .move_the_competition_player(account.value(), &competition, named(player), &way, None)
        .await;
}

// A player's id of the right kind, which the competition has never had.
/// Moves a player `competition` does not have the way `way`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `competition`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves a player the competition "([^"]*)" does not have (up|down)$"#
)]
async fn moves_one_not_had(
    world: &mut Accounts,
    address: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    let player = CompetitionPlayerId::mint().to_string();
    world
        .move_the_competition_player(account.value(), &competition, named(player), &way, None)
        .await;
}

/// Moves the player written as `written` in `competition` the way `way`, as the account registered
/// at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `competition`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player written as "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn moves_one_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition_player(account.value(), &competition, named(written), &way, None)
        .await;
}

// The bye at a place, named by its order there, as a page names the bye it shows at that place.
/// Moves the bye in the place `place` of `competition` the way `way`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, `place` is not first
/// to fifth, `competition` has no player there or one that is not a bye, the scenario looks at no
/// tournament or nothing is kept of it or of `competition`, or as `move_the_competition_player`
/// does: the scenario neither wrote a tournament nor looks at one, it wrote no competition's id and
/// the tournament has no competition called `competition`, the application's tournaments are not
/// stood up or cannot be read, or the mediator panics on the request. Where `competition_as_kept`
/// does, as it says. Otherwise never in practice: only where `Competition::all_players`,
/// `CompetitionPlayer::is_bye` or `a_bye` does, and each says why it does not.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the bye in the (\w+) place of "([^"]*)" (up|down)$"#
)]
async fn moves_the_bye_at(
    world: &mut Accounts,
    address: String,
    place: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    let holder = world
        .competition_as_kept(&competition)
        .await
        .all_players()
        .into_iter()
        .nth(round_index(&place))
        .unwrap_or_else(|| panic!("{competition} has no {place} player."));
    assert!(
        holder.is_bye(),
        "The {place} player of {competition} is not a bye."
    );
    world
        .move_the_competition_player(
            account.value(),
            &competition,
            a_bye(Some(holder.order())),
            &way,
            None,
        )
        .await;
}

/// Moves the bye with the order `order` in `competition` the way `way`, as the account registered
/// at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `competition`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request. Otherwise never in practice: only where `a_bye`
/// does, and it says why it does not.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the bye with the order (\d+) in "([^"]*)" (up|down)$"#
)]
async fn moves_the_bye_with_order(
    world: &mut Accounts,
    address: String,
    order: i64,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition_player(
            account.value(),
            &competition,
            a_bye(Some(order)),
            &way,
            None,
        )
        .await;
}

/// Moves a bye with no order in `competition` the way `way`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `competition`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request. Otherwise never in practice: only where `a_bye`
/// does, and it says why it does not.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves a bye with no order in "([^"]*)" (up|down)$"#
)]
async fn moves_a_bye_with_no_order(
    world: &mut Accounts,
    address: String,
    competition: String,
    way: String,
) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition_player(account.value(), &competition, a_bye(None), &way, None)
        .await;
}

/// Moves the player `name` in `competition` to the place `place`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, `place` is not first
/// to fifth, the tournament kept has no player called `name` in `competition`, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `competition`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" in "([^"]*)" to the (\w+) place$"#
)]
async fn moves_to_the_place(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
    place: String,
) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(
            account.value(),
            &competition,
            named(player),
            "to",
            Some(place_counted(&place)),
        )
        .await;
}

/// Moves the player `name` in `competition` to a place without saying which, as the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament kept
/// has no player called `name` in `competition`, or the scenario neither wrote a tournament nor
/// looks at one, it wrote no competition's id and the tournament has no competition called
/// `competition`, the application's tournaments are not stood up or cannot be read, or the mediator
/// panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" in "([^"]*)" to no place$"#
)]
async fn moves_to_no_place(
    world: &mut Accounts,
    address: String,
    name: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(account.value(), &competition, named(player), "to", None)
        .await;
}

/// Moves the bye in the place `from` of `competition` to the place `to`, as the account registered
/// at `address`.
///
/// # Panics
///
/// As moving the bye at a place up or down does, and where `to` is not first to fifth.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the bye in the (\w+) place of "([^"]*)" to the (\w+) place$"#
)]
async fn moves_the_bye_at_to_the_place(
    world: &mut Accounts,
    address: String,
    from: String,
    competition: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let holder = world
        .competition_as_kept(&competition)
        .await
        .all_players()
        .into_iter()
        .nth(round_index(&from))
        .unwrap_or_else(|| panic!("{competition} has no {from} player."));
    assert!(
        holder.is_bye(),
        "The {from} player of {competition} is not a bye."
    );
    world
        .move_the_competition_player(
            account.value(),
            &competition,
            a_bye(Some(holder.order())),
            "to",
            Some(place_counted(&to)),
        )
        .await;
}
