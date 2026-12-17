//! The steps of a competition's players and games, and of what the read model that keeps them
//! answers, over the world of the tournaments the read models hold, in
//! `support/held_tournaments.rs`. Each is entered, added and changed by the competition itself, as
//! its tournament tells it of itself, so that what the read model is given is what the application
//! would give it. Included by the steps of the features about the games of a competition and about
//! the tournaments of each website, which finds a tournament by when its games last changed.
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::competition_games::{
    CompetitionGames as _, EntryKept, GameKept, GamesKept,
};
use croquetscores_application::operations::tournaments::games_to_tell::{
    GameToTell, WhoPlayed, games_to_tell,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionError, CompetitionId, CompetitionPlayerId, CompetitionType, GameId,
    TestPlayer,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{
    CompetitionRulesSaid, CompetitionShape, TestDetails, Tournament,
};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then, when};
use serde_json::json;

use crate::held_tournaments::{HeldTournaments, changed_at_held, millis_of, quoted};

/// What a scenario calls the one test of a tournament.
const THE_TEST: &str = "the test";

/// The one of `made` called `key`.
///
/// # Panics
///
/// Where nothing was made called `key`.
fn found<'a, T>(made: &'a [(String, T)], key: &str) -> &'a T {
    made.iter()
        .find(|(each, _)| each == key)
        .map_or_else(|| panic!("Nothing was made called {key}."), |(_, one)| one)
}

/// What `id` is called, among the things `made` by their names and where they are: the name alone.
fn called<T>(made: &[(String, T)], id: &str, value: impl Fn(&T) -> &str) -> String {
    made.iter().find(|(_, each)| value(each) == id).map_or_else(
        || id.to_owned(),
        |(key, _)| key[..key.find(" in ").unwrap_or(key.len())].to_owned(),
    )
}

/// What the tournament tells its competition `id` of itself, as an operation on the competition
/// would: what kind it is, with a knockout's draw, and a test's teams' players.
///
/// # Panics
///
/// Where the tournament has no competition `id`.
fn told_of(tournament: &Tournament, id: &CompetitionId) -> CompetitionType {
    let found = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .expect("The tournament has no such competition.");
    match &found.shape {
        CompetitionShape::Block {
            best_of, rounds, ..
        } => CompetitionType::Block {
            best_of: best_of.count(),
            rounds: rounds.count(),
        },
        CompetitionShape::Swiss { .. } => CompetitionType::Swiss,
        CompetitionShape::Knockout { draw, losers_of } => CompetitionType::Knockout {
            draw: draw.clone(),
            losers: losers_of.is_some(),
        },
        CompetitionShape::Test {
            first_team,
            second_team,
            best_of,
            expected_matches,
            ..
        } => CompetitionType::Test {
            first_team: first_team.clone(),
            second_team: second_team.clone(),
            best_of: best_of.count(),
            expected_matches: expected_matches.count(),
            players: tournament
                .teams()
                .into_iter()
                .flat_map(|team| {
                    team.players().into_iter().map(|player| TestPlayer {
                        id: CompetitionPlayerId::from(player.id()),
                        team: team.id().clone(),
                        archived: player.archived(),
                    })
                })
                .collect(),
        },
    }
}

/// Whether a game of the competition `id` of `tournament` can be drawn, as its rules say.
fn draws_allowed_in(tournament: &Tournament, id: &CompetitionId) -> bool {
    tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .is_some_and(|each| each.rules.draws_allowed)
}

/// What is done to a competition is handed the competition, what its tournament tells it of
/// itself, who does it, when, and the tournament.
pub struct Doing<'a> {
    pub told: &'a CompetitionType,
    pub by: &'a AccountId,
    pub at: ReadOnlyDate,
    pub tournament: &'a Tournament,
    pub id: &'a CompetitionId,
}

