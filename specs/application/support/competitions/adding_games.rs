//! The steps of adding a game's score to a competition, over the world of the application's
//! features about accounts and tournaments: addings sent through the mediator the application's
//! tournaments are stood up in, of a game between the players the scenario names, in the
//! competition it names, in the tournament it asks about, with the scores or the hoops and targets
//! it typed, less any part it said to leave out; and the games the competition has, read back from
//! where it is kept. A player is the competition's by the id it gave them, or, in a test, a team's
//! by their id in it. The competition a request asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`, and who it has as entering a player reads it,
//! in `support/competitions/entering_players.rs`. Included by the steps of each feature that adds a
//! game.
use croquetscores_application::operations::competitions::add_game::{AddGame, GameRequest};
use croquetscores_application::operations::competitions::advantage_scores::{ScoresAsked, Typed};
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, Game, GameId};
use croquetscores_domain::tournaments::tournament::CompetitionShape;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::about;

/// Who a game is between, as a scenario says them: a player by their name, or one written as the
/// scenario wrote them.
pub(crate) enum Side<'a> {
    Named(&'a str),
    Written(String),
}

/// What a scenario types for a game: the two scores, or, in an Advantage game, each side's hoops
/// and target.
pub(crate) enum Typing<'a> {
    Scores(&'a str, &'a str),
    Advantage([&'a str; 4]),
}

impl Accounts {
    /// Whether the competition `name` of the tournament looked at is a test, whose players are its
    /// teams'.
    ///
    /// # Panics
    ///
    /// Where the tournament looked at has no competition called `name`, as
    /// `Accounts::competition_called` says.
    async fn is_a_test(&self, name: &str) -> bool {
        matches!(
            self.competition_called(name).await.shape,
            CompetitionShape::Test { .. }
        )
    }

    /// The id `name` plays the competition `competition` by, as it is written: in a test, their id
    /// in their team, and in any other competition the id it gave them. Where the tournament asked
    /// about is not kept, it is refused before the player is looked for, so any id will do.
    ///
    /// # Panics
    ///
    /// Where the tournament asked about is kept and `name` does not play `competition`, as
    /// `Accounts::game_player_called` says; or where the scenario looks at no tournament, or the
    /// application's tournaments are not stood up.
    pub(crate) async fn game_player_written(&self, competition: &str, side: Side<'_>) -> String {
        let name = match side {
            Side::Written(written) => return written,
            Side::Named(name) => name,
        };
        if !self.tournament_is_kept().await {
            return CompetitionPlayerId::mint().to_string();
        }
        self.game_player_called(competition, name).await.to_string()
    }

    /// The id `name` plays the competition `competition` by.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no competition
    /// called `competition`, or `name` does not play it: in a test, no team of the tournament has a
    /// player called `name`, and in any other competition, `name` is not in it.
    pub(crate) async fn game_player_called(
        &self,
        competition: &str,
        name: &str,
    ) -> CompetitionPlayerId {
        if self.is_a_test(competition).await {
            let tournament = self.the_tournament().await;
            let player = tournament
                .teams()
                .into_iter()
                .flat_map(|team| team.players().into_iter().cloned().collect::<Vec<_>>())
                .find(|player| player.name().as_str() == name)
                .unwrap_or_else(|| panic!("No team of the tournament has a player called {name}."));
            return CompetitionPlayerId::from(player.id());
        }
        self.competition_player_called(competition, name).await
    }

    /// Sent with what the scenario typed, less what it said to leave out, which is then forgotten
    /// so that the next adding says its own.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament and has written none, the application's
    /// tournaments are not stood up, reading the tournament's events fails, the tournament is kept
    /// and has no competition called `competition` or no player in it called `winner` or `loser`, a
    /// part the scenario said to leave out is not a part of a game, or the mediator panics in
    /// sending the adding, as `Mediator::send` says.
    pub(crate) async fn add_the_game(
        &mut self,
        account: &str,
        competition: &str,
        (winner, loser): (Side<'_>, Side<'_>),
        typing: Typing<'_>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (written, _, _) = self.competition_to_update(competition).await;
        let winner = self.game_player_written(competition, winner).await;
        let loser = self.game_player_written(competition, loser).await;
        // Counted where there is a tournament to count, so that what the request leaves recorded
        // can be told from what was there before.
        if self.tournament_is_kept().await {
            let looked_at = self.tournament_looked_at();
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let scores = scores_typed(&typing);
        let mut game = GameRequest {
            winner: Some(winner),
            loser: Some(loser),
            scores,
        };
        for part in std::mem::take(&mut self.tournaments.game_parts_left_out) {
            leave_out(&mut game, &part);
        }
        let command = AddGame::new(account, &tournament, &written, game, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.game_added = self.answered_or_refused(outcome);
    }

    /// The game in use in the competition `competition` in which `winner` beat `loser`, as it is
    /// kept.
    ///
    /// # Panics
    ///
    /// Where `competition` has no game of `winner` beating `loser`, or as
    /// `Accounts::game_player_called` and `Accounts::competition_as_kept` do: where the scenario
    /// looks at no tournament, nothing is kept of it, it has no competition called `competition`,
    /// or `winner` or `loser` does not play it.
    pub(crate) async fn game_kept(&self, competition: &str, winner: &str, loser: &str) -> Game {
        let winner_id = self.game_player_called(competition, winner).await;
        let loser_id = self.game_player_called(competition, loser).await;
        self.competition_as_kept(competition)
            .await
            .games()
            .iter()
            .find(|game| game.winner() == &winner_id && game.loser() == &loser_id)
            .cloned()
            .unwrap_or_else(|| panic!("{competition} has no game of {winner} beating {loser}."))
    }

    // Both ways a scenario says a game's scores are read alike, since what is kept is the same.
    /// Checks the game in `competition` in which `winner` beat `loser` is kept scored
    /// `winner_score` to `loser_score`.
    ///
    /// # Panics
    ///
    /// Where it is kept with other scores, or the tournament looked at has no competition called
    /// `competition`, it has no player called `winner` or `loser`, or it has no game of `winner`
    /// beating `loser`, as `Accounts::game_kept` says.
    pub(crate) async fn game_kept_scored(
        &self,
        competition: &str,
        winner: &str,
        loser: &str,
        winner_score: &str,
        loser_score: &str,
    ) {
        let game = self.game_kept(competition, winner, loser).await;
        assert_eq!(
            (
                game.winner_score().to_string(),
                game.loser_score().to_string()
            ),
            (winner_score.to_owned(), loser_score.to_owned())
        );
    }
}

/// What a scenario typed, as a request for a game says it.
pub(crate) fn scores_typed(typing: &Typing<'_>) -> ScoresAsked {
    let text = |typed: &str| Some(typed.to_owned());
    let hoops = |typed: &str| Some(Typed::Text(typed.to_owned()));
    match typing {
        Typing::Scores(winner, loser) => ScoresAsked {
            winner_score: text(winner),
            loser_score: text(loser),
            ..ScoresAsked::default()
        },
        Typing::Advantage([winner_hoops, winner_target, loser_hoops, loser_target]) => {
            ScoresAsked {
                winner_hoops: hoops(winner_hoops),
                winner_target: hoops(winner_target),
                loser_hoops: hoops(loser_hoops),
                loser_target: hoops(loser_target),
                ..ScoresAsked::default()
            }
        }
    }
}

/// The field a part of a game is read from, by the words a scenario says it in.
///
/// # Panics
///
/// Where `part` is not a part of a game.
fn field_of(part: &str) -> &'static str {
    match part {
        "winner" => "winner",
        "winner's score" => "winnerScore",
        "loser" => "loser",
        "loser's score" => "loserScore",
        "winner's hoops" => "winnerHoops",
        "winner's target" => "winnerTarget",
        "loser's hoops" => "loserHoops",
        "loser's target" => "loserTarget",
        _ => panic!("{part} is not a part of a game."),
    }
}

/// Leaves the part of `game` a scenario says in the words `part` out of it.
///
/// # Panics
///
/// Where `part` is not a part of a game.
pub(crate) fn leave_out(game: &mut GameRequest, part: &str) {
    let scores = &mut game.scores;
    match field_of(part) {
        "winner" => game.winner = None,
        "loser" => game.loser = None,
        "winnerScore" => scores.winner_score = None,
        "loserScore" => scores.loser_score = None,
        "winnerHoops" => scores.winner_hoops = None,
        "winnerTarget" => scores.winner_target = None,
        "loserHoops" => scores.loser_hoops = None,
        _ => scores.loser_target = None,
    }
}

// What the next game is to be -------------------------------------------------------------------

#[given(
    regex = r"^the game is to leave out its (winner|winner's score|loser|loser's score|winner's hoops|winner's target|loser's hoops|loser's target)$"
)]
fn to_leave_out(world: &mut Accounts, part: String) {
    world.tournaments.game_parts_left_out.push(part);
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Adds the game of `winner` beating `loser` by the scores typed to `competition`, as the account
/// at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the game is
/// refused, the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, the tournament is kept and has no
/// competition called `competition` or no player in it called `winner` or `loser`, a part the
/// scenario said to leave out is not a part of a game, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[given(
    regex = r#"^"([^"]*)" has added the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) in "([^"]*)"$"#
)]
async fn has_added(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
    assert_eq!(world.failure, None, "Adding the game was refused.");
}

