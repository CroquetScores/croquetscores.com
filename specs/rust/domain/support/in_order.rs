//! What a scenario names one at a time, in order: the first, the second, the third. Included by the
//! steps of a country, the countries and the flags, which each check what is at a place and panic
//! the same way where there is nothing there.

/// What is at `position` among `items`, counting from 0, where the scenario counts from 1.
///
/// # Panics
///
/// Where there is nothing at `position`, saying there is no `called` at the place the scenario
/// names.
#[track_caller]
pub fn at<'a, T>(items: &'a [T], position: usize, called: &str) -> &'a T {
    items
        .get(position)
        .unwrap_or_else(|| panic!("there is no {called} {}", position + 1))
}
