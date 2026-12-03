//! What operations on a competition share, as they are ported: the competition found, or begun
//! where nothing has been done to it yet; what the tournament tells it of itself; and the
//! knockouts that take a knockout's losers kept in step with it.

use std::future::Future;
use std::pin::Pin;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionPlayerId, CompetitionState, CompetitionType, Side,
    TestPlayer,
};
use croquetscores_domain::tournaments::tournament::{CompetitionShape, Tournament};

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;

/// The competition `id`, rebuilt from its stream, or one with no players where nothing has been
/// done to it: a competition's stream begins with the first thing done to it, not when the
/// tournament adds it.
///
/// # Errors
///
/// The store's own failure.
pub async fn competition_of<E: EventStore<Event = Event>>(
    competitions: &AggregateRepository<CompetitionState, E>,
    id: &CompetitionId,
) -> Result<Competition, Failure> {
    match competitions.load(id).await? {
        Some(kept) => Ok(Competition::from(kept)),
        None => Ok(Competition::from_stream(id.clone(), &[])
            .map_err(|failure| failure.code().to_owned())?),
    }
}

/// What `tournament` tells its competition `id` of itself: what kind of competition it is, with a
/// knockout's draw and whether it takes another's losers. A test is told who plays for which team
/// too, every team's players among them, so that it can say of one who plays for neither of its
/// own that the test does not have them. Archived or not, since an archived competition is still
/// the tournament's and what it tells of itself is still true.
///
/// # Errors
///
/// `Tournament.NoSuchCompetition` where the tournament has no such competition.
pub fn told_of(tournament: &Tournament, id: &CompetitionId) -> Result<CompetitionType, Refused> {
    let found = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .ok_or_else(|| {
            Refused::new(
                "Tournament.NoSuchCompetition",
                "The tournament has no such competition.",
            )
        })?;
    Ok(match &found.shape {
        CompetitionShape::Block {
            best_of, rounds, ..
        } => CompetitionType::Block {
            best_of: best_of.count(),
            rounds: rounds.count(),
        },
        CompetitionShape::Swiss { .. } => CompetitionType::Swiss,
        CompetitionShape::Knockout { draw, losers_of } => CompetitionType::Knockout {
            draw: draw.clone(),
            losers: losers_of.is_some(),
        },
        CompetitionShape::Test {
            first_team,
            second_team,
            best_of,
            expected_matches,
            ..
        } => CompetitionType::Test {
            first_team: first_team.clone(),
            second_team: second_team.clone(),
            best_of: best_of.count(),
            expected_matches: expected_matches.count(),
            players: tournament
                .teams()
                .into_iter()
                .flat_map(|team| {
                    team.players().into_iter().map(|player| TestPlayer {
                        id: CompetitionPlayerId::from(player.id()),
                        team: team.id().clone(),
                        archived: player.archived(),
                    })
                })
                .collect(),
        },
    })
}

// Why carrying losers on stopped: something the competition or the tournament refused, which the
// change it follows is not failed for, or anything else, which it is.
enum Stopped {
    Refused,
    Failed(Failure),
}

impl From<Failure> for Stopped {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

/// Brings each knockout of `tournament` that takes the losers of a round of `source`, the
/// knockout `source_id`, into step with it: whoever has lost a match is in the place of the match
/// they lost, a match with nobody to lose it puts a bye there, and a place whose match is not
/// decided, as when its game is set aside, has nobody. What it changes in one is carried on to
/// those that take the losers of that one's rounds, since a bye put in a place sends a bye on
/// without a game.
///
/// It looks at every match of the round and not only the one just decided, and a place already
/// right is left alone (`Competition::enter_loser`), so asking again does no harm. A place that has
/// been played on is left as it is (`Competition::clear_loser`). An archived knockout is left until
/// it is restored.
fn carry_losers_on<'a, E: EventStore<Event = Event>>(
    competitions: &'a AggregateRepository<CompetitionState, E>,
    tournament: &'a Tournament,
    source: &'a Competition,
    source_id: &'a CompetitionId,
    by: &'a AccountId,
    at: ReadOnlyDate,
) -> Pin<Box<dyn Future<Output = Result<(), Stopped>> + Send + 'a>> {
    // Boxed, since a knockout that takes losers may have its own losers taken in turn, and an
    // async function cannot call itself unboxed.
    Box::pin(async move {
        let source_told = told_of(tournament, source_id).map_err(|_| Stopped::Refused)?;
        for found in tournament.competitions() {
            let CompetitionShape::Knockout {
                losers_of: Some(losers_of),
                ..
            } = &found.shape
            else {
                continue;
            };
            if &losers_of.competition_id != source_id || found.reference.archived() {
                continue;
            }
            let losers = source.losers_of_round(losers_of.round as usize, &source_told);
            let id = found.reference.id();
            let mut taking = competition_of(competitions, id).await?;
            let told = told_of(tournament, id).map_err(|_| Stopped::Refused)?;
            for (place, loser) in losers.iter().enumerate() {
                let place = place as i64;
                match loser {
                    Side::Player(player) => taking.enter_loser(
                        &CompetitionPlayerId::mint(),
                        Some(player.tournament_player()),
                        place,
                        &told,
                        by,
                        at,
                    ),
                    // The match had nobody to lose it, which is a bye.
                    Side::Nobody => {
                        taking.enter_loser(&CompetitionPlayerId::mint(), None, place, &told, by, at)
                    }
                    Side::NotYetKnown => taking.clear_loser(place, &told, by, at),
                }
                .map_err(|_| Stopped::Refused)?;
            }
            // A place already right records nothing, and is not worth a save.
            if !taking.recorded().is_empty() {
                let mut root = AggregateRoot::from(taking);
                competitions.save(&mut root).await?;
                taking = Competition::from(root);
            }
            carry_losers_on(competitions, tournament, &taking, id, by, at).await?;
        }
        Ok(())
    })
}

/// `carry_losers_on` for the knockout `source_id`, as what follows a change that is already kept.
/// Adding a losers knockout is the one such change ported so far. In the TypeScript, adding,
/// correcting, archiving and restoring a game, and restoring a losers knockout, call it too, and
/// they are to call it here once they are ported. A refusal does not fail the change it follows.
/// The change is kept whether the refusal is made or not, and an error told to the reader of a
/// score that was kept would have them enter it again. What was refused is done by the next of
/// those changes in the knockout, which looks at every match again. Anything else, as a database
/// that cannot be reached, is no expected refusal and is let through, so that it is logged and seen
/// rather than leaving a losers knockout stale without a word. `source` is the knockout where the
/// caller has it already, to save reading it again.
///
/// # Errors
///
/// The store's own failure.
pub async fn keep_losers_knockouts_in_step<E: EventStore<Event = Event>>(
    competitions: &AggregateRepository<CompetitionState, E>,
    tournament: &Tournament,
    source_id: &CompetitionId,
    by: &AccountId,
    at: ReadOnlyDate,
    source: Option<&Competition>,
) -> Result<(), Failure> {
    let read;
    let source = match source {
        Some(source) => source,
        None => {
            read = competition_of(competitions, source_id).await?;
            &read
        }
    };
    match carry_losers_on(competitions, tournament, source, source_id, by, at).await {
        Ok(()) | Err(Stopped::Refused) => Ok(()),
        Err(Stopped::Failed(failure)) => Err(failure),
    }
}