// Not refused, as adding a game by its scores is not. Each score is quoted, so that it can be one
// a scorer typed with spaces in it.
/// Adds the game of `winner` beating `loser` by the scores typed, quoted, to `competition`, as the
/// account at `address`.
///
/// # Panics
///
/// As `has_added` does: where `address` is not an email address or no account was registered at it,
/// adding the game is refused, the scenario looks at no tournament and has written none, the
/// application's tournaments are not stood up, reading the tournament's events fails, the
/// tournament is kept and has no competition called `competition` or no player in it called
/// `winner` or `loser`, a part the scenario said to leave out is not a part of a game, or the
/// mediator panics in sending the adding, as `Mediator::send` says.
#[given(
    expr = "{string} has added the game of {string} beating {string} typed as {string} to {string} in {string}"
)]
async fn has_added_typed_as(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
) {
    has_added(
        world,
        address,
        winner,
        loser,
        winner_score,
        loser_score,
        competition,
    )
    .await;
}

// Not refused, as adding a game by its scores is not.
/// Adds the Advantage game of `winner` beating `loser` by each side's hoops and target to
/// `competition`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the game is
/// refused, the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, the tournament is kept and has no
/// competition called `competition` or no player in it called `winner` or `loser`, a part the
/// scenario said to leave out is not a part of a game, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[given(
    regex = r#"^"([^"]*)" has added the Advantage game of "([^"]*)" beating "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) in "([^"]*)"$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn has_added_advantage(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Advantage([&winner_hoops, &winner_target, &loser_hoops, &loser_target]),
        )
        .await;
    assert_eq!(world.failure, None, "Adding the game was refused.");
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the game of `winner` beating `loser` by the scores typed to `competition`, as the account
/// at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, the tournament is kept and has no competition called
/// `competition` or no player in it called `winner` or `loser`, a part the scenario said to leave
/// out is not a part of a game, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" adds the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) in "([^"]*)"$"#
)]
async fn adds(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Adds the game of `winner` beating `loser` by the scores typed to `competition`, as the account
/// the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament and has written
/// none, the application's tournaments are not stood up, reading the tournament's events fails, the
/// tournament is kept and has no competition called `competition` or no player in it called
/// `winner` or `loser`, a part the scenario said to leave out is not a part of a game, or the
/// mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    regex = r#"^the reader signed in to that account adds the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) in "([^"]*)"$"#
)]
async fn that_account_adds(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
) {
    let account = world.account_held();
    world
        .add_the_game(
            &account,
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

/// Adds the game of `winner` beating `loser` by the scores typed to `competition`, as the account
/// written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, the tournament is kept and has no
/// competition called `competition` or no player in it called `winner` or `loser`, a part the
/// scenario said to leave out is not a part of a game, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" adds the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) in "([^"]*)"$"#
)]
async fn the_account_written_as_adds(
    world: &mut Accounts,
    written: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
) {
    world
        .add_the_game(
            &written,
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Scores(&winner_score, &loser_score),
        )
        .await;
}