impl HeldTournaments {
    /// `doing` done to the competition `competition` of `tournament` by whoever manages the
    /// tournament, as the tournament tells it of itself now, and what it records appended to the
    /// competition's own stream.
    ///
    /// # Panics
    ///
    /// As `done_to_competition_at` does: where no competition called `competition` was made in
    /// `tournament`, either cannot be read from what it recorded, the competition refuses what is
    /// done to it, or the read models do not take what it records.
    pub async fn done_to_competition(
        &mut self,
        competition: &str,
        tournament: &str,
        doing: impl FnOnce(&mut Competition, &Doing<'_>) -> Result<(), CompetitionError>,
    ) {
        self.done_to_competition_at(competition, tournament, Self::moment(), doing)
            .await;
    }

    /// The same, done at `at`, where when it was done is what a scenario is about.
    ///
    /// # Panics
    ///
    /// Where no competition called `competition` was made in `tournament`, either cannot be read
    /// from what it recorded, the competition refuses what is done to it, or the read models do not
    /// take what it records. Where `HeldTournaments::creator_of` or
    /// `HeldTournaments::the_tournament` does, as each says. Otherwise never in practice: only
    /// where `Competition::from_stream` does, and it says why it does not.
    async fn done_to_competition_at(
        &mut self,
        competition: &str,
        tournament: &str,
        at: ReadOnlyDate,
        doing: impl FnOnce(&mut Competition, &Doing<'_>) -> Result<(), CompetitionError>,
    ) {
        let id = self.the_competition_id(competition, tournament);
        let events = self
            .games
            .streams
            .iter()
            .find(|(each, _)| each == id.value())
            .map_or_else(Vec::new, |(_, events)| events.clone());
        let mut kept = Competition::from_stream(id.clone(), &events)
            .unwrap_or_else(|failure| panic!("{competition} cannot be read: {}", failure.code()));
        let of = self.the_tournament(tournament);
        let told = told_of(&of, &id);
        let by = self.creator_of(tournament);
        let with = Doing {
            told: &told,
            by: &by,
            at,
            tournament: &of,
            id: &id,
        };
        doing(&mut kept, &with)
            .unwrap_or_else(|failure| panic!("{competition} refused it: {}", failure.code()));
        self.append_to_competition(id.value(), kept.hand_over())
            .await;
    }

    /// The id `player` was entered in `competition` of `tournament` with.
    ///
    /// # Panics
    ///
    /// Where `player` was not entered in `competition` of `tournament`.
    pub fn the_entry(
        &self,
        player: &str,
        competition: &str,
        tournament: &str,
    ) -> CompetitionPlayerId {
        found(
            &self.games.entries,
            &format!("{player} in {competition} of {tournament}"),
        )
        .clone()
    }

    /// The id of the game known as `label` in `competition` of `tournament`.
    ///
    /// # Panics
    ///
    /// Where no game known as `label` was added to `competition` of `tournament`.
    fn the_game(&self, label: &str, competition: &str, tournament: &str) -> GameId {
        found(
            &self.games.games,
            &format!("{label} in {competition} of {tournament}"),
        )
        .clone()
    }

    /// A game known as `label`, won by `winner` against `loser` with those scores, added to
    /// `competition` of `tournament`.
    ///
    /// # Panics
    ///
    /// Where either player was not entered in the competition, a score is not one the tournament's
    /// website reads, or as `done_to_competition_at` does: where no competition called
    /// `competition` was made in `tournament`, either cannot be read from what it recorded, the
    /// competition refuses what is done to it, or the read models do not take what it records.
    /// Otherwise never in practice: only where `Competition::add_game` or `Tournament::website`
    /// does, and each says why it does not.
    async fn game_added(
        &mut self,
        (winner, loser): (&str, &str),
        (winner_score, loser_score): (&str, &str),
        competition: &str,
        tournament: &str,
        label: &str,
    ) {
        let game = GameId::mint();
        self.games.games.push((
            format!("{label} in {competition} of {tournament}"),
            game.clone(),
        ));
        let winner = self.the_entry(winner, competition, tournament);
        let loser = self.the_entry(loser, competition, tournament);
        self.done_to_competition(competition, tournament, |each, with| {
            let website = with.tournament.website();
            let scores = (
                Score::read(winner_score, website).expect("a score"),
                Score::read(loser_score, website).expect("a score"),
            );
            each.add_game(
                &game,
                &winner,
                &loser,
                &scores,
                with.told,
                draws_allowed_in(with.tournament, with.id),
                with.by,
                with.at,
            )
        })
        .await;
    }

    /// The game known as `label` in the test of `tournament` moved one place in `direction`.
    ///
    /// # Panics
    ///
    /// Where no game known as `label` was added to the test, or as `done_to_competition_at` does:
    /// where no competition called `competition` was made in `tournament`, either cannot be read
    /// from what it recorded, the competition refuses what is done to it, or the read models do not
    /// take what it records. Otherwise never in practice: only where `Competition::move_game` does,
    /// and it says why it does not.
    async fn game_moved(&mut self, label: &str, tournament: &str, direction: Direction) {
        let game = self.the_game(label, THE_TEST, tournament);
        self.done_to_competition(THE_TEST, tournament, |each, with| {
            each.move_game(&game, direction, with.told, with.by, with.at)
        })
        .await;
    }

    /// The games of `competition` of `tournament` read back from the read model, in a request of
    /// their own.
    ///
    /// # Panics
    ///
    /// Where no competition called `competition` was made in `tournament`, the scenario's database
    /// cannot be made, or the reading fails.
    async fn games_read_back(&mut self, competition: &str, tournament: &str) {
        let id = self.the_competition_id(competition, tournament);
        let standing = self.standing().await;
        let games = Arc::clone(&standing.games);
        let kept = standing
            .unit_of_work
            .in_transaction(|| async { games.games_kept(id.value()).await })
            .await
            .expect("read back");
        self.games.kept = Some(kept);
    }

    /// What the read model was read back as keeping.
    ///
    /// # Panics
    ///
    /// Where nothing has been read back yet.
    fn kept(&self) -> &GamesKept {
        self.games.kept.as_ref().expect("Nothing was read back.")
    }

    /// What the game `game` is known as, or its id where the scenario knows it by no label.
    fn label_of(&self, game: &str) -> String {
        called(&self.games.games, game, GameId::value)
    }

    /// What the entry `player` is called, or its id where the scenario calls it nothing.
    pub fn name_of(&self, player: &str) -> String {
        called(&self.games.entries, player, CompetitionPlayerId::value)
    }

    /// The game known as `label`, as it was read back.
    ///
    /// # Panics
    ///
    /// Where nothing has been read back yet, or the game known as `label` is not kept.
    fn game_kept(&self, label: &str) -> &GameKept {
        self.kept()
            .games
            .iter()
            .find(|each| self.label_of(&each.id) == label)
            .unwrap_or_else(|| panic!("{label} is not kept."))
    }

    /// The entry of `player`, as it was read back.
    ///
    /// # Panics
    ///
    /// Where nothing has been read back yet, or the entry of `player` is not kept.
    fn entry_kept(&self, player: &str) -> &EntryKept {
        self.kept()
            .entries
            .iter()
            .find(|each| self.name_of(&each.id) == player)
            .unwrap_or_else(|| panic!("{player} is not kept."))
    }

    /// What is told of the games read back, as a block's are. The tournament's read model is what
    /// says who each player is, and is not what these scenarios are about, so they are said here:
    /// each player the competition keeps, by the name the scenario calls them, unless the scenario
    /// said who played.
    ///
    /// # Panics
    ///
    /// Where nothing has been read back yet.
    fn told(&self) -> Result<Vec<GameToTell>, String> {
        let kept = self.kept();
        let who = self.games.who.clone().unwrap_or_else(|| {
            kept.entries
                .iter()
                .map(|entry| {
                    let who = WhoPlayed {
                        player_id: entry.tournament_player_id.clone(),
                        name: self.name_of(&entry.id),
                    };
                    (entry.id.clone(), who)
                })
                .collect()
        });
        games_to_tell("block", kept, &who).map_err(|failure| failure.to_string())
    }

    /// What is told of the game known as `label`.
    ///
    /// # Panics
    ///
    /// Where nothing has been read back yet, the games cannot be told, or the game known as `label`
    /// is not told.
    fn game_told(&self, label: &str) -> GameToTell {
        self.told()
            .expect("told")
            .into_iter()
            .find(|each| self.label_of(&each.id) == label)
            .unwrap_or_else(|| panic!("{label} is not told."))
    }
}

/// Stands up the competition games read model.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says.
#[given(expr = "the competition games read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.games.keeping = true;
    world.standing().await;
}

// Its competitions and their players --------------------------------------------------------------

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

// Its games ---------------------------------------------------------------------------------------

/// Adds a game known as `label` to `competition` of `tournament`, won by `winner` against `loser`
/// with those scores.
///
/// # Panics
///
/// Where either player was not entered in the competition, or a score is not one the tournament's
/// website reads; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Where
/// `game_added` does, as it says.
#[given(
    regex = r#"^"([^"]*)" beat "([^"]*)" (\S+) to (\S+) in "([^"]*)" of "([^"]*)" as "([^"]*)"$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
async fn beat(
    world: &mut HeldTournaments,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
    label: String,
) {
    world
        .game_added(
            (&winner, &loser),
            (&winner_score, &loser_score),
            &competition,
            &tournament,
            &label,
        )
        .await;
}

/// Corrects the game known as `label` in `competition` of `tournament` to those scores.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`, or a score is not one
/// the tournament's website reads; or where no competition called `competition` was made in
/// `tournament`, either cannot be read from what it recorded, the competition refuses what is done
/// to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only where
/// `Competition::correct_game` or `Tournament::website` does, and each says why it does not.
#[given(expr = "the game {string} in {string} of {string} is corrected to {int} to {int}")]
async fn game_corrected(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
    winner_score: u32,
    loser_score: u32,
) {
    let id = world.the_game(&label, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let website = with.tournament.website();
            let scores = (
                Score::read(&winner_score.to_string(), website).expect("a score"),
                Score::read(&loser_score.to_string(), website).expect("a score"),
            );
            each.correct_game(
                &id,
                &scores,
                None,
                with.told,
                draws_allowed_in(with.tournament, with.id),
                with.by,
                with.at,
            )
        })
        .await;
}

