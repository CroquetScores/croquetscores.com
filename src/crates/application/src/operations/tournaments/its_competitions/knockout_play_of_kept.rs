//! A knockout's play worked out of what the read models keep of it, as the competition works it
//! out of its events: the same domain objects, made from rows, run through the same
//! `knockout_play`, so that a knockout's page and the competition cannot say two different things
//! about who played whom in which round.

use std::str::FromStr;

use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForward;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{
    CompetitionPlayer, CompetitionPlayerId, Game, GameId, Match, knockout_play,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;

use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::competition_games::{GameKept, GamesKept};

// A game as the domain keeps it, which is what a knockout's play is worked out of. Only who played
// it matters there, so the scores are not the game's: a score the parser cannot read would fail a
// page that has no use for it.
fn game_of(kept: &GameKept) -> Result<Game, Failure> {
    let score = |points: &str| Score::kept(points, false).map_err(as_refusal);
    Ok(Game::kept(
        GameId::from_str(&kept.id).map_err(as_refusal)?,
        CompetitionPlayerId::from_str(&kept.winner).map_err(as_refusal)?,
        CompetitionPlayerId::from_str(&kept.loser).map_err(as_refusal)?,
        (score("1")?, score("0")?),
    ))
}

/// The players of a knockout in the competition's order, byes among them, as the draw's places
/// are filled from them.
///
/// # Errors
///
/// An id kept that is no id.
///
/// # Panics
///
/// Never in practice: only where `CompetitionPlayerId::bye` or `TournamentPlayerId::bye` does, and
/// each says why it does not.
pub fn players_of_kept(kept: &GamesKept) -> Result<Vec<CompetitionPlayer>, Failure> {
    let mut players = Vec::with_capacity(kept.entries.len() + kept.byes.len());
    for entry in &kept.entries {
        players.push(CompetitionPlayer::kept(
            CompetitionPlayerId::from_str(&entry.id).map_err(as_refusal)?,
            TournamentPlayerId::from_str(&entry.tournament_player_id).map_err(as_refusal)?,
            entry.order,
            entry.withdrawn,
            CarryForward::default(),
        ));
    }
    for order in &kept.byes {
        players.push(CompetitionPlayer::kept(
            CompetitionPlayerId::bye(),
            TournamentPlayerId::bye(),
            *order,
            false,
            CarryForward::default(),
        ));
    }
    players.sort_by_key(CompetitionPlayer::order);
    Ok(players)
}

/// Every match of a knockout, first round first, played out by the games that count; none where
/// it has no draw kept, as a competition that is not a knockout has not.
///
/// # Errors
///
/// An id or a draw kept that is no id or no draw.
///
/// # Panics
///
/// Never in practice: only where `CompetitionPlayerId::bye`, `TournamentPlayerId::bye` or
/// `knockout_play` does, and each says why it does not.
pub fn matches_of_kept(kept: &GamesKept) -> Result<Vec<Match>, Failure> {
    let Some(draw) = &kept.draw else {
        return Ok(Vec::new());
    };
    let players = players_of_kept(kept)?;
    // A player who withdraws from a knockout keeps their place in the draw, so the order they
    // withdrew in is kept apart from it, and it decides a match both sides of which have withdrawn.
    let mut withdrawals = Vec::with_capacity(kept.withdrawals.len());
    for id in &kept.withdrawals {
        withdrawals.push(CompetitionPlayerId::from_str(id).map_err(as_refusal)?);
    }
    let mut counting = Vec::new();
    for game in kept
        .games
        .iter()
        .filter(|game| !game.archived && !game.withdrawn)
    {
        counting.push(game_of(game)?);
    }
    let rounds: Vec<f64> = draw.rounds.iter().map(|games| f64::from(*games)).collect();
    let shape = KnockoutDraw::new(f64::from(draw.places), &rounds).map_err(as_refusal)?;
    Ok(knockout_play(
        &shape,
        &players,
        &withdrawals,
        &counting,
        draw.placed_by_order,
    ))
}
