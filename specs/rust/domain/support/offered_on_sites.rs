//! What a site offers: the site a scenario names, and what is offered on it at a place. Included by
//! the steps of the sports and of the tournament formats, which a site offers in the same way.
use croquetscores_domain::tournaments::value_objects::website::Site;

/// The site called `name`.
///
/// # Panics
///
/// Where there is no site called `name`.
pub fn site_called(name: &str) -> Site {
    match name {
        "Croquet Scores" => Site::CroquetScores,
        "Gateball Scores" => Site::GateballScores,
        other => panic!("there is no site called {other}"),
    }
}

/// Checks that what is offered at `place`, counting from nought, is `expected` by what `named`
/// answers of it.
///
/// # Panics
///
/// Where what is offered at `place` is not `expected`, or there is nothing there.
#[track_caller]
pub fn assert_offered_at<T: Copy>(
    offered: &[T],
    place: usize,
    expected: &str,
    named: fn(T) -> &'static str,
) {
    assert_eq!(offered.get(place).map(|item| named(*item)), Some(expected));
}