/// Archives, restores or withdraws the game known as `label` in `competition` of `tournament`, as
/// `what` says.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`; or where no
/// competition called `competition` was made in `tournament`, either cannot be read from what it
/// recorded, the competition refuses what is done to it, or the read models do not take what it
/// records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only
/// where `Competition::archive_game`, `Competition::restore_game` or `Competition::withdraw_game`
/// does, and each says why it does not.
#[given(
    regex = r#"^the game "([^"]*)" in "([^"]*)" of "([^"]*)" is (archived|restored|withdrawn)$"#
)]
async fn game_changed(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let id = world.the_game(&label, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            match what.as_str() {
                "archived" => each.archive_game(&id, with.told, with.by, with.at),
                "restored" => each.restore_game(&id, with.told, with.by, with.at),
                _ => each.withdraw_game(&id, with.told, with.by, with.at),
            }
        })
        .await;
}

/// Said by an event made here, as imported events say it: the competition has no operation that
/// reverses a game's withdrawal, and the read model keeps what the event says whoever made it.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`, or no competition
/// called `competition` was; or where the event cannot be projected, as
/// `HeldTournaments::append_to_competition` says. Otherwise never in practice: only where
/// `Event::from_stored` does, and it says why it does not.
#[given(expr = "the withdrawal of the game {string} in {string} of {string} is reversed")]
async fn game_withdrawal_reversed(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
) {
    let game = world.the_game(&label, &competition, &tournament);
    let id = world.the_competition_id(&competition, &tournament);
    let reversed = json!({
        "createdBy": HeldTournaments::manager().value(),
        "occurredAt": HeldTournaments::moment().to_iso_string(),
        "gameId": game.value(),
    });
    let event =
        Event::from_stored("competition-game-withdrawal-reversed", &reversed).expect("an event");
    world.append_to_competition(id.value(), vec![event]).await;
}