// A player's id of the right kind, which the competition has never had. Won 26 to 17, as nothing
// here turns on the scores.
/// Adds the game of `winner` beating a player `competition` does not have, as the account at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, the tournament is kept and has no competition called
/// `competition` or no player in it called `winner`, a part the scenario said to leave out is not a
/// part of a game, or the mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the game of {string} beating a player the competition {string} does not have"
)]
async fn adds_against_one_not_had(
    world: &mut Accounts,
    address: String,
    winner: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (
                Side::Named(&winner),
                Side::Written(CompetitionPlayerId::mint().to_string()),
            ),
            Typing::Scores("26", "17"),
        )
        .await;
}

// Won 26 to 17, as nothing here turns on the scores.
/// Adds the game of `winner` beating the player written as `written` to `competition`, as the
/// account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, the tournament is kept and has no competition called
/// `competition` or no player in it called `winner`, a part the scenario said to leave out is not a
/// part of a game, or the mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account for {string} adds the game of {string} beating the player written as {string} in {string}"
)]
async fn adds_against_one_written_as(
    world: &mut Accounts,
    address: String,
    winner: String,
    written: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (Side::Named(&winner), Side::Written(written)),
            Typing::Scores("26", "17"),
        )
        .await;
}

/// Each side's hoops and target as they were typed, a "w" after either among them.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, the tournament is kept and has no competition called
/// `competition` or no player in it called `winner` or `loser`, a part the scenario said to leave
/// out is not a part of a game, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" adds the Advantage game of "([^"]*)" beating "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) in "([^"]*)"$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn adds_advantage(
    world: &mut Accounts,
    address: String,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .add_the_game(
            account.value(),
            &competition,
            (Side::Named(&winner), Side::Named(&loser)),
            Typing::Advantage([&winner_hoops, &winner_target, &loser_hoops, &loser_target]),
        )
        .await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks the last adding was answered with the id of the game of `winner` beating `loser` in
