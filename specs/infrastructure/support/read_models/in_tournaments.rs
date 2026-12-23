//! The steps of a tournament's teams, their players and its competitions, and of what an app and
//! the players' pages are told of what is in it, over the world of the tournaments the read models
//! hold, in `support/read_models/held_tournaments.rs`. Each is added and changed by the tournament
//! itself, so that what the read model is given is what the application would give it, and what it
//! answers is asked as the application asks. Included by the steps of the features about what is in
//! a tournament.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournament_contents::{
    CompetitionForApps, CompetitionOfApps, PlayerForApps, TeamForApps, TournamentContents as _,
    TournamentForAppsRead,
};
use croquetscores_application::operations::tournaments::tournament_pages::{
    PeopleOfTournament, PlayerOfTournamentPage, TeamPlayerOfTournamentPage, TournamentPages as _,
};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{TestDetails, TestPlayed};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::held_tournaments::{HeldTournaments, Lookup, TeamMade, TeamPlayerMade, quoted};

/// The website every tournament is on, where a scenario names none.
const ITS_WEBSITE: &str = "croquetscores.com";

/// A competition of one game a match.
///
/// # Panics
///
/// Never in practice: one is a best of.
fn one() -> BestOf {
    BestOf::new(1.0).expect("a best of")
}

/// The competition's name `name`.
///
/// # Panics
///
/// Where `name` is not one a competition can have, which is a fault in the scenario. Otherwise
/// never in practice: only where `CompetitionName::new` does, and it says why it does not.
fn named(name: &str) -> CompetitionName {
    CompetitionName::new(name).expect("a name")
}

impl HeldTournaments {
    /// The id of the tournament `called`, as it is written.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created.
    pub(crate) fn the_id_of(&self, called: &str) -> String {
        self.made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."))
            .1
            .value()
            .to_owned()
    }

    /// The team called `name` that was added to `tournament`.
    ///
    /// # Panics
    ///
    /// Where `tournament` has no team called `name`.
    fn the_team_made(&mut self, name: &str, tournament: &str) -> &mut TeamMade {
        self.in_it
            .teams
            .iter_mut()
            .find(|made| made.name == name && made.tournament == tournament)
            .unwrap_or_else(|| panic!("{tournament} has no team called {name}."))
    }

    /// The player called `name` that was added to `team` of `tournament`.
    ///
    /// # Panics
    ///
    /// Where `team` of `tournament` has no player called `name`.
    fn the_team_player_made(&self, name: &str, team: &str, tournament: &str) -> TeamPlayerMade {
        self.in_it
            .team_players
            .iter()
            .find(|made| made.name == name && made.team == team && made.tournament == tournament)
            .cloned()
            .unwrap_or_else(|| panic!("{team} of {tournament} has no player called {name}."))
    }