// A game known by when it was added ---------------------------------------------------------------

/// What a game added at `moment` is called among the games made, with its competition and
/// tournament, the moment written to the millisecond so that it is the same however it is said.
///
/// # Panics
///
/// Where `moment` is not a moment, which is a fault in the scenario.
fn added_at(moment: &str, competition: &str, tournament: &str) -> String {
    let at = ReadOnlyDate::from_millis(millis_of(moment)).expect("a moment");
    format!(
        "the game added at {} in {competition} of {tournament}",
        at.to_iso_string()
    )
}

impl HeldTournaments {
    /// The id of the game added to `competition` of `tournament` at `moment`.
    ///
    /// # Panics
    ///
    /// Where `moment` is not a moment, or no game was added then to `competition` of `tournament`.
    fn the_game_added(&self, moment: &str, competition: &str, tournament: &str) -> GameId {
        found(
            &self.games.games,
            &added_at(moment, competition, tournament),
        )
        .clone()
    }

    /// The game added to `competition` of `tournament` at `moment` changed by `doing`, at `at`.
    ///
    /// # Panics
    ///
    /// Where no game was added then to `competition` of `tournament`, as `the_game_added` does, or
    /// as `done_to_competition_at` does: where no competition called `competition` was made in
    /// `tournament`, either cannot be read from what it recorded, the competition refuses what is
    /// done to it, or the read models do not take what it records.
    async fn game_added_changed(
        &mut self,
        (competition, tournament, moment): (&str, &str, &str),
        at: ReadOnlyDate,
        doing: impl FnOnce(&mut Competition, &GameId, &Doing<'_>) -> Result<(), CompetitionError>,
    ) {
        let game = self.the_game_added(moment, competition, tournament);
        self.done_to_competition_at(competition, tournament, at, |each, with| {
            doing(each, &game, with)
        })
        .await;
    }
}

/// The kinds of competition a game can be added to besides a block, each match the best of 1. A
/// knockout has two places and a losers knockout takes the losers of the first round of a knockout
/// of four made for it, which is two places as well, so that the two players a game is between are
/// drawn to meet; either takes the one game. A test is between two teams made for it, each known
/// by the short name the test's name says, in a tournament played by teams, since no other has a
/// test.
///
/// # Panics
///
/// Where `name` is not one a competition can have; where a test's name does not say its two teams'
/// short names either side of " v "; or where the scenario already has a competition called `name`,
/// or where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Where `HeldTournaments::the_tournament`, `test_between` or `HeldTournaments::competition_added`
/// does, as each says. Otherwise never in practice: only where `CompetitionName::new`,
/// `Tournament::add_knockout`, `Tournament::add_losers_knockout` or `Tournament::format` does, and
/// each says why it does not.
#[given(regex = r#"^the (knockout|losers knockout|Swiss|test) "([^"]*)" is added to "([^"]*)"$"#)]
async fn competition_of_kind_added(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    tournament: String,
) {
    match kind.as_str() {
        "knockout" => {
            world
                .competition_added(&tournament, &name, "knockout", false)
                .await;
        }
        "Swiss" => {
            world
                .competition_added(&tournament, &name, "swiss", false)
                .await;
        }
        "losers knockout" => {
            let id = world.competition_remembered(&name, &tournament);
            world
                .done_to(&tournament, |each, by, at| {
                    let called = |name: &str| CompetitionName::new(name).expect("a name");
                    let source = CompetitionId::mint();
                    let draw = KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("a draw");
                    let source_called = called(&format!("{name} source"));
                    each.add_knockout(&source, &source_called, &draw, None, by, at)?;
                    each.add_losers_knockout(&id, &called(&name), &source, 0.0, None, by, at)
                })
                .await;
        }
        _ => {
            if !world.the_tournament(&tournament).format().is_team_format() {
                world.played_by_teams(&tournament).await;
            }
            let short_names: Vec<&str> = name.split(" v ").collect();
            let teams = [short_names[0], short_names[1]].map(|each| (each, each));
            test_between(world, &name, &tournament, teams).await;
        }
    }
}

/// How the two who play a game added come to be in its competition.
enum Playing {
    /// Players of the tournament, entered in the competition.
    Entered,
    /// Players of the tournament, each put in a place of a losers knockout, as the matches of the
    /// round it takes put them there.
    Losers,
    /// A player of each of a test's teams, named by their own ids, since nobody is entered in a
    /// test.
    Teams([TeamId; 2]),
}

/// How the two who play a game of the competition `id` of `tournament` come to be in it.
///
/// # Panics
///
/// Where the tournament has no competition `id`.
fn playing_in(tournament: &Tournament, id: &CompetitionId) -> Playing {
    let shape = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .expect("a competition of the tournament")
        .shape
        .clone();
    match shape {
        CompetitionShape::Knockout {
            losers_of: Some(_), ..
        } => Playing::Losers,
        CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } => Playing::Teams([first_team, second_team]),
        _ => Playing::Entered,
    }
}

