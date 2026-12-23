//! The steps of withdrawing a competition's player, and of reversing it, over the world of the
//! application's features about accounts and tournaments: withdrawings and reversings sent through
//! the mediator the application's tournaments are stood up in, of the player the scenario names, in
//! the competition it names, in the tournament it asks about; and whether the player has withdrawn,
//! read back from where the competition is kept. Who the competition has, and in what order, are
//! read as entering a player reads them, in `support/competitions/entering_players.rs`; the player
//! named, the player as kept, and whether the competition recorded anything more, as every request
//! about a competition's player finds them, in `support/competitions/competition_requests.rs`; and
//! the competition a request asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`. Included by the steps of withdrawing a
//! competition's player.
use croquetscores_application::operations::competitions::reverse_withdrawal::ReverseWithdrawal;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayer;
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

/// Which of the two is sent: they are asked about alike, so one helper sends either.
#[derive(Debug, Clone, Copy)]
enum Asked {
    Withdrawal,
    Reversal,
}

impl Accounts {
    /// Sends the withdrawal or the reversal `asked` of `player` in the competition `competition`,
    /// from the account written as `account`, noting what the competition recorded before and what
    /// it was answered with.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament is kept but has no
    /// competition called `competition`, even where the scenario wrote the competition's id, or the
    /// mediator panics on the request.
    async fn ask_about_withdrawal(
        &mut self,
        asked: Asked,
        account: &str,
        competition: &str,
        player: &str,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        self.count_what_the_competition_recorded(competition).await;
        let at = self.moment();
        let outcome = match asked {
            Asked::Withdrawal => {
                let command = WithdrawPlayer::new(account, &tournament, &written, player, at);
                self.mediator().send(command).await
            }
            Asked::Reversal => {
                let command = ReverseWithdrawal::new(account, &tournament, &written, player, at);
                self.mediator().send(command).await
            }
        };
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Withdraws `name` from the competition `competition` from the account registered at `address`,
/// and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament is
/// kept and `name` is not in its competition `competition`, or the withdrawal was refused or cannot
/// be sent, as `ask_about_withdrawal` says.
#[given(expr = "{string} has withdrawn the player {string} from {string}")]
async fn has_withdrawn(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .ask_about_withdrawal(Asked::Withdrawal, account.value(), &competition, &player)
        .await;
    assert!(
        world.failure.is_none(),
        "Withdrawing the player was refused with {:?}.",
        world.failure
    );
}

// Withdrawing -------------------------------------------------------------------------------------

/// Withdraws `name` in the competition `competition` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament is
/// kept and `name` is not in its competition `competition`, or the request cannot be sent, as
/// `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws the player {string} in {string}"
)]
async fn withdraws(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .ask_about_withdrawal(Asked::Withdrawal, account.value(), &competition, &player)
        .await;
}

/// Withdraws `name` in the competition `competition` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the tournament is kept and `name` is not in its
/// competition `competition`, or the request cannot be sent, as `ask_about_withdrawal` says.
#[when(expr = "the reader signed in to that account withdraws the player {string} in {string}")]
async fn that_account_withdraws(world: &mut Accounts, name: String, competition: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .ask_about_withdrawal(Asked::Withdrawal, &account, &competition, &player)
        .await;
}

/// A player's id of the right kind, which the competition has never had.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws a player the competition {string} does not have"
)]
async fn withdraws_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = CompetitionPlayerId::mint().to_string();
    world
        .ask_about_withdrawal(Asked::Withdrawal, account.value(), &competition, &player)
        .await;
}

/// Withdraws the player written as `written` in the competition `competition` from the account
/// registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} withdraws the player written as {string} in {string}"
)]
async fn withdraws_one_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .ask_about_withdrawal(Asked::Withdrawal, account.value(), &competition, &written)
        .await;
}

// Reversing ---------------------------------------------------------------------------------------

/// Reverses the withdrawal of `name` in the competition `competition` from the account registered
/// at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the tournament is
/// kept and `name` is not in its competition `competition`, or the request cannot be sent, as
/// `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of the player {string} in {string}"
)]
async fn reverses(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = world.competition_player_written(&competition, &name).await;
    world
        .ask_about_withdrawal(Asked::Reversal, account.value(), &competition, &player)
        .await;
}

/// Reverses the withdrawal of `name` in the competition `competition` from the account the scenario
/// took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the tournament is kept and `name` is not in its
/// competition `competition`, or the request cannot be sent, as `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to that account reverses the withdrawal of the player {string} in {string}"
)]
async fn that_account_reverses(world: &mut Accounts, name: String, competition: String) {
    let account = world.account_held();
    let player = world.competition_player_written(&competition, &name).await;
    world
        .ask_about_withdrawal(Asked::Reversal, &account, &competition, &player)
        .await;
}

/// Reverses the withdrawal of a player the competition `competition` has never had, from the
/// account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of a player the competition {string} does not have"
)]
async fn reverses_one_not_had(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    let player = CompetitionPlayerId::mint().to_string();
    world
        .ask_about_withdrawal(Asked::Reversal, account.value(), &competition, &player)
        .await;
}

/// Reverses the withdrawal of the player written as `written` in the competition `competition` from
/// the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the request
/// cannot be sent, as `ask_about_withdrawal` says.
#[when(
    expr = "the reader signed in to the account for {string} reverses the withdrawal of the player written as {string} in {string}"
)]
async fn reverses_one_written_as(
    world: &mut Accounts,
    address: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .ask_about_withdrawal(Asked::Reversal, account.value(), &competition, &written)
        .await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks `name` has withdrawn from the competition `competition`, as it is kept.
///
/// # Panics
///
/// Where they have not, the scenario looks at no tournament or nothing is kept of it, or `name` is
/// not in a competition called `competition` whose events can be read back. Where
/// `competitor_as_kept` does, as it says.
#[then(expr = "the player {string} in {string} has withdrawn")]
async fn has_withdrawn_now(world: &mut Accounts, name: String, competition: String) {
    assert!(
        world
            .competitor_as_kept(&competition, &name)
            .await
            .withdrawn()
    );
}

/// Checks `name` has not withdrawn from the competition `competition`, as it is kept.
///
/// # Panics
///
/// Where they have, the scenario looks at no tournament or nothing is kept of it, or `name` is not
/// in a competition called `competition` whose events can be read back. Where `competitor_as_kept`
/// does, as it says.
#[then(expr = "the player {string} in {string} has not withdrawn")]
async fn has_not_withdrawn(world: &mut Accounts, name: String, competition: String) {
    assert!(
        !world
            .competitor_as_kept(&competition, &name)
            .await
            .withdrawn()
    );
}