    /// The team said again as it is now, since an update says everything it is.
    ///
    /// # Panics
    ///
    /// Where `tournament` has no team called `name`; or, as `done_to` does, where no tournament
    /// called `tournament` was created, it refuses the change, or the read models do not take what
    /// it records. Otherwise never in practice: only where `Tournament::update_team` does, and it
    /// says why it does not.
    async fn team_updated(&mut self, name: &str, tournament: &str) {
        let team = self.the_team_made(name, tournament).clone();
        self.done_to(tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.called,
                short_name: &team.short_name,
                flag: None,
            };
            each.update_team(&team.id, &details, by, at)
        })
        .await;
    }

    /// The tournament an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for, or none was read.
    fn read_for_an_app(&self) -> &TournamentForAppsRead {
        self.in_it
            .read
            .expect_found("No tournament was asked for.", "No tournament was read.")
    }

    /// The player called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no player called
    /// `name` was read.
    fn player_read(&self, name: &str) -> &PlayerForApps {
        self.read_for_an_app()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The team called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no team called
    /// `name` was read.
    fn team_read(&self, name: &str) -> &TeamForApps {
        self.read_for_an_app()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The competition called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no competition
    /// called `name` was read.
    fn competition_read(&self, name: &str) -> &CompetitionForApps {
        self.read_for_an_app()
            .competitions
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The people of the tournament the players' pages were told of.
    ///
    /// # Panics
    ///
    /// Where nobody was asked for, or the asking failed.
    pub(crate) fn people_read(&self) -> &PeopleOfTournament {
        self.in_it
            .people
            .as_ref()
            .expect("Nobody was asked for.")
            .as_ref()
            .unwrap_or_else(|failure| panic!("Nobody was read back: {failure}"))
    }

    /// The player called `name` the players' pages were told of.
    ///
    /// # Panics
    ///
    /// As `people_read` does, where nobody was asked for or the asking failed, or where no player
    /// called `name` was read.
    fn player_of_the_pages(&self, name: &str) -> &PlayerOfTournamentPage {
        self.people_read()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The player called `name` of `team` the players' pages were told of.
    ///
    /// # Panics
    ///
    /// As `people_read` does, where nobody was asked for or the asking failed, or where `team` was
    /// not read with a player called `name`.
    fn team_player_of_the_pages(&self, name: &str, team: &str) -> &TeamPlayerOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == team)
            .and_then(|team| team.players.iter().find(|each| each.name == name))
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// What the read model holds of the team player called `name`.
    ///
    /// # Panics
    ///
    /// Where it holds no team player called `name`.
    fn held_team_player(&self, name: &str) -> &Value {
        self.in_it
            .team_players_held
            .iter()
            .find(|held| held["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.in_it.team_players_held))
    }

    /// The tournament whose id is written `id` asked for as the API asks, in a request of its own.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `standing` does, or the asking fails.
    async fn ask_for_an_app(&mut self, website: &str, id: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async { contents.tournament(website, id).await })
            .await
            .expect("read");
        self.in_it.read = read.into();
    }

    /// The competition `competition` of `tournament` asked for as the API asks, in a request of its
    /// own.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `standing` does, or the asking fails.
    async fn ask_for_a_competition(&mut self, tournament: &str, competition: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async {
                contents
                    .competition(ITS_WEBSITE, tournament, competition)
                    .await
            })
            .await
            .expect("read");
        self.in_it.competition = Some(read);
    }
}

// Its teams and their players ---------------------------------------------------------------------

/// Adds the team `name` to `tournament` with the short name `short`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the read models
/// do not take what it records, as `HeldTournaments::done_to` says. Where `add_the_team` does, as
/// it says.
#[given(expr = "the team {string} is added to {string} with the short name {string}")]
async fn team_added(world: &mut HeldTournaments, name: String, tournament: String, short: String) {
    add_the_team(world, name, tournament, short, None).await;
}

/// Adds the team `name` to `tournament` with the short name `short`, flying the flag `flag`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the read models
/// do not take what it records, as `HeldTournaments::done_to` says. Where `add_the_team` does, as
/// it says.
#[given(
    expr = "the team {string} is added to {string} with the short name {string}, flying the flag {string}"
)]
async fn team_added_flying(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
    flag: String,
) {
    add_the_team(world, name, tournament, short, Some(flag)).await;
}

/// The team `name` added to `tournament` with the short name `short`, flying `flag` where there is
/// one.
///
/// # Panics
///
/// As `done_to` does: where no tournament called `tournament` was created, it refuses the change,
/// or the read models do not take what it records. Otherwise never in practice: only where
/// `Tournament::add_team` does, and it says why it does not.
async fn add_the_team(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
    flag: Option<String>,
) {
    let team = TeamMade {
        called: name.clone(),
        name,
        tournament: tournament.clone(),
        id: TeamId::mint(),
        short_name: short,
    };
    world.in_it.teams.push(team.clone());
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.name,
                short_name: &team.short_name,
                flag: flag.as_deref(),
            };
            each.add_team(&team.id, &details, by, at)
        })
        .await;
}