/// Between two players made for the game and put in the competition when it is added, so that no
/// game of a block, a Swiss or a test is ever refused for a match already decided. Who won, and by
/// how much, is not what these scenarios are about. The players are put there at the usual moment
/// and only the game at `at`, so that the game is what says when the competition last changed.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the tournament cannot be
/// read back or has no such competition; where `moment` is not a moment; or where no competition
/// called `competition` was made in `tournament`, either cannot be read from what it recorded, the
/// competition refuses what is done to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `HeldTournaments::the_tournament` or
/// `add_players_for_a_game` does, as each says. Otherwise never in practice: only where
/// `Competition::add_game`, `Competition::enter_loser`, `Competition::enter_player` or
/// `Tournament::website` does, and each says why it does not.
#[given(expr = "a game is added to {string} of {string} at {string}")]
#[when(expr = "a game is added to {string} of {string} at {string}")]
async fn a_game_added_at(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
) {
    let id = world.the_competition_id(&competition, &tournament);
    let playing = playing_in(&world.the_tournament(&tournament), &id);
    // Named by how many games were added before it, so that no two players share a name.
    let first = world.games.games.len() * 2 + 1;
    let names = [first, first + 1].map(|each| format!("Player {each}"));
    let players = [TournamentPlayerId::mint(), TournamentPlayerId::mint()];
    let team_players = [TeamPlayerId::mint(), TeamPlayerId::mint()];
    // Remembered where they are the tournament's own, which a test's are not.
    if !matches!(playing, Playing::Teams(_)) {
        for (player, name) in players.iter().zip(&names) {
            world
                .games
                .players
                .push((format!("{name} of {tournament}"), player.clone()));
        }
    }
    add_players_for_a_game(
        world,
        &tournament,
        &playing,
        &names,
        &players,
        &team_players,
    )
    .await;
    let entries = match &playing {
        Playing::Teams(_) => [&team_players[0], &team_players[1]].map(CompetitionPlayerId::from),
        _ => [CompetitionPlayerId::mint(), CompetitionPlayerId::mint()],
    };
    let game = GameId::mint();
    world
        .games
        .games
        .push((added_at(&moment, &competition, &tournament), game.clone()));
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    world
        .done_to_competition_at(&competition, &tournament, at, |each, with| {
            for (place, (entry, player)) in entries.iter().zip(&players).enumerate() {
                match &playing {
                    Playing::Teams(_) => {}
                    Playing::Losers => each.enter_loser(
                        entry,
                        Some(player),
                        i64::try_from(place).expect("a place"),
                        with.told,
                        with.by,
                        HeldTournaments::moment(),
                    )?,
                    Playing::Entered => {
                        let order = with
                            .tournament
                            .players()
                            .into_iter()
                            .find(|one| one.id() == player)
                            .expect("just added")
                            .order();
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "a player's order is a small count, which a float holds exactly"
                        )]
                        let order = order as f64;
                        each.enter_player(
                            entry,
                            player,
                            order,
                            with.told,
                            with.by,
                            HeldTournaments::moment(),
                        )?;
                    }
                }
            }
            let website = with.tournament.website();
            let scores = (
                Score::read("26", website).expect("a score"),
                Score::read("17", website).expect("a score"),
            );
            each.add_game(
                &game,
                &entries[0],
                &entries[1],
                &scores,
                with.told,
                draws_allowed_in(with.tournament, with.id),
                with.by,
                with.at,
            )
        })
        .await;
}

/// Adds the two players of a game about to be added to `tournament`, called `names`: as team
/// players of its teams where `playing` is between teams, or as players of the tournament.
///
/// # Panics
///
/// As `HeldTournaments::done_to` does: where no tournament called `tournament` was created, it
/// cannot be read back or refuses the players, or the events it records cannot be projected.
/// Otherwise never in practice: only where `Tournament::add_player` or
/// `Tournament::add_team_player` does, and each says why it does not.
async fn add_players_for_a_game(
    world: &mut HeldTournaments,
    tournament: &str,
    playing: &Playing,
    names: &[String; 2],
    players: &[TournamentPlayerId; 2],
    team_players: &[TeamPlayerId; 2],
) {
    world
        .done_to(tournament, |each, by, at| {
            for (at_place, name) in names.iter().enumerate() {
                if let Playing::Teams(teams) = playing {
                    let details = TeamPlayerDetails {
                        name,
                        world_ranking_name: None,
                        world_ranking_player_id: None,
                    };
                    each.add_team_player(
                        &teams[at_place],
                        &team_players[at_place],
                        &details,
                        by,
                        at,
                    )?;
                } else {
                    let details = TournamentPlayerDetails {
                        name,
                        representing: None,
                        handicap: None,
                        flag: None,
                        world_ranking_name: None,
                        world_ranking_player_id: None,
                    };
                    each.add_player(players[at_place].clone(), &details, by, at)?;
                }
            }
            Ok(())
        })
        .await;
}

/// Corrects the game added to `competition` of `tournament` at `moment`, at `corrected`.
///
/// # Panics
///
/// Where `corrected` or `moment` is not a moment, or no game was added then to `competition` of
/// `tournament`; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise
/// never in practice: only where `Competition::correct_game` or `Tournament::website` does, and
/// each says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is corrected at {string}")]
async fn game_added_corrected(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    corrected: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&corrected)).expect("a moment");
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            at,
            |each, game, with| {
                let website = with.tournament.website();
                let scores = (
                    Score::read("26", website).expect("a score"),
                    Score::read("20", website).expect("a score"),
                );
                each.correct_game(
                    game,
                    &scores,
                    None,
                    with.told,
                    draws_allowed_in(with.tournament, with.id),
                    with.by,
                    with.at,
                )
            },
        )
        .await;
}

