//! The pages of the help that answer a question (`search_help.feature`).

use std::sync::Arc;

use async_trait::async_trait;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::ports::help_search_index::{HelpSearchIndex, HelpSearchResult};

/// The pages of the help in the language with `tag` that have any of the words `query` names, best
/// first. The words are already expanded, and `rules` already chosen, by whoever knows the
/// language.
#[derive(Debug)]
pub struct SearchHelp {
    /// The language, by the tag the site knows it by.
    pub tag: String,
    /// What Postgres calls the rules the language is searched by.
    pub rules: String,
    /// Quoted words joined by " | ".
    pub query: String,
}

impl Query for SearchHelp {
    type Answer = Vec<HelpSearchResult>;
}

/// What searching the help is done by.
pub struct SearchHelpHandler {
    index: Arc<dyn HelpSearchIndex>,
}

impl std::fmt::Debug for SearchHelpHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SearchHelpHandler")
            .finish_non_exhaustive()
    }
}

impl SearchHelpHandler {
    /// Searching `index`.
    #[must_use]
    pub fn new(index: Arc<dyn HelpSearchIndex>) -> Self {
        Self { index }
    }
}

/// Which pages match, how they are ranked and how many come back is the index's to say, so what it
/// finds is answered as it found it, and a failure of it is passed on unchanged.
#[async_trait]
impl QueryHandler for SearchHelpHandler {
    type Query = SearchHelp;

    async fn handle(&self, query: &SearchHelp) -> Result<Vec<HelpSearchResult>, Failure> {
        self.index
            .search(&query.tag, &query.rules, &query.query)
            .await
    }
}
