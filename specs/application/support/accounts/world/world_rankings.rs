//! The world of the application's features about accounts and tournaments, in
//! `support/accounts.rs`: what stands in for the world rankings' site, what keeps their players,
//! and what the steps of the world rankings keep.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportReport;
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentInUnlistedCountry;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsPage;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::PlayersMatching;
use croquetscores_application::ports::world_rankings::world_ranking_countries::WorldRankingCountries;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListedPlayer, WorldRankingLists, WorldRankingSport,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::opaque::Opaque;

/// How the stand-in for the world rankings' site answers a sport's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListAnswer {
    /// With the list, as the scenario has written it.
    List,
    /// With a failure.
    Failure,
    /// With the list, after the reading has stopped waiting for it.
    Late,
}

/// What stands in for the world rankings' site, as the scenarios tell it: what each sport's list
/// holds and how it answers. What it is, a site on a port of its own or anything else that answers
/// as the site does, is for the infrastructure's steps to say (`support/world_rankings.rs`).
pub trait Rankings: Send + Sync {
    /// Adds a line naming `full_name` to `sport`'s list, with the country a golf croquet line says,
    /// as the three letters that sport writes it in, which an association croquet line does not.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn names(&self, sport: WorldRankingSport, full_name: &str, country: Option<&str>);

    /// Takes every line naming `full_name` off `sport`'s list.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn no_longer_names(&self, sport: WorldRankingSport, full_name: &str);

    /// Gives the player named `was` the name `now`, as the rankings do when a player's name is
    /// corrected: the line keeps its number, so it is still the same player.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn renames(&self, sport: WorldRankingSport, was: &str, now: &str);

    /// Adds `line` to `sport`'s list exactly as it is written.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn has(&self, sport: WorldRankingSport, line: &[u8]);

    /// Empties `sport`'s list.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn empties(&self, sport: WorldRankingSport);

    /// Answers `sport`'s list as `how` says.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn answers(&self, sport: WorldRankingSport, how: ListAnswer);

    /// Nothing listening is as unreachable as a site gets.
    fn cannot_be_reached(&self);

    /// The path of every request made of it, in order.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn asked(&self) -> Vec<String>;

    /// The path `sport`'s list is served at.
    fn path_of(&self, sport: WorldRankingSport) -> String;
}

/// What keeps the world ranking players, as the scenarios read them back: from where anybody would
/// read them, and not through what keeps them.
#[async_trait]
pub trait KeepsWorldRankings: Send + Sync {
    /// Every name kept for `sport`, archived or not.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn names_kept(&self, sport: WorldRankingSport) -> Vec<String>;

    /// Whether the player of `sport` called `name` is archived, or nothing where nobody is kept by
    /// it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn archived(&self, sport: WorldRankingSport, name: &str) -> Option<bool>;

    /// Puts a player called `name` straight into `sport`'s table, as an import would have left
    /// them, with the next world ranking number and, where the sport has countries, from England.
    /// Nothing where a player of that name is already there.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the player.
    async fn put_in(&self, sport: WorldRankingSport, name: &str);

    /// Puts a golf croquet player called `name` from `country` straight into its table, with the
    /// next world ranking number, whether or not a player of that name is there already: a name and
    /// a country are what tell two golf croquet players apart.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the player.
    async fn put_in_from(&self, name: &str, country: &str);

    // Changes one thing of the player of `sport` called `name` straight in the table, as an import
    // would have left it: when they last changed, when they were archived, where they are from, or
    // their world ranking number.
    /// Changes when the player of `sport` called `name` last changed.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn last_changed_at(&self, sport: WorldRankingSport, name: &str, at: &str);

    /// Changes when the player of `sport` called `name` was archived.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn archived_at(&self, sport: WorldRankingSport, name: &str, at: &str);

    /// Changes where the player of `sport` called `name` is from.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn is_from(&self, sport: WorldRankingSport, name: &str, country: &str);

    /// Changes the world ranking number of the player of `sport` called `name`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn numbered(&self, sport: WorldRankingSport, name: &str, number: i64);

    /// The site's own identifier for each player of `sport` called `name`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn identifiers(&self, sport: WorldRankingSport, name: &str) -> Vec<String>;

    /// The site's own identifier for each golf croquet player called `name` from `country`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn identifiers_from(&self, name: &str, country: &str) -> Vec<String>;

    /// Ties a tournament that cannot be read to the association croquet player called `name`, in
    /// the read models of the tournaments' players, as a copy of a player tied to them that names
    /// no tournament.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where no tournament's player is tied to them.
    async fn tie_an_unreadable_tournament_to(&self, name: &str);

    /// The name of the world ranking player, of either sport, that the tournament player whose id
    /// is `player` is kept with in the read models of the tournaments' players, or nothing where
    /// they are kept with none.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query,
    /// or where no tournament player has that id.
    async fn known_as(&self, player: &str) -> Option<String>;
}

/// The world rankings', in `support/world_rankings/world_rankings.rs` and beside it.
#[derive(Debug, Default)]
pub struct WorldRankings {
    // What reads the lists, the stand-in for the site it reads them from, and what keeps the
    // players.
    pub lists: Option<Opaque<Arc<dyn WorldRankingLists>>>,
    pub rankings: Option<Opaque<Arc<dyn Rankings>>>,
    pub keeping: Option<Opaque<Arc<dyn KeepsWorldRankings>>>,
    /// What the last reading of a list answered, or refused with.
    pub read: Option<Result<Vec<ListedPlayer>, Failure>>,
    // Everything the last import reported, in order, and every error said, with its details, in
    // the words a log would have them in.
    pub reports: Arc<Mutex<Vec<ImportReport>>>,
    pub errors: Arc<Mutex<Vec<String>>>,
    /// Whether the queue refuses what the import gives it, as an administrator who cannot be
    /// reached would.
    pub queue_refusing: Arc<AtomicBool>,
    /// Whether the reading of the lists fails as the site itself fails, which is not a list
    /// refused: what a broken connection to the database or a mistake in the code would do.
    pub reading_broken: Arc<AtomicBool>,
    /// What the last finding of the players a name may be answered.
    pub matched: Option<PlayersMatching>,
    // What the next asking for a sport's players for an app asks, and what the last answered.
    pub players_changed_since_asked: Option<ReadOnlyDate>,
    pub players_page_size_asked: Option<f64>,
    pub players_for_apps: Option<WorldRankingPlayersForAppsPage>,
    // The countries the lists of events name, as the scenario says they do, and what the last
    // listing of the tournaments in countries they do not name answered.
    pub listed_countries: Arc<ListedCountries>,
    pub unlisted: Option<Vec<TournamentInUnlistedCountry>>,
}

/// The countries each sport's list of events names, which is nothing until a scenario says
/// otherwise. The reading of the files they come from is the infrastructure's
/// (`world_rankings/file_countries.feature`).
#[derive(Debug, Default)]
pub struct ListedCountries {
    /// The countries named, by sport.
    pub named:
        Mutex<std::collections::HashMap<WorldRankingSport, std::collections::HashSet<String>>>,
}

impl WorldRankingCountries for ListedCountries {
    /// The countries `sport`'s list of events names, as the scenario says it does.
    ///
    /// # Panics
    ///
    /// Where a lock on the countries named has been poisoned by a panic while it was held.
    fn countries_of(&self, sport: WorldRankingSport) -> std::collections::HashSet<String> {
        self.named
            .lock()
            .expect("the countries named")
            .get(&sport)
            .cloned()
            .unwrap_or_default()
    }
}
