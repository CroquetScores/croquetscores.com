//! The pictures of the guide for tournament managers, where each is written, and which of them
//! are still to be taken.
use std::path::{Path, PathBuf};

/// The guide to a tournament played by single players or pairs.
pub const STANDARD: &str = "standard-tournament";

/// The guide to a tournament played by teams.
pub const TEAMS: &str = "teams-tournament";

// Every picture the walk takes, by its guide and its name. Known before the walk begins so that a
// run asked for some of them can stop once it has them all, rather than walking the rest of the
// guide for nothing; and two guides have pictures of the same name, which are both wanted when
// that name is.
const CATALOGUE: &[(&str, &str)] = &[
    (STANDARD, "new-tournament"),
    (STANDARD, "add-player-dialog"),
    (STANDARD, "add-player-dialog-added"),
    (STANDARD, "players-tab"),
    (STANDARD, "add-pair-dialog"),
    (STANDARD, "edit-player-dialog"),
    (STANDARD, "add-competition-block"),
    (STANDARD, "add-competition-knockout"),
    (STANDARD, "add-competition-swiss"),
    (STANDARD, "competitions-tab"),
    (STANDARD, "tournament-page"),
    (STANDARD, "note-panel"),
    (STANDARD, "note-preview"),
    (STANDARD, "notes-tab"),
    (STANDARD, "delete-note-asks"),
    (STANDARD, "competition-players-tab"),
    (STANDARD, "add-players-dialog"),
    (STANDARD, "carry-forward-dialog"),
    (STANDARD, "remove-player-asks"),
    (STANDARD, "withdraw-player-asks"),
    (STANDARD, "add-score-dialog"),
    (STANDARD, "add-score-dialog-added"),
    (STANDARD, "edit-score-dialog"),
    (STANDARD, "draw-not-filled"),
    (STANDARD, "knockout-players"),
    (STANDARD, "knockout-players-fixed"),
    (STANDARD, "public-tournament"),
    (STANDARD, "public-block-grid"),
    (STANDARD, "public-block-summary"),
    (STANDARD, "public-knockout"),
    (STANDARD, "public-notes"),
    (STANDARD, "scores-tab"),
    (STANDARD, "competition-players-withdrawn"),
    (STANDARD, "archive-player-asks"),
    (STANDARD, "managers-tab"),
    (STANDARD, "managers-tab-refused"),
    (STANDARD, "remove-manager-asks"),
    (STANDARD, "scorers-tab"),
    (STANDARD, "scorer-tournament-page"),
    (STANDARD, "admin-list"),
    (STANDARD, "admin-list-archived"),
    (STANDARD, "edit-tournament"),
    (STANDARD, "add-advantage-score-dialog"),
    (TEAMS, "new-tournament"),
    (TEAMS, "tournament-page-empty"),
    (TEAMS, "tests-tab-two-teams-needed"),
    (TEAMS, "add-team-dialog"),
    (TEAMS, "add-team-dialog-added"),
    (TEAMS, "edit-team-dialog"),
    (TEAMS, "teams-tab"),
    (TEAMS, "add-team-player-dialog"),
    (TEAMS, "team-page"),
    (TEAMS, "add-test-dialog"),
    (TEAMS, "add-test-dialog-added"),
    (TEAMS, "edit-test-dialog"),
    (TEAMS, "tests-tab"),
    (TEAMS, "tournament-page"),
    (TEAMS, "add-test-score-dialog"),
    (TEAMS, "test-page-panel"),
    (TEAMS, "note-panel"),
    (TEAMS, "note-preview"),
    (TEAMS, "notes-tab"),
    (TEAMS, "delete-note-asks"),
    (TEAMS, "managers-tab"),
    (TEAMS, "remove-manager-asks"),
    (TEAMS, "scorers-tab"),
    (TEAMS, "scorer-tournament-page"),
    (TEAMS, "admin-list"),
    (TEAMS, "edit-tournament"),
    (TEAMS, "public-tournament"),
    (TEAMS, "public-players"),
    (TEAMS, "public-group"),
    (TEAMS, "public-test"),
];

/// The pictures of one language's walk: where they go, and which are still wanted.
#[derive(Debug)]
pub struct Pictures {
    /// The language's folder of the guide for tournament managers.
    guide: PathBuf,
    /// The names asked for, where only some were.
    only: Option<Vec<String>>,
    /// The pictures asked for and not yet taken.
    left: Vec<(&'static str, &'static str)>,
}

impl Pictures {
    /// The pictures of the language with `folder`, written beneath `out`, of which only those
    /// named `only` are taken where some are named.
    #[must_use]
    pub fn new(out: &Path, folder: &str, only: Option<&[String]>) -> Self {
        let left = CATALOGUE
            .iter()
            .copied()
            .filter(|(_, name)| only.is_none_or(|only| only.iter().any(|named| named == name)))
            .collect();
        Self {
            guide: out.join(folder).join("tournament-managers"),
            only: only.map(<[String]>::to_vec),
            left,
        }
    }

    /// Whether the picture `name` of the guide `kind` is to be taken.
    ///
    /// # Panics
    ///
    /// Where the walk takes a picture the catalogue does not hold, which would keep a run asked
    /// for it from knowing when it was done.
    #[must_use]
    pub fn wanted(&self, kind: &str, name: &str) -> bool {
        assert!(
            CATALOGUE.contains(&(kind, name)),
            "{kind}/{name} is not in the catalogue of pictures."
        );
        self.only
            .as_ref()
            .is_none_or(|only| only.iter().any(|named| named == name))
    }

    /// Where the picture `name` of the guide `kind` is written, its folder made.
    ///
    /// # Errors
    ///
    /// Where the folder cannot be made.
    pub fn path(&self, kind: &str, name: &str) -> std::io::Result<PathBuf> {
        let directory = self.guide.join(kind).join("images");
        std::fs::create_dir_all(&directory)?;
        Ok(directory.join(format!("{name}.png")))
    }

    /// Notes the picture `name` of the guide `kind` as taken, and answers whether every picture
    /// asked for now is, which only a run asked for some of them can be before its end.
    pub fn taken(&mut self, kind: &str, name: &str) -> bool {
        self.left.retain(|picture| *picture != (kind, name));
        self.all_taken()
    }

    /// Whether every picture asked for has been taken, which only a run asked for some of them can
    /// be before its end, and a run asked only for names that are no picture of the guide is
    /// before its beginning.
    #[must_use]
    pub fn all_taken(&self) -> bool {
        self.only.is_some() && self.left.is_empty()
    }

    /// The names asked for that are not pictures of the guide, or were not taken.
    #[must_use]
    pub fn not_taken(&self) -> Vec<String> {
        let Some(only) = &self.only else {
            return self
                .left
                .iter()
                .map(|(kind, name)| format!("{kind}/{name}"))
                .collect();
        };
        let mut missing: Vec<String> = only
            .iter()
            .filter(|named| !CATALOGUE.iter().any(|(_, name)| name == named))
            .cloned()
            .collect();
        missing.extend(
            self.left
                .iter()
                .map(|(kind, name)| format!("{kind}/{name}")),
        );
        missing
    }
}
