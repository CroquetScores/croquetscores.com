//! The help as it is searched (`postgres_help_search_index.feature`): a copy of the built help, made
//! again whole when the build changes.

use async_trait::async_trait;

use crate::failure::Failure;

/// A page of the help, as it is put into the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpPageToSearch {
    /// The language it is written in, by the tag the site knows it by.
    pub tag: String,
    /// What Postgres calls the rules of that language: "english", "simple".
    pub rules: String,
    /// What the help calls the page, as the help's address for it names it.
    pub name: String,
    /// What the page is titled.
    pub title: String,
    /// The page's headings, in the order they come.
    pub headings: Vec<String>,
    /// What the page says, as plain text.
    pub text: String,
}

/// A page the index found for a question.
#[derive(Debug, Clone, PartialEq)]
pub struct HelpSearchResult {
    /// What the help calls the page, as the help's address for it names it.
    pub name: String,
    /// What the page is titled.
    pub title: String,
    /// Between 0 and 1, more for a better answer. Not to be compared between questions, only
    /// between the results of one.
    pub score: f64,
    /// Some of the page around the words that matched, with each of them between
    /// [`SNIPPET_START`] and [`SNIPPET_END`]. Plain text: whoever shows it is to escape it before
    /// putting those marks back as markup.
    pub snippet: String,
}

/// Put before a word of a snippet that matched. A private use character, which no page has.
pub const SNIPPET_START: &str = "\u{E000}";

/// Put after a word of a snippet that matched.
pub const SNIPPET_END: &str = "\u{E001}";

/// The most results a search gives.
pub const MOST_HELP_SEARCH_RESULTS: u32 = 10;

/// The help as it is searched.
#[async_trait]
pub trait HelpSearchIndex: Send + Sync + 'static {
    /// What the pages kept were made from, if any have been kept and are all still kept: an index
    /// that has lost some has no fingerprint, so that it is made again.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn fingerprint(&self) -> Result<Option<String>, Failure>;

    /// Keeps `pages` and nothing else, as made from `fingerprint`. All of the pages kept before go
    /// and all of these come, or neither does.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn replace(&self, pages: &[HelpPageToSearch], fingerprint: &str) -> Result<(), Failure>;

    /// The pages of the language with `tag` that have any of the words `query` names, best first,
    /// no more than [`MOST_HELP_SEARCH_RESULTS`]. `query` is quoted words joined by " | ", as the
    /// site's synonyms make it; `rules` are those the language is searched by.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn search(
        &self,
        tag: &str,
        rules: &str,
        query: &str,
    ) -> Result<Vec<HelpSearchResult>, Failure>;
}

/// What the help is fingerprinted with: a hash of what it says, so that the same help is seen to be
/// the same. The application says what is hashed, since that is what has to be written exactly as
/// the TypeScript site writes it; the hashing is the infrastructure's, as every hash is.
pub trait HelpFingerprinter: Send + Sync {
    /// The fingerprint of `written`, as the TypeScript site makes it: SHA-256, in lower case hex.
    fn fingerprint_of(&self, written: &str) -> String;
}

/// The pages of the built help, for the index to be made from.
#[async_trait]
pub trait HelpPagesToSearch: Send + Sync {
    /// Every page of every language.
    ///
    /// # Errors
    ///
    /// Where the help cannot be read.
    async fn all(&self) -> Result<Vec<HelpPageToSearch>, Failure>;
}