/// Adds the team `name` to `tournament` by an event that writes its order as `order`, as an event
/// kept by an older version of the site, or by a fault, could write it: the tournament itself only
/// ever writes a whole number. Whether the read models took it is kept, and not thrown, so that a
/// scenario can say it was refused.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the database
/// cannot be reached, as `HeldTournaments::try_append_event_to` says; or where the event cannot be
/// read back from what it says once its order is rewritten, which is a fault in the step.
/// Otherwise never in practice: only where `Tournament::add_team` does, and it says why it does
/// not.
#[given(expr = "the team {string} is added to {string} with its order written as {float}")]
#[when(expr = "the team {string} is added to {string} with its order written as {float}")]
async fn team_added_with_its_order_written_as(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    order: f64,
) {
    let team = TeamMade {
        called: name.clone(),
        name,
        tournament: tournament.clone(),
        id: TeamId::mint(),
        short_name: "AUS".to_owned(),
    };
    let mut each = world.the_tournament(&tournament);
    let by = Asker::Account(world.creator_of(&tournament));
    let details = TeamDetails {
        name: &team.name,
        short_name: &team.short_name,
        flag: None,
    };
    each.add_team(&team.id, &details, &by, HeldTournaments::moment())
        .unwrap_or_else(|failure| panic!("{tournament} refused it: {}", failure.code()));
    let added = each.hand_over().pop().expect("the team added");
    let mut data = added.data();
    data["order"] = json!(order);
    let written = Event::from_stored(added.name(), &data).expect("an event");
    let projected = world.try_append_event_to(&tournament, written).await;
    // A team the read models refused is not one the scenario can go on to name.
    if projected.is_ok() {
        world.in_it.teams.push(team);
    }
    world.projected = Some(projected.map_err(|failure| failure.to_string()));
}

// Called by the name it was added with from here on, as a scenario goes on calling it.
/// Renames the team `name` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Where `team_updated` does, as it says.
#[given(expr = "the team {string} of {string} is renamed {string}")]
async fn team_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    world.the_team_made(&name, &tournament).called = renamed;
    world.team_updated(&name, &tournament).await;
}

/// Gives the team `name` of `tournament` the short name `short`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Where `team_updated` does, as it says.
#[given(expr = "the team {string} of {string} is given the short name {string}")]
async fn team_given_the_short_name(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
) {
    world.the_team_made(&name, &tournament).short_name = short;
    world.team_updated(&name, &tournament).await;
}

/// Archives the team `name` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_team` does, and it says why it does not.
#[given(expr = "the team {string} of {string} is archived")]
async fn team_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.archive_team(&id, by, at))
        .await;
}

/// Restores the team `name` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_team` does, and it says why it does not.
#[given(expr = "the team {string} of {string} is restored")]
async fn team_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.restore_team(&id, by, at))
        .await;
}

/// Moves the team `name` of `tournament` up.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where `Tournament::move_team`
/// does, and it says why it does not.
#[given(expr = "the team {string} of {string} is moved up")]
async fn team_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| {
            each.move_team(&id, Direction::Up, by, at)
        })
        .await;
}

/// Adds the player `name` to the team `team` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `team`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::add_team_player` does, and it says why it does not.
#[given(expr = "the player {string} is added to the team {string} of {string}")]
async fn team_player_added(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = TeamPlayerMade {
        name,
        team_id: world.the_team_made(&team, &tournament).id.clone(),
        team,
        tournament: tournament.clone(),
        id: TeamPlayerId::mint(),
    };
    world.in_it.team_players.push(player.clone());
    // Tied as a tournament's player the scenario said is to be tied, since a player is said to be
    // tied by their name whichever they are added to.
    let tie = world
        .player_to_be
        .iter()
        .find(|(each, _)| *each == player.name)
        .and_then(|(_, to_be)| to_be["worldRankingPlayerId"].as_str().map(str::to_owned));
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &player.name,
                world_ranking_name: None,
                world_ranking_player_id: tie.as_deref(),
            };
            each.add_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

/// Renames the player `name` of the team `team` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::update_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is renamed {string}")]
async fn team_player_renamed(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
    renamed: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &renamed,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            each.update_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

/// Archives the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is archived")]
async fn team_player_archived(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_team_player(&player.team_id, &player.id, false, by, at)
        })
        .await;
}

/// Restores the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is restored")]
async fn team_player_restored(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_team_player(&player.team_id, &player.id, by, at)
        })
        .await;
}

// Its competitions --------------------------------------------------------------------------------

// A second of a name is the one the scenario means from there on, which is why it says "again".
/// Adds a competition of `kind` called `name` to `tournament`.
///
/// # Panics
///
/// Where `name` is not one a competition can have, or no tournament called `tournament` was
/// created, it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::add_block`, `Tournament::add_knockout`, `Tournament::add_swiss` or `named` does,
/// and each says why it does not.
#[given(regex = r#"^a (block|Swiss|knockout) called "([^"]*)" is added(?: again)? to "([^"]*)"$"#)]
async fn competition_added(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    tournament: String,
) {
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let called = named(&name);
            match kind.as_str() {
                "block" => each.add_block(
                    &id,
                    &called,
                    one(),
                    Rounds::new(1.0).expect("rounds"),
                    None,
                    None,
                    by,
                    at,
                ),
                "Swiss" => each.add_swiss(&id, &called, one(), None, by, at),
                _ => {
                    let draw = KnockoutDraw::new(2.0, &[1.0]).expect("a draw");
                    each.add_knockout(&id, &called, &draw, None, by, at)
                }
            }
        })
        .await;
}