/// `competition`.
///
/// # Panics
///
/// Where it was refused or answered with another id, or the tournament looked at has no competition
/// called `competition`, it has no player called `winner` or `loser`, or it has no game of `winner`
/// beating `loser`, as `Accounts::game_kept` says.
#[then(expr = "it is answered with the id of the game of {string} beating {string} in {string}")]
async fn answered_with_the_id(
    world: &mut Accounts,
    winner: String,
    loser: String,
    competition: String,
) {
    let id: GameId = world
        .game_kept(&competition, &winner, &loser)
        .await
        .id()
        .clone();
    assert_eq!(world.tournaments.game_added, Some(id));
}

/// Checks `competition` has the game of `winner` beating `loser`, scored as the scenario says.
///
/// # Panics
///
/// Where it is kept with other scores, or the tournament looked at has no competition called
/// `competition`, it has no player called `winner` or `loser`, or it has no game of `winner`
/// beating `loser`, as `Accounts::game_kept` says.
#[then(
    regex = r#"^the competition "([^"]*)" has the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
async fn has_the_game(
    world: &mut Accounts,
    competition: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    world
        .game_kept_scored(&competition, &winner, &loser, &winner_score, &loser_score)
        .await;
}

/// Checks `competition` has the game of `winner` beating `loser`, kept as the scenario says.
///
/// # Panics
///
/// Where it is kept with other scores, or the tournament looked at has no competition called
/// `competition`, it has no player called `winner` or `loser`, or it has no game of `winner`
/// beating `loser`, as `Accounts::game_kept` says.
#[then(
    expr = "the competition {string} has the game of {string} beating {string} kept as {string} to {string}"
)]
async fn has_the_game_kept_as(
    world: &mut Accounts,
    competition: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    world
        .game_kept_scored(&competition, &winner, &loser, &winner_score, &loser_score)
        .await;
}

/// Checks the rule last named is about the part of a game `part`.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^that rule is about the (winner|winner's score|loser|loser's score|winner's hoops|winner's target|loser's hoops|loser's target)$"
)]
fn about_the_part(world: &mut Accounts, part: String) {
    about(world, field_of(&part));
}
