// The steps of moving a competition's player up or down, over the world of the application's
// features about accounts and tournaments: movings sent through the mediator the application's
// tournaments are stood up in, of the player the scenario names, or of a bye by its place or its
// order, in the competition it names, in the tournament it asks about; and whether the competition
// recorded anything more. The way to move, where the scenario writes it, is moving a team's step,
// in support/moving_teams.rs; the competition a request asks about is found as correcting one finds
// it, in support/updating_competitions.rs; and who the competition has, and in what order, is read
// back as entering a player reads it, in support/entering_players.rs. Included by the steps of
// moving a competition's player.
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayer;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

// Who a moving names: the player, as their id in the competition is written, and a bye's order.
struct Moved {
    player: String,
    bye_order: Option<i64>,
}

impl Accounts {
    async fn move_the_competition_player(
        &mut self,
        account: &str,
        competition: &str,
        moved: Moved,
        way: &str,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        // Counted so that what the moving leaves recorded can be told from what was there; where
        // the tournament asked about is not kept, there is nothing to count, and nothing is asked
        // of what was recorded.
        if self.tournament_is_kept().await {
            let id = self
                .competition_called(competition)
                .await
                .reference
                .id()
                .clone();
            self.tournaments.competition_events_before = self
                .tournaments_keeping()
                .stream_events(id.value())
                .await
                .len();
        }
        let command = MoveCompetitionPlayer::new(
            account,
            &tournament,
            &written,
            &moved.player,
            way,
            moved.bye_order,
            Some(self.moment()),
        )
        .expect("a moving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    async fn tournament_is_kept(&self) -> bool {
        let looked_at = self.tournament_looked_at();
        self.tournaments_keeping()
            .tournament(&looked_at)
            .await
            .is_some()
    }

    // The id the tournament player `name` has in the competition `competition`, as it is written;
    // where the tournament asked about is not kept, it is refused before the player is looked
    // for, so any id will do.
    async fn competition_player_written(&self, competition: &str, name: &str) -> String {
        if !self.tournament_is_kept().await {
            return CompetitionPlayerId::mint().to_string();
        }
        self.competition_player_called(competition, name)
            .await
            .to_string()
    }
}

fn named(player: String) -> Moved {
    Moved {
        player,
        bye_order: None,
    }
}

// A bye, which every bye's id names, with the order it has.
fn a_bye(order: Option<i64>) -> Moved {
    Moved {
        player: CompetitionPlayerId::bye().to_string(),
        bye_order: order,
    }
}

// Moving --------------------------------------------------------------------------------------------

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
        .move_the_competition_player(account.value(), &competition, named(player), &way)
        .await;
}

#[when(
    regex = r#"^the reader signed in to that account moves the player "([^"]*)" in "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(world: &mut Accounts, name: String, competition: String, way: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .move_the_competition_player(&account, &competition, named(player), &way)
        .await;
}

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
        .move_the_competition_player(account.value(), &competition, named(player), &way)
        .await;
}

// A player's id of the right kind, which the competition has never had.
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
        .move_the_competition_player(account.value(), &competition, named(player), &way)
        .await;
}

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
        .move_the_competition_player(account.value(), &competition, named(written), &way)
        .await;
}

// The bye at a place, named by its order there, as a page names the bye it shows at that place.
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
        )
        .await;
}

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
        .move_the_competition_player(account.value(), &competition, a_bye(Some(order)), &way)
        .await;
}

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
        .move_the_competition_player(account.value(), &competition, a_bye(None), &way)
        .await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "nothing more is recorded of the competition {string}")]
async fn nothing_more_recorded(world: &mut Accounts, competition: String) {
    let id = world
        .competition_called(&competition)
        .await
        .reference
        .id()
        .clone();
    let events = world.tournaments_keeping().stream_events(id.value()).await;
    assert_eq!(events.len(), world.tournaments.competition_events_before);
}
