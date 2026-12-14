//! Reading what was drawn as a reader sees it: elements found by a selector, and the words they
//! say. Included by the steps of the features that check drawn HTML, `layout.feature` and
//! `markdown.feature`.
use scraper::{ElementRef, Selector};

/// Reads `css` as a selector.
///
/// # Panics
///
/// Where `css` is not a selector.
pub fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|_| panic!("{css} is a selector."))
}

/// The words an element says, with every run of white space as one space, as a reader sees them.
pub fn words_of(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