// Remembered by its two teams' short names as they are when it is added, which is what a scenario
// goes on calling it.
/// Adds the test between the teams `first` and `second` to `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `first` or `second`, or no tournament called `tournament`
/// was created, it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where `Tournament::add_test`,
/// `Tournament::finishes` or `Tournament::starts` does, and each says why it does not.
#[given(expr = "the test between {string} and {string} is added to {string}")]
async fn test_added(
    world: &mut HeldTournaments,
    first: String,
    second: String,
    tournament: String,
) {
    let first = world.the_team_made(&first, &tournament).clone();
    let second = world.the_team_made(&second, &tournament).clone();
    let name = format!("{} v {}", first.short_name, second.short_name);
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TestDetails {
                first_team: &first.id,
                second_team: &second.id,
                starts: each.starts(),
                finishes: each.finishes(),
                expected_matches: ExpectedMatches::new(10.0).expect("matches"),
                best_of: one(),
                group: None,
                rules: None,
            };
            each.add_test(&id, &details, by, at)
        })
        .await;
}

/// Renames the block `name` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, `renamed` is not one a competition
/// can have, or no tournament called `tournament` was created, it refuses the change, or the read
/// models do not take what it records, as `HeldTournaments::done_to` says. Otherwise never in
/// practice: only where `Tournament::update_block` does, and it says why it does not.
#[given(expr = "the block {string} of {string} is renamed {string}")]
async fn block_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.update_block(
                &id,
                &named(&renamed),
                one(),
                Rounds::new(1.0).expect("rounds"),
                false,
                None,
                None,
                by,
                at,
            )
        })
        .await;
}

/// Archives the block or test `name` of `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_competition` does, and it says why it does not.
#[given(regex = r#"^the (?:block|test) "([^"]*)" is archived in "([^"]*)"$"#)]
async fn competition_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_competition(&id, &TestPlayed::default(), by, at)
        })
        .await;
}

/// Restores the block or test `name` of `tournament`.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_competition` does, and it says why it does not.
#[given(regex = r#"^the (?:block|test) "([^"]*)" is restored in "([^"]*)"$"#)]
async fn competition_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_competition(&id, by, at)
        })
        .await;
}

/// Moves the block `name` of `tournament` up.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, or no tournament called
/// `tournament` was created, it refuses the change, or the read models do not take what it records,
/// as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::move_competition` does, and it says why it does not.
#[given(expr = "the block {string} is moved up in {string}")]
async fn competition_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_competition_id(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.move_competition(&id, Direction::Up, by, at)
        })
        .await;
}

/// Checks the read models refused the last event a scenario let be refused.
///
/// # Panics
///
/// Where no such event has been projected, or the read models took it.
#[then(expr = "projecting it is refused")]
fn projecting_it_is_refused(world: &mut HeldTournaments) {
    let projected = world
        .projected
        .as_ref()
        .expect("Nothing has been projected that could be refused.");
    assert!(projected.is_err(), "The read models took it.");
}

// What an app is told -----------------------------------------------------------------------------

/// Asks for `tournament` as an app would, on the website every tournament is on.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, the scenario's database cannot be made, or
/// the asking fails, as `HeldTournaments::ask_for_an_app` says.
#[when(expr = "{string} is read for an app")]
async fn read_for_an_app(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(ITS_WEBSITE, &id).await;
}

/// Asks for `tournament` as an app would, on the website `website`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, the scenario's database cannot be made, or
/// the asking fails, as `HeldTournaments::ask_for_an_app` says.
#[when(expr = "{string} is read for an app on the website {string}")]
async fn read_for_an_app_on(world: &mut HeldTournaments, tournament: String, website: String) {
    let id = world.the_id_of(&tournament);
    world.ask_for_an_app(&website, &id).await;
}

