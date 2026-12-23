//! The competitions the tournaments read models' world, in
//! `support/read_models/held_tournaments.rs`, adds and changes by their events and finds again by
//! the names the scenario gave them, with the step that renames one at a moment.

use std::str::FromStr;

use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use cucumber::given;
use serde_json::{Value, json};

use super::made_and_held::{CompetitionMade, HeldCompetition};
use super::{AT, HeldTournaments};

impl HeldTournaments {
    /// The last added of that name, since a name is free to be given again once the competition
    /// that had it is archived.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to the tournament `tournament`.
    pub fn the_competition_made(&mut self, name: &str, tournament: &str) -> &mut CompetitionMade {
        self.competitions_made
            .iter_mut()
            .rfind(|made| made.name == name && made.tournament == tournament)
            .unwrap_or_else(|| panic!("{tournament} has no {name}."))
    }

    /// A competition of the tournament `called` remembered by `name`, which is what a scenario goes
    /// on calling it whatever it is renamed.
    #[allow(dead_code)]
    pub fn competition_remembered(&mut self, name: &str, called: &str) -> CompetitionId {
        let id = CompetitionId::mint();
        self.competitions_made.push(CompetitionMade {
            name: name.to_owned(),
            tournament: called.to_owned(),
            added_to: called.to_owned(),
            id: id.value().to_owned(),
            now: Value::Null,
        });
        id
    }

    /// The id of the competition `name` last added to the tournament `tournament`.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `tournament`, or its id is not written as
    /// one, which it always is in practice.
    #[allow(dead_code)]
    pub fn the_competition_id(&mut self, name: &str, tournament: &str) -> CompetitionId {
        CompetitionId::from_str(&self.the_competition_made(name, tournament).id).expect("an id")
    }

    /// The order after every competition the scenario gave the tournament `called`, as the
    /// tournament gives one to a competition added or archived.
    ///
    /// # Panics
    ///
    /// Never in practice: a scenario adds nowhere near as many competitions as cannot be counted.
    pub fn next_competition_order(&self, called: &str) -> i64 {
        let before = self
            .competitions_made
            .iter()
            .filter(|made| made.tournament == called)
            .count();
        (i64::try_from(before).expect("a count") + 1) * ORDER_STEP
    }

    /// A block of one round called `name` added to the tournament `called`, after those it has.
    ///
    /// # Panics
    ///
    /// As `competition_added` does: where the scenario already has a competition called `name`, or
    /// the tournament `called` was not created or the event cannot be appended.
    pub async fn block_added(&mut self, called: &str, name: &str, world_rankings: bool) {
        self.competition_added(called, name, "block", world_rankings)
            .await;
    }

    /// A competition of `kind`, a block, a knockout or a Swiss, called `name`, added to the
    /// tournament `called` after those it has: a block of one round, a knockout of two places and a
    /// Swiss, each played the best of 1.
    ///
    /// # Panics
    ///
    /// Where the scenario already has a competition called `name`, `kind` is not a block, a
    /// knockout or a Swiss, no tournament called `called` was created, or the event cannot be
    /// appended, as `append_to` says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_added(
        &mut self,
        called: &str,
        name: &str,
        kind: &str,
        world_rankings: bool,
    ) {
        // What is held of a competition is found by its name alone.
        assert!(
            self.competitions_made.iter().all(|made| made.name != name),
            "The scenario already has a competition called {name}."
        );
        let id = CompetitionId::mint().value().to_owned();
        let order = self.next_competition_order(called);
        let mut now = json!({
            "competitionId": id,
            "name": name,
            "handicap": false,
            "drawsAllowed": false,
            "worldRankings": world_rankings,
        });
        match kind {
            "block" => {
                now["bestOf"] = json!(1);
                now["rounds"] = json!(1);
                now["tieBreak"] = json!("net-games-net-hoops-who-beat-who");
            }
            "knockout" => {
                now["places"] = json!(2);
                now["rounds"] = json!([1]);
            }
            "swiss" => now["bestOf"] = json!(1),
            other => panic!("{other} is no kind of competition a search keeps."),
        }
        let mut said = now.clone();
        said["createdBy"] = json!(self.creator_of(called).value());
        said["occurredAt"] = json!(AT);
        said["slug"] = json!(name.to_lowercase().replace(' ', "-"));
        said["order"] = json!(order);
        self.competitions_made.push(CompetitionMade {
            name: name.to_owned(),
            tournament: called.to_owned(),
            added_to: called.to_owned(),
            id,
            now,
        });
        self.append_to(called, &format!("tournament-{kind}-added"), &said)
            .await;
    }

    /// The block `name` of the tournament `called` said again as `change` leaves it, as an update
    /// says the whole of what it is.
    ///
    /// # Panics
    ///
    /// As `competition_updated` does: where no block called `name` was added to `called` by a step
    /// of this file, or the update cannot be appended.
    pub async fn block_updated(
        &mut self,
        called: &str,
        name: &str,
        change: impl FnOnce(&mut Value),
    ) {
        self.competition_updated(called, name, AT, change).await;
    }

    /// The competition `name` of the tournament `called` said again at `at` as `change` leaves it,
    /// by the update of its own kind, which is told by what it says it is: only a knockout has
    /// places, and only a block a tie break.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to `called`, it was added by the tournament
    /// itself rather than by a step of this file, or the update cannot be appended, as `append_to`
    /// says. Where `HeldTournaments::creator_of` does, as it says.
    #[allow(dead_code)]
    pub async fn competition_updated(
        &mut self,
        called: &str,
        name: &str,
        at: &str,
        change: impl FnOnce(&mut Value),
    ) {
        let made = self.the_competition_made(name, called);
        assert!(
            !made.now.is_null(),
            "{name} was added by the tournament itself, and is changed by it."
        );
        change(&mut made.now);
        let kind = if made.now.get("places").is_some() {
            "knockout"
        } else if made.now.get("tieBreak").is_some() {
            "block"
        } else {
            "swiss"
        };
        let mut said = made.now.clone();
        said["createdBy"] = json!(self.creator_of(called).value());
        said["occurredAt"] = json!(at);
        self.append_to(called, &format!("tournament-{kind}-updated"), &said)
            .await;
    }

    /// The competition `name` as it was added to the tournament then called `tournament`.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added to a tournament then called `tournament`.
    pub fn the_competition_added(&self, name: &str, tournament: &str) -> &CompetitionMade {
        self.competitions_made
            .iter()
            .rfind(|made| made.name == name && made.added_to == tournament)
            .unwrap_or_else(|| panic!("No {name} was added to {tournament}."))
    }

    /// The competition `name` as the competitions were last read back.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was added, or it is not among those read back.
    pub(super) fn held_competition(&self, name: &str) -> &HeldCompetition {
        let made = self
            .competitions_made
            .iter()
            .find(|made| made.name == name)
            .unwrap_or_else(|| panic!("No competition called {name} was added."));
        self.competitions_held
            .iter()
            .find(|held| held.id == made.id)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.competitions_held))
    }
}

/// Said again whole, with its new name, by the update of its own kind.
///
/// # Panics
///
/// Where no competition called `name` was added to `called` by a step of this file, where `at` is
/// not a moment, or where the update cannot be appended, as `HeldTournaments::competition_updated`
/// says.
#[given(expr = "the competition {string} of {string} is renamed {string} at {string}")]
async fn competition_renamed_at(
    world: &mut HeldTournaments,
    name: String,
    called: String,
    renamed: String,
    at: String,
) {
    world
        .competition_updated(&called, &name, &at, |now| now["name"] = json!(renamed))
        .await;
}
