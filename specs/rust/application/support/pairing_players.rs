// The steps of making a doubles pair from two of a tournament's players, over the world of the
// application's features about accounts and tournaments: pairings sent through the mediator the
// application's tournaments are stood up in, of the two players the scenario names in the
// tournament it asks about, and what the pairing answered. The pair is a player, so its id is kept
// where an adding's is, and the steps of adding players ask about it. Included by the steps of
// adding a pair.
use croquetscores_application::operations::tournaments::add_pair::AddPair;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

// A player the scenario names, one it writes out as an id, or one the tournament does not have.
enum Paired<'a> {
    Called(&'a str),
    WrittenAs(&'a str),
    NotHad,
}

impl Accounts {
    // The id of the player, as it is written. One the tournament does not have is a player's id
    // nobody has. A name the tournament does not have is a mistake in the scenario, and said as
    // one, so that a scenario about an earlier refusal cannot pass by misnaming a player.
    async fn id_to_pair(&self, player: &Paired<'_>) -> String {
        let name = match player {
            Paired::WrittenAs(written) => return (*written).to_owned(),
            Paired::NotHad => return TournamentPlayerId::mint().to_string(),
            Paired::Called(name) => *name,
        };
        let looked_at = self.tournament_looked_at();
        let Some(tournament) = self.tournaments_keeping().tournament(&looked_at).await else {
            // Refused before the player is looked for, so any player's id will do.
            return TournamentPlayerId::mint().to_string();
        };
        tournament
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .map(|player| player.id().to_string())
            .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
    }

    async fn pair_the_players(&mut self, account: &str, first: &Paired<'_>, second: &Paired<'_>) {
        let tournament = self.tournament_asked_about().await;
        let first = self.id_to_pair(first).await;
        let second = self.id_to_pair(second).await;
        let command = AddPair::new(account, &tournament, &first, &second, Some(self.moment()))
            .expect("a pairing");
        let outcome = self.mediator().send(command).await;
        let answer = self.answered_or_refused(outcome);
        self.tournaments.pair_named = answer.as_ref().map(|pair| pair.name.clone());
        self.tournaments.player_added = answer.map(|pair| pair.id);
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has paired the players {string} and {string}")]
async fn has_paired(world: &mut Accounts, address: String, first: String, second: String) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(
            account.value(),
            &Paired::Called(&first),
            &Paired::Called(&second),
        )
        .await;
    assert_eq!(world.failure, None, "Pairing the players was refused.");
}

#[when(
    expr = "the reader signed in to the account for {string} pairs the players {string} and {string}"
)]
async fn pairs(world: &mut Accounts, address: String, first: String, second: String) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(
            account.value(),
            &Paired::Called(&first),
            &Paired::Called(&second),
        )
        .await;
}

#[when(expr = "the reader signed in to that account pairs the players {string} and {string}")]
async fn that_account_pairs(world: &mut Accounts, first: String, second: String) {
    let account = world.account_held();
    world
        .pair_the_players(&account, &Paired::Called(&first), &Paired::Called(&second))
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} pairs a player written as {string} with the player {string}"
)]
async fn pairs_a_first_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    second: String,
) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(
            account.value(),
            &Paired::WrittenAs(&written),
            &Paired::Called(&second),
        )
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} pairs the player {string} with a player written as {string}"
)]
async fn pairs_a_second_written_as(
    world: &mut Accounts,
    address: String,
    first: String,
    written: String,
) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(
            account.value(),
            &Paired::Called(&first),
            &Paired::WrittenAs(&written),
        )
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} pairs a player the tournament does not have with the player {string}"
)]
async fn pairs_a_first_not_had(world: &mut Accounts, address: String, second: String) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(account.value(), &Paired::NotHad, &Paired::Called(&second))
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} pairs the player {string} with a player the tournament does not have"
)]
async fn pairs_a_second_not_had(world: &mut Accounts, address: String, first: String) {
    let account = world.account_id_for(&address);
    world
        .pair_the_players(account.value(), &Paired::Called(&first), &Paired::NotHad)
        .await;
}

#[when(
    expr = "the reader signed in to the account written as {string} pairs the players {string} and {string}"
)]
async fn the_account_written_as_pairs(
    world: &mut Accounts,
    written: String,
    first: String,
    second: String,
) {
    world
        .pair_the_players(&written, &Paired::Called(&first), &Paired::Called(&second))
        .await;
}

#[then(expr = "the pair answered is called {string}")]
fn pair_is_called(world: &mut Accounts, name: String) {
    assert_eq!(
        world.tournaments.pair_named.as_deref(),
        Some(name.as_str()),
        "No pair was answered by that name: {:?}",
        world.failure
    );
}

#[then(expr = "the tournament's player {string} represents nothing")]
async fn represents_nothing(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let player = tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no player called {name}."));
    assert_eq!(player.representing(), None);
}

// Where a page shows the rule last named: beside the second player, since it is the second that
// says the first again.
#[then(expr = "that rule is about the second player")]
fn about_the_second_player(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["second"]);
}
