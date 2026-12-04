// The steps of listing a competition's players, over the world of the application's features about
// accounts and tournaments: listings sent through the mediator the application's tournaments are
// stood up in, of the competition the scenario names, in the tournament it asks about, and what
// they answered, each player named by what the tournament calls them. The competition a request
// asks about is found as correcting one finds it, in support/updating_competitions.rs; who the
// competition has is read back as entering a player reads it, in support/entering_players.rs; the
// player as the competition keeps them, as every request about a competition's player finds them,
// in support/competition_requests.rs; and a count is named as changing a carry forward names it,
// in support/changing_carry_forwards.rs.
// Included by the steps of listing a competition's players.
use croquetscores_application::operations::competitions::players_of_competition::{
    ListedCompetitionPlayer, PlayersOfCompetition,
};
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;
use crate::changing_carry_forwards::count_called;

impl Accounts {
    async fn list_the_competition_players(&mut self, account: &str, competition: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(competition).await;
        let outcome = self
            .mediator()
            .query(PlayersOfCompetition {
                account: account.to_owned(),
                tournament,
                competition,
            })
            .await;
        self.tournaments.competition_players_listed = self.answered_or_refused(outcome);
    }

    // The players answered, once listing was not refused: a step reading them from a refused
    // listing would say there are none when the truth is that nobody was told.
    fn competition_players_answered(&self) -> &[ListedCompetitionPlayer] {
        self.tournaments
            .competition_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the players was refused: {:?}", self.failure))
    }

    fn competition_player_answered(&self, name: &str) -> &ListedCompetitionPlayer {
        self.competition_players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    fn competition_player_answered_in_place(&self, ordinal: &str) -> &ListedCompetitionPlayer {
        self.competition_players_answered()
            .get(round_index(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} player was answered."))
    }
}

// Listing ----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the players of {string}")]
async fn lists(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .list_the_competition_players(account.value(), &competition)
        .await;
}

#[when(expr = "the reader signed in to that account lists the players of {string}")]
async fn that_account_lists(world: &mut Accounts, competition: String) {
    let account = world.account_held();
    world
        .list_the_competition_players(&account, &competition)
        .await;
}

#[when(
    expr = "the reader signed in to the account written as {string} lists the players of {string}"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String, competition: String) {
    world
        .list_the_competition_players(&written, &competition)
        .await;
}

// What was answered ------------------------------------------------------------------------------

#[then(expr = "no players of the competition are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.competition_players_answered(), &[]);
}

#[then(expr = "{int} player(s) of the competition is/are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.competition_players_answered().len(), count);
}

#[then(expr = "{int} bye(s) of the competition is/are answered")]
fn so_many_byes_answered(world: &mut Accounts, count: usize) {
    let byes = world
        .competition_players_answered()
        .iter()
        .filter(|player| player.bye)
        .count();
    assert_eq!(byes, count);
}

#[then(expr = "the competition's player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.competition_player_answered(&name);
}

#[then(expr = "the {word} player of the competition answered is {string}")]
fn answered_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).name,
        name
    );
}

#[then(expr = "the competition's player {string} is answered with their id in {string}")]
async fn answered_with_their_id(world: &mut Accounts, name: String, competition: String) {
    let id = world
        .competition_player_called(&competition, &name)
        .await
        .to_string();
    assert_eq!(world.competition_player_answered(&name).id, id);
}

#[then(expr = "the competition's player {string} is answered as the tournament's player {string}")]
async fn answered_as_the_tournaments_player(world: &mut Accounts, name: String, person: String) {
    let id = world.tournament_player_called(&person).await.to_string();
    assert_eq!(
        world.competition_player_answered(&name).tournament_player,
        id
    );
}

#[then(expr = "the competition's player {string} is answered with the order they have in {string}")]
async fn answered_with_their_order(world: &mut Accounts, name: String, competition: String) {
    let order = world.competitor_as_kept(&competition, &name).await.order();
    assert_eq!(world.competition_player_answered(&name).order, order);
}