/// Archives the game added to `competition` of `tournament` at `moment`.
///
/// # Panics
///
/// Where `moment` is not a moment, or no game was added then to `competition` of `tournament`; or
/// where no competition called `competition` was made in `tournament`, either cannot be read from
/// what it recorded, the competition refuses what is done to it, or the read models do not take
/// what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in practice:
/// only where `Competition::archive_game` does, and it says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is archived")]
async fn game_added_archived(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
) {
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            HeldTournaments::moment(),
            |each, game, with| each.archive_game(game, with.told, with.by, with.at),
        )
        .await;
}

/// Restores the game added to `competition` of `tournament` at `moment`, at `restored`.
///
/// # Panics
///
/// Where `restored` or `moment` is not a moment, or no game was added then to `competition` of
/// `tournament`; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise
/// never in practice: only where `Competition::restore_game` does, and it says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is restored at {string}")]
async fn game_added_restored(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    restored: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&restored)).expect("a moment");
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            at,
            |each, game, with| each.restore_game(game, with.told, with.by, with.at),
        )
        .await;
}

/// Every event of the competition's own stream, from its first, as rebuilding would give them.
///
/// # Panics
///
/// As `projected_again` does: where no competition called `competition` was made in `tournament`,
/// or it has no events, or they cannot be projected.
#[when(expr = "the events of {string} of {string} are projected again")]
async fn added_projected_again(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    projected_again(world, competition, tournament).await;
}

/// Checks the game added to `competition` of `tournament` at `moment` is held as last changed at
/// `changed`.
///
/// # Panics
///
/// Where `moment` or `changed` is not a moment, or no game was added then to `competition` of
/// `tournament`; where the database cannot be reached, or holds no row of the game; or where it is
/// held as last changed at another moment.
#[then(
    expr = "the game added to {string} of {string} at {string} is held as last changed at {string}"
)]
async fn game_added_held_last_changed_at(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    changed: String,
) {
    let game = world.the_game_added(&moment, &competition, &tournament);
    let held = changed_at_held(world, "competition_games", "game_id", game.value()).await;
    assert_eq!(held, millis_of(&changed));
}

// A test and its games ----------------------------------------------------------------------------

/// Each team known by the first three letters of its name, and the test expected to have 10
/// matches, each the best of 1, played on the tournament's days.
///
/// # Panics
///
/// As `test_between` does: where no tournament called `tournament` was created, it cannot be read
/// back or refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to_at` says.
#[given(expr = "a test between {string} and {string} is made in {string}")]
async fn test_made(world: &mut HeldTournaments, first: String, second: String, tournament: String) {
    let short_names = [&first, &second].map(|name| name.chars().take(3).collect::<String>());
    let teams = [
        (first.as_str(), short_names[0].as_str()),
        (second.as_str(), short_names[1].as_str()),
    ];
    test_between(world, THE_TEST, &tournament, teams).await;
}

/// A test remembered as `name`, between two teams made for it, each with its name and its short
/// name, expected to have 10 matches, each the best of 1, played on the tournament's days.
///
/// # Panics
///
/// As `done_to` does: where no tournament called `tournament` was created, it refuses the teams or
/// the test, or the read models do not take what it records. Otherwise never in practice: only
/// where `Tournament::add_team`, `Tournament::add_test`, `Tournament::finishes` or
/// `Tournament::starts` does, and each says why it does not.
async fn test_between(
    world: &mut HeldTournaments,
    name: &str,
    tournament: &str,
    teams: [(&str, &str); 2],
) {
    let id = world.competition_remembered(name, tournament);
    let ids = [TeamId::mint(), TeamId::mint()];
    world
        .done_to(tournament, |each, by, at| {
            for (team, (name, short_name)) in ids.iter().zip(teams) {
                let details = TeamDetails {
                    name,
                    short_name,
                    flag: None,
                };
                each.add_team(team, &details, by, at)?;
            }
            let details = TestDetails {
                first_team: &ids[0],
                second_team: &ids[1],
                starts: each.starts(),
                finishes: each.finishes(),
                expected_matches: ExpectedMatches::new(10.0).expect("matches"),
                best_of: BestOf::new(1.0).expect("a best of"),
                group: None,
                rules: None,
            };
            each.add_test(&id, &details, by, at)
        })
        .await;
}

/// The first for the first team of the tournament and the second for its second. A test's games
/// name a team's player by their own id, since nobody is entered in a test.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Otherwise never in practice: only where `Tournament::add_team_player` does, and it says why it
/// does not.
#[given(expr = "the team players {string} and {string} play in the test of {string}")]
async fn team_players_play(
    world: &mut HeldTournaments,
    first: String,
    second: String,
    tournament: String,
) {
    let players = [TeamPlayerId::mint(), TeamPlayerId::mint()];
    for (id, name) in players.iter().zip([&first, &second]) {
        world.games.entries.push((
            format!("{name} in {THE_TEST} of {tournament}"),
            CompetitionPlayerId::from(id),
        ));
    }
    world
        .done_to(&tournament, |each, by, at| {
            let teams: Vec<TeamId> = each
                .teams()
                .into_iter()
                .map(|team| team.id().clone())
                .collect();
            for ((team, id), name) in teams.iter().zip(&players).zip([&first, &second]) {
                let details = TeamPlayerDetails {
                    name,
                    world_ranking_name: None,
                    world_ranking_player_id: None,
                };
                each.add_team_player(team, id, &details, by, at)?;
            }
            Ok(())
        })
        .await;
}

