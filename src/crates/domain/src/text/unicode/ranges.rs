//! A table of code points kept as runs, in order, and asked whether one is in it.

/// Whether `ranges` are each from the first code point to the last, and in order
/// without touching. A table that is not makes the search below answer wrongly
/// without saying so, so a table is not allowed to be built out of order.
pub(crate) const fn in_order(ranges: &[(u32, u32)]) -> bool {
    let mut at = 0;
    while at < ranges.len() {
        let (first, last) = ranges[at];
        if first > last || (at > 0 && ranges[at - 1].1 >= first) {
            return false;
        }
        at += 1;
    }
    true
}

/// Whether `character` is in one of `ranges`, which are in order.
pub(crate) fn contains(ranges: &[(u32, u32)], character: char) -> bool {
    let code = u32::from(character);
    ranges
        .binary_search_by(|&(first, last)| {
            if code < first {
                std::cmp::Ordering::Greater
            } else if code > last {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}
