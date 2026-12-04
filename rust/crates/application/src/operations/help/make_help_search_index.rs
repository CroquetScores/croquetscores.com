//! Making the index of the help from the built help, if the help has changed since it was last made
//! (postgres_help_search_index.feature).
//!
//! What is kept is not touched when the help cannot be read: an index of the last help that could be
//! is a better answer to a reader than an empty one.

use std::cmp::Ordering;
use std::fmt;

use croquetscores_domain::refused::Refused;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::failure::Failure;
use crate::help_search_index::{HelpPageToSearch, HelpPagesToSearch, HelpSearchIndex};

// Why the help could not be read, kept as the refusal's cause so that the log can say both.
#[derive(Debug)]
struct Unread(Failure);

impl fmt::Display for Unread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for Unread {}

// By the units the TypeScript site's strings are made of and not by locale: a locale orders the
// same words differently from one machine or one release to the next, and every start would then
// take the same help for another and write it all again. Those units and not Rust's own order of
// characters, since the two sites keep one index, and a fingerprint each made differently would
// have each make it again whenever the other had.
fn by_where_it_is(first: &HelpPageToSearch, second: &HelpPageToSearch) -> Ordering {
    let place = |page: &HelpPageToSearch| format!("{}/{}", page.tag, page.name);
    place(first)
        .encode_utf16()
        .cmp(place(second).encode_utf16())
}

// The pages as the TypeScript site writes them before it hashes them, in the order of its keys,
// which a map would not keep.
fn written(pages: &[HelpPageToSearch]) -> String {
    let each = pages.iter().map(|page| {
        format!(
            "{{\"tag\":{},\"rules\":{},\"name\":{},\"title\":{},\"headings\":{},\"text\":{}}}",
            Value::from(page.tag.as_str()),
            Value::from(page.rules.as_str()),
            Value::from(page.name.as_str()),
            Value::from(page.title.as_str()),
            Value::from(page.headings.clone()),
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
) -> Result<bool, Failure> {
    let mut pages = source.all().await.map_err(|cause| {
        Refused::because(
            "HelpSearchIndex.Unreadable",
            "The built help could not be read, so the index was left as it was.",
            Unread(cause),
        )
    })?;

    // In a fixed order, so that the same help is the same fingerprint however it was listed.
    pages.sort_by(by_where_it_is);
    let fingerprint = hex::encode(Sha256::digest(written(&pages).as_bytes()));
    if index.fingerprint().await?.as_deref() == Some(fingerprint.as_str()) {
        return Ok(false);
    }
    index.replace(&pages, &fingerprint).await?;
    Ok(true)
}
