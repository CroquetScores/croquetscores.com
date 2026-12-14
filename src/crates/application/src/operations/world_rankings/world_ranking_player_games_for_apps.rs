//! The games of a world ranking player, a page at a time, as an app lists them
//! (`world_ranking_player_games_for_apps.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::failure::Failure;
use crate::query::Query;
use crate::query_handler::QueryHandler;
use crate::world_ranking_lists::WorldRankingSport;
use crate::world_ranking_players::{KeptWorldRankingPlayerGame, WorldRankingPlayerGamesKept};

/// The most games an answer holds, whatever was asked for.
pub const MOST_GAMES_IN_A_PAGE: usize = 100;

// The largest whole number a request's number counts exactly, which is as far as the TypeScript
// site's check of a whole number goes; one beyond it is refused as not whole, as it is there.
const LARGEST_WHOLE: f64 = 9_007_199_254_740_991.0;

/// The games of the world ranking player of `sport` the site gave `player_id`, those that changed
/// after `changed_since` where one is given, page `page` of pages of `page_size`, for an app. For
/// anybody, so it names nobody. A page size over `MOST_GAMES_IN_A_PAGE` is answered as that size
/// and not refused. The page and its size are numbers as a request gives them, so that one that is
/// not whole is refused rather than rounded.
#[derive(Debug)]
pub struct WorldRankingPlayerGamesForApps {
    /// The sport whose world rankings the player is in.
    pub sport: WorldRankingSport,
    /// The player, by the id the site gave them.
    pub player_id: String,
    /// Only the games changed after this, where it is given.
    pub changed_since: Option<ReadOnlyDate>,
    /// Counted from 1.
    pub page: f64,
    /// How many a page is to hold, held to `MOST_GAMES_IN_A_PAGE`.
    pub page_size: f64,
}

/// One page of the games, and what an app needs to ask for the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRankingPlayerGamesForAppsPage {
    /// The games on this page, in the order they were added in.
    pub games: Vec<KeptWorldRankingPlayerGame>,
    /// How many there are in all, on every page.
    pub total: usize,
    /// Which page this is, counted from 1.
    pub page: usize,
    /// What the page was held to: no more than was asked for, and no more than
    /// `MOST_GAMES_IN_A_PAGE`.
    pub page_size: usize,
    /// The page after this one, or nothing where this is the last.
    pub next: Option<usize>,
    /// When the latest of all of them last changed, on every page, so that every page of a list
    /// says the same of whether the list has changed. Nothing where there are none.
    pub changed_at: Option<ReadOnlyDate>,
}

impl Query for WorldRankingPlayerGamesForApps {
    type Answer = WorldRankingPlayerGamesForAppsPage;
}

/// What telling an app a world ranking player's games is done by.
pub struct WorldRankingPlayerGamesForAppsHandler {
    kept: Arc<dyn WorldRankingPlayerGamesKept>,
}

impl std::fmt::Debug for WorldRankingPlayerGamesForAppsHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorldRankingPlayerGamesForAppsHandler")
            .finish_non_exhaustive()
    }
}

impl WorldRankingPlayerGamesForAppsHandler {
    /// Telling the games `kept` keeps.
    #[must_use]
    pub fn new(kept: Arc<dyn WorldRankingPlayerGamesKept>) -> Self {
        Self { kept }
    }
}

fn refused(code: &'static str, message: &str) -> Failure {
    Box::new(Refused::new(code, message))
}

fn is_whole(number: f64) -> bool {
    number.is_finite() && number.fract() == 0.0 && number.abs() <= LARGEST_WHOLE
}

// Each refused in the order the TypeScript query checks them as it is made, and before the player
// is looked for, so that a request wrong in two ways is told the same of it by both.
fn checked(query: &WorldRankingPlayerGamesForApps) -> Result<(), Failure> {
    if !is_whole(query.page) {
        return Err(refused(
            "WorldRankingPlayerGamesForApps.PageNotWhole",
            "The page is not a whole number.",
        ));
    }
    if query.page < 1.0 {
        return Err(refused(
            "WorldRankingPlayerGamesForApps.PageOutOfRange",
            "There is no such page.",
        ));
    }
    if !is_whole(query.page_size) {
        return Err(refused(
            "WorldRankingPlayerGamesForApps.PageSizeNotWhole",
            "The page size is not a whole number.",
        ));
    }
    if query.page_size < 1.0 {
        return Err(refused(
            "WorldRankingPlayerGamesForApps.PageSizeOutOfRange",
            "A page cannot hold none.",
        ));
    }
    Ok(())
}

/// Paged here and not by the database, as in the TypeScript site: the total and the date of the
/// list both need every game that matches.
#[async_trait]
impl QueryHandler for WorldRankingPlayerGamesForAppsHandler {
    type Query = WorldRankingPlayerGamesForApps;

    // The page and its size are whole, positive and no larger than `LARGEST_WHOLE` once they are
    // past the checks, so making them integers loses nothing where a `usize` is 64 bits, as it is
    // on every machine the site is built for.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "whole, positive and in bounds once past the checks"
    )]
    async fn handle(
        &self,
        query: &WorldRankingPlayerGamesForApps,
    ) -> Result<WorldRankingPlayerGamesForAppsPage, Failure> {
        checked(query)?;
        let Some(matching) = self
            .kept
            .changed_after(query.sport, &query.player_id, query.changed_since)
            .await?
        else {
            return Err(refused(
                "WorldRankingPlayerGamesForApps.PlayerNotFound",
                "There is no such world ranking player.",
            ));
        };
        let page = query.page as usize;
        let page_size = (query.page_size as usize).min(MOST_GAMES_IN_A_PAGE);
        // Saturating, since a page far past the last is still a page of none and not a failure.
        let first = (page - 1).saturating_mul(page_size);
        let total = matching.len();
        let changed_at = matching.iter().map(|game| game.changed_at).max();
        let next = (first.saturating_add(page_size) < total).then_some(page + 1);
        let games = matching.into_iter().skip(first).take(page_size).collect();
        Ok(WorldRankingPlayerGamesForAppsPage {
            games,
            total,
            page,
            page_size,
            next,
            changed_at,
        })
    }
}