/// Asks for a tournament there is not, as an app would.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_an_app` says.
#[when(expr = "a tournament there is not is read for an app")]
async fn none_read_for_an_app(world: &mut HeldTournaments) {
    world
        .ask_for_an_app(ITS_WEBSITE, "tournament/there-is-not")
        .await;
}

/// Asks for the competition `name` of `tournament`, as an app would.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, no tournament called `tournament`
/// was created, the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "the competition {string} of {string} is read for an app")]
async fn competition_read_for_an_app(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&tournament);
    world.ask_for_a_competition(&of, &competition).await;
}

/// Asks for the competition `name` of `tournament` as one of the tournament `other`, as an app
/// would.
///
/// # Panics
///
/// Where no competition called `name` was added to `tournament`, no tournament called `other` was
/// created, the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "the competition {string} of {string} is read for an app as one of {string}")]
async fn competition_read_as_one_of(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    other: String,
) {
    let competition = world.the_competition_made(&name, &tournament).id.clone();
    let of = world.the_id_of(&other);
    world.ask_for_a_competition(&of, &competition).await;
}

/// Asks for a competition of a tournament there is not, as an app would.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the asking fails, as
/// `HeldTournaments::ask_for_a_competition` says.
#[when(expr = "a competition of a tournament there is not is read for an app")]
async fn competition_of_none_read(world: &mut HeldTournaments) {
    world
        .ask_for_a_competition("tournament/there-is-not", "competition/there-is-not")
        .await;
}

/// Checks the tournament asked for was not found.
///
/// # Panics
///
/// Where no tournament was asked for, or one was read.
#[then(expr = "no tournament is read")]
fn no_tournament_is_read(world: &mut HeldTournaments) {
    assert_eq!(world.in_it.read, Lookup::NothingFound);
}

/// Checks the players read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other players were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players read are (.+)$")]
fn the_players_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks no players were read.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or players were read.
#[then(expr = "no players are read")]
fn no_players_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().players, Vec::new());
}

/// Checks the player `name` was read with the world ranking name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// another world ranking name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the world ranking name {string}")]
fn player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    said: String,
) {
    assert_eq!(world.player_read(&name).world_ranking_name, said);
}

/// Checks the player `name` was read with the handicap `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// no handicap or another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the handicap {string}")]
fn player_read_with_the_handicap(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).handicap, Some(said));
}

/// Checks the player `name` was read with no handicap.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with a
/// handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with no handicap")]
fn player_read_with_no_handicap(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_read(&name).handicap, None);
}

/// Checks the player `name` was read representing `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read
/// representing nothing or something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read representing {string}")]
fn player_read_representing(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.player_read(&name).representing, Some(said));
}

/// Checks the player `name` was read with the place `place` in the tournament's order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the player was not read, or was read with
/// another place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with the place {int}")]
fn player_read_with_the_place(world: &mut HeldTournaments, name: String, place: u32) {
    assert_eq!(world.player_read(&name).position, place);
}

/// Checks the teams read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other teams were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the teams read are (.+)$")]
fn the_teams_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the team `name` was read with the short name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// another short name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is read with the short name {string}")]
fn team_read_with_the_short_name(world: &mut HeldTournaments, name: String, said: String) {
    assert_eq!(world.team_read(&name).short_name, said);
}

/// Checks the team `name` was read with the players `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// other players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)" is read with the players (.+)$"#)]
fn team_read_with_the_players(world: &mut HeldTournaments, name: String, said: String) {
    let read: Vec<&str> = world
        .team_read(&name)
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the team `name` was read with no players.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team was not read, or was read with
/// players.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is read with no players")]
fn team_read_with_no_players(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.team_read(&name).players, Vec::new());
}

/// Checks the player `name` of the team `team` was read with the world ranking name `said`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the team or its player was not read, or the
/// player was read with another world ranking name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the player {string} of the team {string} is read with the world ranking name {string}"
)]
fn team_player_read_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    said: String,
) {
    let player = world
        .team_read(&team)
        .players
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("{name} was not read."));
    assert_eq!(player.world_ranking_name, said);
}

/// Checks the competitions read are those `said` names, in its order.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or other competitions were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competitions read are (.+)$")]
fn the_competitions_read_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .read_for_an_app()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks no competitions were read.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, or competitions were read.
#[then(expr = "no competitions are read")]
fn no_competitions_are_read(world: &mut HeldTournaments) {
    assert_eq!(world.read_for_an_app().competitions, Vec::new());
}

