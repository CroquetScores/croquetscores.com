//! A player of the website, with the tournaments they are in (`player_of_website.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::websites::searching::{PlayerOfWebsiteFound, SearchByWebsite};

/// The player of the website being read whose page is at `slug`. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PlayerOfWebsite {
    /// The website being read, by its host.
    pub website: String,
    /// The address the player's world ranking name makes, as `sam-someone`.
    pub slug: String,
}

impl Query for PlayerOfWebsite {
    type Answer = PlayerOfWebsiteFound;
}

/// What a player of a website is answered by.
pub struct PlayerOfWebsiteHandler {
    searched: Arc<dyn SearchByWebsite>,
}

impl std::fmt::Debug for PlayerOfWebsiteHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayerOfWebsiteHandler")
            .finish_non_exhaustive()
    }
}

impl PlayerOfWebsiteHandler {
    /// Answering from what `searched` keeps.
    #[must_use]
    pub fn new(searched: Arc<dyn SearchByWebsite>) -> Self {
        Self { searched }
    }
}

#[async_trait]
impl QueryHandler for PlayerOfWebsiteHandler {
    type Query = PlayerOfWebsite;

    async fn handle(&self, query: &PlayerOfWebsite) -> Result<PlayerOfWebsiteFound, Failure> {
        let website = Website::from_str(&query.website).map_err(as_refusal)?;
        // A person with no tournament that has them in use is no player of the website, so one
        // whose every place is archived is refused as one nobody ever added is.
        self.searched
            .player(website, &query.slug)
            .await?
            .ok_or_else(|| as_refusal("PlayerOfWebsite.NoSuchPlayer").into())
    }
}
