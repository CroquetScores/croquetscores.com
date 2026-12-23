//! What the tournaments read models' world, in `support/read_models/held_tournaments.rs`, keeps of
//! a tournament and its competitions: what a tournament is to be, the rows read back, and each
//! competition the scenario added.

use serde_json::{Value, json};

use super::MANAGER;

/// What a tournament is to be, as an update says everything it is.
#[derive(Debug, Clone)]
pub struct ToBe {
    pub(super) name: String,
    pub(super) starts: String,
    pub(super) finishes: String,
    pub format: String,
    pub(super) sport: String,
    pub(super) country: String,
    pub(super) region: Option<String>,
    pub(super) website: String,
    pub(super) national: bool,
    pub(super) international: bool,
    /// Set only by the steps of what the pages show, in `support/read_models/of_pages.rs`, as is
    /// the one below.
    pub subtitle: Option<String>,
    /// Whether a test level on matches is drawn, which an event leaves out unless it is.
    pub level_tests_drawn: bool,
}

impl ToBe {
    /// The host of the website it is to be on.
    #[allow(dead_code)]
    pub fn website(&self) -> &str {
        &self.website
    }

    /// The address a tournament is found at: the year it starts in, its sport and its name as a
    /// slug.
    ///
    /// # Panics
    ///
    /// Where what it starts on is shorter than the four characters of a year, or its fourth is not
    /// the end of a character.
    pub fn address(&self) -> String {
        format!(
            "{}/{}/{}",
            &self.starts[..4],
            self.sport,
            self.name.to_lowercase().replace(' ', "-")
        )
    }

    /// What an event of either kind says of it.
    ///
    /// # Panics
    ///
    /// As `address` does: where what it starts on is shorter than the four characters of a year, or
    /// its fourth is not the end of a character.
    pub(super) fn says(&self, at: &str) -> Value {
        let mut said = json!({
            "createdBy": MANAGER,
            "occurredAt": at,
            "name": self.name,
            "starts": self.starts,
            "finishes": self.finishes,
            "format": self.format,
            "sport": self.sport,
            "country": self.country,
            "national": self.national,
            "international": self.international,
            "address": self.address(),
        });
        if let Some(region) = &self.region {
            said["region"] = json!(region);
        }
        if let Some(subtitle) = &self.subtitle {
            said["subtitle"] = json!(subtitle);
        }
        if self.level_tests_drawn {
            said["levelTestsDrawn"] = json!(true);
        }
        said
    }
}

/// A row of the tournaments table, or a tournament as a list of them holds it, so that the steps of
/// what is held ask either.
#[derive(Debug, Clone)]
pub struct HeldRow {
    pub name: String,
    pub website: String,
    pub starts: String,
    pub finishes: String,
    pub address: String,
    pub country: String,
    pub region: Option<String>,
    pub sport: String,
    pub archived: bool,
    pub national: bool,
    pub international: bool,
    /// Nothing where a list held it, since a list says nothing of when a tournament was archived
    /// or last changed.
    pub moments: Option<HeldMoments>,
}

/// When a row of the tournaments table says a tournament was created, archived and last changed,
/// in milliseconds.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_field_names,
    reason = "each is named as the column it is read from"
)]
pub struct HeldMoments {
    pub(super) created_at: i64,
    pub(super) archived_at: Option<i64>,
    pub(super) changed_at: i64,
}

impl HeldRow {
    /// When the row says the tournament was archived and last changed.
    ///
    /// # Panics
    ///
    /// Where it was held by a list, which says no moments of a tournament.
    pub(super) fn moments(&self) -> &HeldMoments {
        self.moments
            .as_ref()
            .unwrap_or_else(|| panic!("A list says no moments of {}.", self.name))
    }
}

/// A competition the scenario added, by the name it gave it, which a scenario keeps different from
/// every other's.
#[derive(Debug, Clone)]
pub struct CompetitionMade {
    pub name: String,
    pub tournament: String,
    /// What the tournament was called when the competition was added to it, which is what a
    /// scenario goes on calling it by however the tournament is renamed afterwards.
    pub added_to: String,
    pub id: String,
    /// What it is now, as an update says it, where a step of this file added it. Nothing where the
    /// tournament itself did (`support/read_models/in_tournaments.rs`), which is asked what it is
    /// instead.
    pub now: Value,
}

/// A row of the competitions table, with the name of the tournament it is in.
#[derive(Debug, Clone)]
pub(super) struct HeldCompetition {
    pub(super) id: String,
    pub(super) tournament: String,
    pub(super) world_rankings: bool,
    pub(super) archived: bool,
}