/// Checks the competition `name` was read as one of `kind`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the competition was not read, or was read
/// as another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition "([^"]*)" is read as an? (block|swiss|knockout|test)$"#)]
fn competition_read_as(world: &mut HeldTournaments, name: String, kind: String) {
    assert_eq!(world.competition_read(&name).kind, kind);
}

/// Checks the competition `name` was read at the address `address`.
///
/// # Panics
///
/// Where no tournament was asked for, or none was read, the competition was not read, or was read
/// at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is read at the address {string}")]
fn competition_read_at(world: &mut HeldTournaments, name: String, address: String) {
    assert_eq!(world.competition_read(&name).address, address);
}

/// Checks the competition asked for was found.
///
/// # Panics
///
/// Where no competition was asked for, or it was not found.
#[then(expr = "the competition is found")]
fn the_competition_is_found(world: &mut HeldTournaments) {
    assert!(
        matches!(
            world.in_it.competition,
            Some(CompetitionOfApps::Competition { .. })
        ),
        "{:?}",
        world.in_it.competition
    );
}

/// Checks the tournament asked for was found without the competition.
///
/// # Panics
///
/// Where no competition was asked for, or something else was found.
#[then(expr = "no competition is found")]
fn no_competition_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoCompetition)
    );
}

/// Checks the tournament of the competition asked for was not found.
///
/// # Panics
///
/// Where no competition was asked for, or something else was found.
#[then(expr = "no tournament is found")]
fn no_tournament_is_found(world: &mut HeldTournaments) {
    assert_eq!(
        world.in_it.competition,
        Some(CompetitionOfApps::NoTournament)
    );
}

// What the players' pages are told ----------------------------------------------------------------

// A refusal is what some scenarios are about, so it is kept to be asked of.
/// Reads back the people of `tournament` for its pages, keeping a refusal.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, or the scenario's database cannot be made,
/// as `HeldTournaments::standing` says.
#[when(expr = "the people of {string} are read back for its pages")]
async fn people_read_back(world: &mut HeldTournaments, tournament: String) {
    let id = world.the_id_of(&tournament);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let people = standing
        .unit_of_work
        .in_transaction(|| async { pages.people_of(&id).await })
        .await;
    world.in_it.people = Some(people.map_err(|failure| failure.to_string()));
}

// As a player kept before slugs were is, which no event of the scenario's can make.
/// Loses the slug kept for the player `name` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added, they are not a player of `tournament`, or the
/// scenario's database cannot be made or does not take the change.
#[given(expr = "the slug kept for {string} of {string} is lost")]
async fn slug_lost(world: &mut HeldTournaments, name: String, tournament: String) {
    let (_, of, player) = world.the_player_made(&name).clone();
    assert_eq!(of, tournament, "{name} is not a player of {tournament}.");
    let standing = world.standing().await;
    sqlx::query("update tournament_players set slug = null where player_id = $1")
        .bind(player["playerId"].as_str())
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

/// Checks the player `name` was read for the pages with no slug.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read with a slug,
/// as `HeldTournaments::player_of_the_pages` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read with no slug")]
fn read_with_no_slug(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.player_of_the_pages(&name).slug, None);
}

/// Checks reading the people back for the pages was refused.
///
/// # Panics
///
/// Where nobody was asked for, or they were read back.
#[then(expr = "the people are not read back")]
fn people_not_read_back(world: &mut HeldTournaments) {
    assert!(
        matches!(world.in_it.people, Some(Err(_))),
        "{:?}",
        world.in_it.people
    );
}

/// Checks the player `name` was read for the pages as archived.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is read as archived")]
fn read_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.player_of_the_pages(&name).archived);
}

/// Checks the player `name` of the team `team` was read for the pages with the slug `slug`.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read with no slug
/// or another one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the team {string} is read with the slug {string}")]
fn team_player_read_with_the_slug(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    slug: String,
) {
    assert_eq!(
        world.team_player_of_the_pages(&name, &team).slug,
        Some(slug)
    );
}

/// Checks the player `name` of the team `team` was read for the pages as archived.
///
/// # Panics
///
/// Where nobody was asked for, the asking failed, the player was not read, or was read as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the team {string} is read as archived")]
fn team_player_read_as_archived(world: &mut HeldTournaments, name: String, team: String) {
    assert!(world.team_player_of_the_pages(&name, &team).archived);
}

