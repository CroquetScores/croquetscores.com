//! The steps of a competition's players and games, and of what the read model that keeps them
//! answers, over the world of the tournaments the read models hold, in
//! `support/read_models/held_tournaments.rs`. Each is entered, added and changed by the competition
//! itself, as its tournament tells it of itself, so that what the read model is given is what the
//! application would give it. Included by the steps of the features about the games of a
//! competition and about the tournaments of each website, which finds a tournament by when its
//! games last changed.

// The steps of each part of what is said, kept apart so that each can be read alone.
#[path = "kept_games/by_when_added.rs"]
mod by_when_added;
#[path = "kept_games/games.rs"]
mod games;
#[path = "kept_games/players.rs"]
mod players;
#[path = "kept_games/read_back.rs"]
mod read_back;
#[path = "kept_games/several.rs"]
mod several;
#[path = "kept_games/tests.rs"]
mod tests;

use std::sync::Arc;

use croquetscores_application::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames as _, EntryKept, GameKept, GamesKept,
};
use croquetscores_application::operations::tournaments::its_competitions::games_to_tell::{
    GameToTell, WhoPlayed, games_to_tell,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionError, CompetitionId, CompetitionPlayerId, CompetitionType, GameId,
    TestPlayer,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::{CompetitionShape, Tournament};
use cucumber::given;

use crate::held_tournaments::HeldTournaments;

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
