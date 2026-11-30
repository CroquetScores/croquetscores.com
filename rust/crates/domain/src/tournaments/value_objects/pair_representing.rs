//! What a doubles pair represents.

use unicode_normalization::UnicodeNormalization;

use crate::common::trim::trim;
use crate::common::unicode::case::lowercase;

fn said(written: Option<&str>) -> Option<&str> {
    written.map(trim).filter(|written| !written.is_empty())
}

// As a name is compared (pair_name.rs): without regard to locale or accents.
fn comparable(written: &str) -> String {
    lowercase(written).nfc().collect()
}

/// What the pair of two players represents: what the one that represents anything does;
/// once, as the first wrote it, where both represent the same; and where they differ,
/// both, the first then the second, with a slash between, as a reader would write two
/// clubs a pair plays for. Nothing where neither represents anything.
#[must_use]
pub fn pair_representing(first: Option<&str>, second: Option<&str>) -> Option<String> {
    match (said(first), said(second)) {
        (Some(one), Some(other)) => Some(if comparable(one) == comparable(other) {
            one.to_owned()
        } else {
            format!("{one} / {other}")
        }),
        (one, other) => one.or(other).map(str::to_owned),
    }
}