#[then(expr = "the competition's player {string} is answered as withdrawn")]
fn answered_withdrawn(world: &mut Accounts, name: String) {
    assert!(world.competition_player_answered(&name).withdrawn);
}

#[then(expr = "the competition's player {string} is answered as not withdrawn")]
fn answered_not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).withdrawn);
}

#[then(expr = "the competition's player {string} is answered as having a game in use")]
fn answered_with_a_game_in_use(world: &mut Accounts, name: String) {
    assert!(world.competition_player_answered(&name).has_games_in_use);
}

#[then(expr = "the competition's player {string} is answered as having no game in use")]
fn answered_with_no_game_in_use(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).has_games_in_use);
}

// What they carry forward --------------------------------------------------------------------------

#[then(
    regex = r#"^the competition's player "([^"]*)" is answered carrying forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of ([0-9]+)$"#
)]
fn answered_carrying_forward(world: &mut Accounts, name: String, count: String, value: u64) {
    assert_eq!(
        world
            .competition_player_answered(&name)
            .carry_forward
            .of(count_called(&count)),
        Some(value)
    );
}

#[then(
    regex = r#"^the competition's player "([^"]*)" is answered carrying forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
)]
fn answered_carrying_nothing_in(world: &mut Accounts, name: String, count: String) {
    assert_eq!(
        world
            .competition_player_answered(&name)
            .carry_forward
            .of(count_called(&count)),
        None
    );
}

#[then(expr = "the competition's player {string} is answered carrying nothing forward")]
fn answered_carrying_nothing(world: &mut Accounts, name: String) {
    assert!(
        !world
            .competition_player_answered(&name)
            .carry_forward
            .carries_anything(),
        "{name} was answered carrying something forward."
    );
}

// Who they are drawn against ---------------------------------------------------------------------

#[then(expr = "the competition's player {string} is answered as drawn against {string}")]
fn answered_drawn_against(world: &mut Accounts, name: String, other: String) {
    let other = world.competition_player_answered(&other).id.clone();
    assert_eq!(
        world.competition_player_answered(&name).drawn_against,
        Some(other)
    );
}

#[then(expr = "the competition's player {string} is answered as drawn against nobody")]
fn answered_drawn_against_nobody(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).drawn_against, None);
}

// Byes -------------------------------------------------------------------------------------------

#[then(expr = "the {word} player of the competition answered is a bye")]
fn answered_a_bye_in_place(world: &mut Accounts, ordinal: String) {
    assert!(world.competition_player_answered_in_place(&ordinal).bye);
}

#[then(expr = "the {word} player of the competition answered has the id of a bye")]
fn answered_in_place_with_the_id_of_a_bye(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).id,
        CompetitionPlayerId::bye().to_string()
    );
}

#[then(expr = "the {word} player of the competition answered is the tournament player a bye is")]
fn answered_in_place_as_the_tournament_player_a_bye_is(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world
            .competition_player_answered_in_place(&ordinal)
            .tournament_player,
        TournamentPlayerId::bye().to_string()
    );
}

#[then(expr = "the {word} player of the competition answered has no name")]
fn answered_in_place_with_no_name(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).name,
        ""
    );
}

#[then(expr = "the competition's player {string} is answered as not a bye")]
fn answered_not_a_bye(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).bye);
}

// What the tournament says of them ---------------------------------------------------------------

#[then(expr = "the competition's player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.competition_player_answered(&name).representing,
        Some(representing)
    );
}

#[then(expr = "the competition's player {string} is answered representing nothing")]
fn answered_representing_nothing(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).representing, None);
}

#[then(expr = "the competition's player {string} is answered with the handicap {string}")]
fn answered_with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(
        world.competition_player_answered(&name).handicap,
        Some(handicap)
    );
}

#[then(expr = "the competition's player {string} is answered with no handicap")]
fn answered_with_no_handicap(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).handicap, None);
}

#[then(expr = "the competition's player {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.competition_player_answered(&name).flag, Some(flag));
}

#[then(expr = "the competition's player {string} is answered flying no flag")]
fn answered_flying_none(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).flag, None);
}