/// Adds a game known as `label` to the test of `tournament`, won by `winner` against `loser` with
/// those scores.
///
/// # Panics
///
/// Where either player does not play in the test, or a score is not one the tournament's website
/// reads; or where no test was made in `tournament`, or it refuses the game, or the read models do
/// not take what it records, as `HeldTournaments::done_to_competition_at` says. Where `game_added`
/// does, as it says.
#[given(
    regex = r#"^"([^"]*)" beat "([^"]*)" (\S+) to (\S+) in the test of "([^"]*)" as "([^"]*)"$"#
)]
async fn beat_in_the_test(
    world: &mut HeldTournaments,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    tournament: String,
    label: String,
) {
    world
        .game_added(
            (&winner, &loser),
            (&winner_score, &loser_score),
            THE_TEST,
            &tournament,
            &label,
        )
        .await;
}

/// Moves the game known as `label` in the test of `tournament` up a place.
///
/// # Panics
///
/// Where no game known as `label` was added to the test; or where no test was made in `tournament`,
/// or it refuses the move, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `game_moved` does, as it says.
#[given(expr = "the game {string} in the test of {string} is moved up")]
async fn game_moved_up(world: &mut HeldTournaments, label: String, tournament: String) {
    world.game_moved(&label, &tournament, Direction::Up).await;
}

/// Moves the game known as `label` in the test of `tournament` down a place.
///
/// # Panics
///
/// Where no game known as `label` was added to the test; or where no test was made in `tournament`,
/// or it refuses the move, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `game_moved` does, as it says.
#[given(expr = "the game {string} in the test of {string} is moved down")]
async fn game_moved_down(world: &mut HeldTournaments, label: String, tournament: String) {
    world.game_moved(&label, &tournament, Direction::Down).await;
}

// What is read back -------------------------------------------------------------------------------

/// Reads back the games, players and byes of `competition` of `tournament` the read model keeps.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the scenario's database
/// cannot be made or reached, or reading the games fails.
#[when(regex = r#"^the (?:games|players|byes) of "([^"]*)" of "([^"]*)" are read back$"#)]
async fn read_back(world: &mut HeldTournaments, competition: String, tournament: String) {
    world.games_read_back(&competition, &tournament).await;
}

/// Reads back the games of the test of `tournament` the read model keeps.
///
/// # Panics
///
/// Where no test was made in `tournament`, or the scenario's database cannot be made or reached, or
/// reading the games fails.
#[when(expr = "the games of the test of {string} are read back")]
async fn test_read_back(world: &mut HeldTournaments, tournament: String) {
    world.games_read_back(THE_TEST, &tournament).await;
}

/// As the read models answer where the tournament's has not been made again: the games, and nobody
/// they name.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the scenario's database
/// cannot be made or reached, or reading the games fails.
#[when(expr = "the games of {string} of {string} are read back without who played them")]
async fn read_back_without_who(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    world.games_read_back(&competition, &tournament).await;
    world.games.who = Some(HashMap::new());
}

/// Every event of the competition's own stream, from its first, as rebuilding would give them.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or it has no events; or
/// where they cannot be projected, as `HeldTournaments::project` says.
#[when(expr = "the events of the competition {string} of {string} are projected again")]
async fn projected_again(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let (stream, events) = world
        .games
        .streams
        .iter()
        .find(|(each, _)| each == id.value())
        .cloned()
        .expect("The competition has no events.");
    world.project(stream, 1, events).await;
}

/// Checks the games kept are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other games are kept, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the games kept are (.+)$")]
fn the_games_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .games
        .iter()
        .map(|each| world.label_of(&each.id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks no games are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or a game is kept.
#[then(expr = "no games are kept")]
fn no_games_are_kept(world: &mut HeldTournaments) {
    assert_eq!(world.kept().games, Vec::new());
}

/// Checks the game known as `label` is kept as won by `player`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as won
/// by somebody else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as won by {string}")]
fn kept_as_won_by(world: &mut HeldTournaments, label: String, player: String) {
    assert_eq!(world.name_of(&world.game_kept(&label).winner), player);
}

/// Checks the game known as `label` is kept as lost by `player`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as lost
/// by somebody else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as lost by {string}")]
fn kept_as_lost_by(world: &mut HeldTournaments, label: String, player: String) {
    assert_eq!(world.name_of(&world.game_kept(&label).loser), player);
}

/// Checks the game known as `label` is kept with the scores `winner` and `loser`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept with
/// other scores.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept with the scores {string} and {string}")]
fn kept_with_the_scores(world: &mut HeldTournaments, label: String, winner: String, loser: String) {
    let game = world.game_kept(&label);
    assert_eq!(
        (game.winner_score.as_str(), game.loser_score.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

/// Checks the game known as `label` is kept as drawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as drawn")]
fn kept_as_drawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).drawn);
}

/// Checks the game known as `label` is kept as not drawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not drawn")]
fn kept_as_not_drawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).drawn);
}

/// Checks the game known as `label` is kept as archived.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as archived")]
fn kept_as_archived(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).archived);
}