// What is held of a team's players -----------------------------------------------------------------

// A team's player as the table holds them: their name, the ids they are kept with in each sport,
// the world ranking player they are tied to, and the name the rankings know them by.
type HeldTeamPlayer = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

// The ids a team's player is kept with, one for each sport, read from the table, since what an app
// is told does not say them.
/// Reads back the players of the team `team` of `tournament`, with the ids they are kept with.
///
/// # Panics
///
/// Where `tournament` has no team called `team`, or the scenario's database cannot be made or read.
#[when(expr = "the players of the team {string} of {string} are read back")]
async fn team_players_read_back(world: &mut HeldTournaments, team: String, tournament: String) {
    let id = world.the_team_made(&team, &tournament).id.clone();
    let standing = world.standing().await;
    let rows: Vec<HeldTeamPlayer> = sqlx::query_as(
        "select name, ac_world_ranking_id, gc_world_ranking_id, world_ranking_player_id,
                world_ranking_name
           from tournament_team_players
          where team_id = $1",
    )
    .bind(id.value())
    .fetch_all(&standing.database.pool())
    .await
    .expect("read back");
    world.in_it.team_players_held = rows
        .into_iter()
        .map(|(name, ac, gc, tied, ranked)| {
            json!({"name": name, "ac": ac, "gc": gc, "tiedTo": tied, "worldRankingName": ranked})
        })
        .collect();
}

/// Anonymises the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or the tournament
/// refuses it or the read models do not take what it records, as `HeldTournaments::done_to` says.
#[given(expr = "the player {string} of the team {string} of {string} is anonymised")]
async fn team_player_anonymised(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.anonymise_team_player(&player.team_id, &player.id, by, at)
        })
        .await;
}

/// Checks the team's player the scenario called `name`, anonymised and so called by their id, is
/// held tied to no world ranking player.
///
/// # Panics
///
/// Where no team's player called `name` was added, they are not held by their anonymous name, or
/// they are held tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player who was {string} is held tied to no world ranking player")]
fn anonymised_team_player_held_tied_to_nobody(world: &mut HeldTournaments, name: String) {
    let player = world
        .in_it
        .team_players
        .iter()
        .find(|each| each.name == name)
        .unwrap_or_else(|| panic!("No team's player called {name} was added."));
    let anonymous = anonymised_name_of(player.id.uuid());
    assert_eq!(world.held_team_player(&anonymous)["tiedTo"], Value::Null);
}

/// Checks the team's player `name` is held tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where the team's player is not held, or is held tied to another or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the team's player {string} is held tied to the world ranking player whose id is {string}"
)]
fn team_player_held_tied_to(world: &mut HeldTournaments, name: String, id: String) {
    assert_eq!(world.held_team_player(&name)["tiedTo"], json!(id));
}

/// Checks the team's player `name` is held with the world ranking name `ranked`.
///
/// # Panics
///
/// Where the team's player is not held, or is held with another world ranking name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player {string} is held with the world ranking name {string}")]
fn team_player_held_with_the_world_ranking_name(
    world: &mut HeldTournaments,
    name: String,
    ranked: String,
) {
    assert_eq!(
        world.held_team_player(&name)["worldRankingName"],
        json!(ranked)
    );
}

/// Checks the team's player `name` is held as the golf croquet world ranking player numbered
/// `number`.
///
/// # Panics
///
/// Where the database cannot be reached or keeps no such world ranking player, as
/// `HeldTournaments::ranked_id` says, the team's player is not held, or is held as another player.
#[then(expr = "the team's player {string} is held as golf croquet player {int}")]
async fn team_player_held_as_golf_croquet(world: &mut HeldTournaments, name: String, number: i32) {
    let id = world
        .ranked_id("gc_world_ranking_players", "gc_world_ranking_id", number)
        .await;
    assert_eq!(world.held_team_player(&name)["gc"], json!(id));
}

/// Checks the team's player `name` is held as no association croquet world ranking player.
///
/// # Panics
///
/// Where the team's player is not held, or is held as one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player {string} is held as no association croquet player")]
fn team_player_held_as_no_association_croquet(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.held_team_player(&name)["ac"], Value::Null);
}
