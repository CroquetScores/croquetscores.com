//! The two scores a request for a game is for, once the competition says whether it is Advantage:
//! as typed where it is not, and, where it is, the scoring fractions the hoops and targets typed
//! make.

use croquetscores_domain::text::trim;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::ScoringFraction;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::Code;

/// A side's hoops or target as it was typed: a number, or text with a "w" after it where the side
/// is declared the winner.
#[derive(Debug, Clone, PartialEq)]
pub enum Typed {
    /// Said as a number, which has no mark.
    Number(f64),
    /// As it was typed.
    Text(String),
}

/// What a request for a game says of its two scores.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScoresAsked {
    /// The winner's score as it was typed, as "26" or "6w", in a competition that is not Advantage.
    pub winner_score: Option<String>,
    /// The loser's score as it was typed.
    pub loser_score: Option<String>,
    /// In an Advantage competition, in place of the scores, the hoops the winner made.
    pub winner_hoops: Option<Typed>,
    /// The winner's target.
    pub winner_target: Option<Typed>,
    /// The hoops the loser made.
    pub loser_hoops: Option<Typed>,
    /// The loser's target.
    pub loser_target: Option<Typed>,
}

/// What a side's hoops or target was typed as.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadTyped {
    /// Its number: nothing where none was typed, and not a number where what was typed is not one
    /// to look at, so that it is refused as a scoring fraction refuses it.
    pub count: Option<f64>,
    /// Whether a "w" was typed after it, which declares that side the winner as "6w" does for a
    /// score, whichever of the hoops and the target it is typed after.
    pub marked: bool,
}

// A number as it is typed: digits, with a minus sign before them or a decimal point among them at
// most, so that anything else is not a number rather than whatever a parser would make of it.
fn is_a_number_typed(digits: &str) -> bool {
    let unsigned = digits.strip_prefix('-').unwrap_or(digits);
    let (whole, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, None), |(whole, fraction)| {
            (whole, Some(fraction))
        });
    let all_digits =
        |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    all_digits(whole) && fraction.is_none_or(all_digits)
}

/// What `said` was typed as. Only a lowercase "w" is a mark, and only one: "3ww" is not a number.
#[must_use]
pub fn read_typed(said: Option<&Typed>) -> ReadTyped {
    let typed = match said {
        None => {
            return ReadTyped {
                count: None,
                marked: false,
            };
        }
        Some(Typed::Number(count)) => {
            return ReadTyped {
                count: Some(*count),
                marked: false,
            };
        }
        Some(Typed::Text(typed)) => trim(typed),
    };
    let (digits, marked) = typed
        .strip_suffix('w')
        .map_or((typed, false), |before| (trim(before), true));
    if digits.is_empty() {
        return ReadTyped {
            count: None,
            marked,
        };
    }
    ReadTyped {
        count: Some(if is_a_number_typed(digits) {
            digits.parse().unwrap_or(f64::NAN)
        } else {
            f64::NAN
        }),
        marked,
    }
}

/// Whether a request names any of the four that make an Advantage game, which is what makes it a
/// request for one wherever it is asked: whether the competition is Advantage is the tournament's
/// to say, once it has.
#[must_use]
pub fn names_hoops_or_targets(asked: &ScoresAsked) -> bool {
    [
        &asked.winner_hoops,
        &asked.winner_target,
        &asked.loser_hoops,
        &asked.loser_target,
    ]
    .into_iter()
    .any(Option::is_some)
}

/// Whether `said` was given: there, and not only spaces.
#[must_use]
pub fn given(said: Option<&str>) -> bool {
    said.is_some_and(|said| !trim(said).is_empty())
}

/// The two scores a request is for, the winner's first, in a competition that is Advantage or not
/// as `advantage` says, of a tournament run on `website`: as typed where it is not Advantage, read
/// with the website's marks, and, where it is, the scoring fractions the hoops and targets make,
/// written as a game keeps them so that everything that reads a score reads the percentage.
///
/// # Errors
///
/// The code of the rule broken. A score typed as points in an Advantage competition is refused with
/// `Game.AdvantageScoreTyped`, and hoops and targets in one that is not with
/// `Game.HoopsAndTargetsNotAdvantage`, rather than one being taken for the other, since a scorer
/// who typed one meant the competition to be the kind it is not. Hoops and a target that cannot
/// make a scoring fraction are refused as a scoring fraction refuses them, the winner's first; a
/// winner declared who is ahead with `Game.WinnerMarkedNotLevel`; and a score that does not begin
/// with points with `Score.NoPoints`.
pub fn scores_of_request(
    advantage: bool,
    website: Website,
    asked: &ScoresAsked,
) -> Result<(Score, Score), &'static str> {
    if !advantage {
        if names_hoops_or_targets(asked) {
            return Err("Game.HoopsAndTargetsNotAdvantage");
        }
        let read = |typed: Option<&str>| {
            Score::read(typed.unwrap_or(""), website).map_err(|failure| failure.code().as_str())
        };
        return Ok((
            read(asked.winner_score.as_deref())?,
            read(asked.loser_score.as_deref())?,
        ));
    }
    if given(asked.winner_score.as_deref()) || given(asked.loser_score.as_deref()) {
        return Err("Game.AdvantageScoreTyped");
    }
    // Each is there, once the validator has let it in. A "w" after either of a side's two is that
    // side declared the winner. A loser's is refused by the game, as a loser's score marked is in
    // any other competition.
    let fraction = |hoops: Option<&Typed>, target: Option<&Typed>| {
        let hoops = read_typed(hoops);
        let target = read_typed(target);
        ScoringFraction::new(
            hoops.count.unwrap_or(f64::NAN),
            target.count.unwrap_or(f64::NAN),
            hoops.marked || target.marked,
        )
        .map_err(|failure| failure.code().as_str())
    };
    let winner = fraction(asked.winner_hoops.as_ref(), asked.winner_target.as_ref())?;
    let loser = fraction(asked.loser_hoops.as_ref(), asked.loser_target.as_ref())?;
    // Level is as the published tables have it: the whole percentage each side's scoring fraction
    // is, which is also what decides every game and ranks every block. A game on the same whole
    // percentage is level to the game and is refused without a mark, so comparing the exact
    // fractions here would refuse the mark on it too, and the game could not be kept either way.
    // The mark is for deciding a game the two sides are level in, since it is only there that
    // somebody has to say who won. A winner who is ahead has no need of it, and is refused rather
    // than kept with a mark that says nothing. One who is behind is refused by the game, as ever.
    if winner.won() && winner.percentage() > loser.percentage() {
        return Err("Game.WinnerMarkedNotLevel");
    }
    let kept = |fraction: ScoringFraction| {
        Score::kept(&fraction.to_string(), fraction.won())
            .map_err(|failure| failure.code().as_str())
    };
    Ok((kept(winner)?, kept(loser)?))
}
