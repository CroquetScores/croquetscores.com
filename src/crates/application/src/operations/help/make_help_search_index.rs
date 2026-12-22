//! Making the index of the help from the built help, if the help has changed since it was last made
//! (`postgres/help_search_index.feature`).
//!
//! What is kept is not touched when the help cannot be read: an index of the last help that could be
//! is a better answer to a reader than an empty one.

use std::fmt;

use croquetscores_domain::refused::Refused;
use serde_json::Value;

use crate::mediator::failure::Failure;
use crate::ports::help_search_index::{
    HelpFingerprinter, HelpPageToSearch, HelpPagesToSearch, HelpSearchIndex,
};

// A refusal's cause is an error, and a boxed failure is not one, so the failure is held in one that
// is, saying what it says and leading on to what it was caused by.
#[derive(Debug)]
struct Unread(Failure);

impl fmt::Display for Unread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for Unread {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}

// Where a page is, in UTF-16 units, which is what the sort compares, so that the fingerprint is the
// one already kept. Not by locale, which orders the same words differently from one machine or
// release to the next, and not by Rust's own order of characters, which differs above U+FFFF: the
// sites keep one index, and a fingerprint each made differently would have each make it again after
// the other.
fn place_of(page: &HelpPageToSearch) -> Vec<u16> {
    format!("{}/{}", page.tag, page.name)
        .encode_utf16()
        .collect()
}

// The pages as they are written before they are hashed, in the order of their keys, which a map
// would not keep, so that the fingerprint is the one already kept.
fn written(pages: &[HelpPageToSearch]) -> String {
    let each = pages.iter().map(|page| {
        format!(
            "{{\"tag\":{},\"rules\":{},\"name\":{},\"title\":{},\"headings\":{},\"text\":{}}}",
            Value::from(page.tag.as_str()),
            Value::from(page.rules.as_str()),
            Value::from(page.name.as_str()),
            Value::from(page.title.as_str()),
            Value::from(page.headings.as_slice()),
            Value::from(page.text.as_str()),
        )
    });
    format!("[{}]", each.collect::<Vec<_>>().join(","))
}

/// Makes the index from the built help, if the help has changed since it was last made. Answers
/// whether it was made. To be done in a transaction, which is what makes the replacing whole.
///
/// # Errors
///
/// `HelpSearchIndex.Unreadable` where the help cannot be read, leaving the index as it was; and the
/// index's own failure.
pub async fn make_help_search_index(
    source: &dyn HelpPagesToSearch,
    index: &dyn HelpSearchIndex,
    fingerprinter: &dyn HelpFingerprinter,
) -> Result<bool, Failure> {
    let mut pages = source.all().await.map_err(|cause| {
        Refused::because(
            "HelpSearchIndex.Unreadable",
            "The built help could not be read, so the index was left as it was.",
            Unread(cause),
        )
    })?;

    // In a fixed order, so that the same help is the same fingerprint however it was listed.
    pages.sort_by_cached_key(place_of);
    let fingerprint = fingerprinter.fingerprint_of(&written(&pages));
    if index.fingerprint().await?.as_deref() == Some(fingerprint.as_str()) {
        return Ok(false);
    }
    index.replace(&pages, &fingerprint).await?;
    Ok(true)
}
