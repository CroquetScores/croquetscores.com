//! A heading as it is laid out, for the steps of a block's grid and its summary: the words of a
//! heading of more than one are parted by line breaks rather than spaces, which leave nothing
//! between them in its text, so a heading is read a line at a time. The TypeScript harness's was
//! `specs/web/support/headings.ts`.
use playwright_rs::Locator;

/// Each line of `heading` as it is laid out, trimmed.
///
/// # Panics
///
/// Where the heading cannot be read.
pub async fn lines_of(heading: &Locator) -> Vec<String> {
    heading
        .inner_text()
        .await
        .expect("the heading read")
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `heading`'s lines read as one, a space between each.
///
/// # Panics
///
/// Where the heading cannot be read.
pub async fn heading_of(heading: &Locator) -> String {
    lines_of(heading).await.join(" ")
}