/// Checks the game known as `label` is kept as not archived.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not archived")]
fn kept_as_not_archived(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).archived);
}

/// Checks the game known as `label` is kept as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as withdrawn")]
fn kept_as_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).withdrawn);
}

/// Checks the game known as `label` is kept as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not withdrawn")]
fn kept_as_not_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).withdrawn);
}

/// Checks telling the games read back is refused, for naming a player the competition lacks.
///
/// # Panics
///
/// Where nothing has been read back yet, or the games were told, or telling them was refused for
/// something else.
#[then(expr = "telling them is refused")]
fn telling_is_refused(world: &mut HeldTournaments) {
    let refused = world.told().expect_err("They were told.");
    assert!(refused.contains("names a player it lacks"), "{refused}");
}

/// Checks the game known as `label` is told as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, the games cannot be told, or the game known as `label` is
/// not told, or is told as not withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is told as withdrawn")]
fn told_as_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_told(&label).withdrawn);
}

/// Checks the game known as `label` is told as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, the games cannot be told, or the game known as `label` is
/// not told, or is told as withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is told as not withdrawn")]
fn told_as_not_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_told(&label).withdrawn);
}

/// Checks the players kept are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other players are kept, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players kept are (.+)$")]
fn the_players_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .entries
        .iter()
        .map(|each| world.name_of(&each.id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks the player `player` is kept as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or the entry of `player` is not kept, or is kept as not
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is kept as withdrawn")]
fn player_kept_as_withdrawn(world: &mut HeldTournaments, player: String) {
    assert!(world.entry_kept(&player).withdrawn);
}

/// Checks the player `player` is kept as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or the entry of `player` is not kept, or is kept as
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is kept as not withdrawn")]
fn player_kept_as_not_withdrawn(world: &mut HeldTournaments, player: String) {
    assert!(!world.entry_kept(&player).withdrawn);
}

/// Has the player `player` in `competition` of `tournament` carry forward `wins` match wins.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`, either cannot be read from what
/// it recorded, the competition refuses the change, or the read models do not take what it records.
/// Otherwise never in practice: only where `Competition::change_carry_forward` does, and it says
/// why it does not.
#[given(expr = "the player {string} in {string} of {string} carries forward {int} match wins")]
async fn carries_forward(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    wins: u32,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let counts = CarryForwardCounts {
                match_wins: Some(f64::from(wins)),
                ..CarryForwardCounts::default()
            };
            each.change_carry_forward(&id, counts, with.told, with.by, with.at)
        })
        .await;
}

/// Has the player `player` in `competition` of `tournament` carry forward `net_sf` net SF%.
///
/// # Panics
///
/// As the step that carries forward match wins does.
#[given(expr = "the player {string} in {string} of {string} carries forward {int} net SF%")]
async fn carries_forward_net_sf(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    net_sf: i32,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let counts = CarryForwardCounts {
                net_sf: Some(f64::from(net_sf)),
                ..CarryForwardCounts::default()
            };
            each.change_carry_forward(&id, counts, with.told, with.by, with.at)
        })
        .await;
}

/// Checks what the player `player` is kept as carrying forward in the count called `count`: the
/// number `carried`, or nothing where it is "no".
///
/// # Panics
///
/// Where nothing has been read back yet, the entry of `player` is not kept, or another number is
/// kept, or a number where nothing is wanted or nothing where one is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" is kept carrying forward (-?\d+|no) (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
fn kept_carrying_forward(
    world: &mut HeldTournaments,
    player: String,
    carried: String,
    count: String,
) {
    let kept = world.entry_kept(&player).carried;
    let held = match count.as_str() {
        "match wins" => kept.match_wins,
        "match losses" => kept.match_losses,
        "game wins" => kept.game_wins,
        "game losses" => kept.game_losses,
        "hoops for" => kept.hoops_for,
        "hoops against" => kept.hoops_against,
        "net SF%" => kept.net_sf,
        other => panic!("{other} is not a count a carry forward has"),
    };
    let wanted = (carried != "no").then(|| carried.parse::<i64>().expect("a whole number"));
    assert_eq!(held, wanted);
}

/// Checks the players kept as withdrawn are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other players are kept as withdrawn, or in another
/// order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players withdrawn kept are (.+)$")]
fn the_players_withdrawn_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .withdrawals
        .iter()
        .map(|id| world.name_of(id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks how many byes are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or some other number than `count` are kept.
#[then(regex = r"^(\d+) byes? (?:is|are) kept$")]
fn so_many_byes_kept(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.kept().byes.len(), count);
}

/// Checks no byes are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or a bye is kept.
#[then(expr = "no byes are kept")]
fn no_byes_are_kept(world: &mut HeldTournaments) {
    assert_eq!(world.kept().byes, Vec::<i64>::new());
}

/// Checks one bye is kept, before the player `player` of `competition` of `tournament`.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`; where nothing has been read
/// back yet, or their entry is not kept; or where some other number of byes than one is kept, or
/// the bye is kept after them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "1 bye is kept before the player {string} of {string} of {string}")]
fn bye_kept_before(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    let kept = world.kept();
    let entry = kept
        .entries
        .iter()
        .find(|each| each.id == id.value())
        .unwrap_or_else(|| panic!("{player} is not kept."));
    assert_eq!(kept.byes.len(), 1);
    assert!(kept.byes[0] < entry.order);
}
