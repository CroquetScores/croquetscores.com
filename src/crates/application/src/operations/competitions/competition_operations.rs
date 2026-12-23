//! What operations on a competition share: the competition found, or begun where nothing has
//! been done to it yet; what the tournament tells it of itself; and the knockouts that take a
//! knockout's losers kept in step with it.

use std::future::Future;
use std::pin::Pin;
use std::str::FromStr;

use croquetscores_domain::accounts::account::{AccountId, AccountState};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::id::IdError;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionPlayerId, CompetitionState, CompetitionType, GameId,
    Side, TestPlayer,
};
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRules, CompetitionShape, Tournament, TournamentError,
    TournamentState,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::itself::tournament_operations::{
    asked_by, refuse_unless_it_may_be_changed, refuse_unless_managed_or_scored_by, tournament_for,
};
use crate::ports::events::event_store::EventStore;

/// The competition `id`, rebuilt from its stream, or one with no players where nothing has been
/// done to it: a competition's stream begins with the first thing done to it, not when the
/// tournament adds it.
///
/// # Errors
///
/// The store's own failure.
///
/// # Panics
///
/// Never in practice: only where `Competition::from_stream` does, and it says why it does not.
pub async fn competition_of<E: EventStore<Event = Event>>(
    competitions: &AggregateRepository<CompetitionState, E>,
    id: &CompetitionId,
) -> Result<Competition, Failure> {
    match competitions.load(id).await? {
        Some(kept) => Ok(Competition::from(kept)),
        None => Ok(Competition::from_stream(id.clone(), &[]).map_err(as_refusal)?),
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
    Ok(told_of_found(tournament, competition_in(tournament, id)?))
}

/// How the tournament says its competition `id` is played and counted, which the competition does
/// not know of itself.
///
/// # Errors
///
/// `Tournament.NoSuchCompetition` where the tournament has no such competition.
pub fn rules_of<'a>(
    tournament: &'a Tournament,
    id: &CompetitionId,
) -> Result<&'a CompetitionRules, Refused> {
    Ok(&competition_in(tournament, id)?.rules)
}

fn competition_in<'a>(
    tournament: &'a Tournament,
    id: &CompetitionId,
) -> Result<&'a CompetitionInTournament, Refused> {
    tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .ok_or_else(|| {
            Refused::new(
                "Tournament.NoSuchCompetition",
                "The tournament has no such competition.",
            )
        })
}

fn told_of_found(tournament: &Tournament, found: &CompetitionInTournament) -> CompetitionType {
    match &found.shape {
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
    }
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
///
/// # Panics
///
/// Never in practice: only where `Competition::clear_loser`, `Competition::enter_loser`,
/// `Competition::losers_of_round` or `competition_of` does, and each says why it does not.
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
            // Kept as the number the event wrote, which adding the knockout checked was a round
            // of the draw, so whole and not negative; `as` is kept rather than a checked
            // conversion so that a kept event is read as it always has been.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a round is kept whole and not negative, and is read as it always was"
            )]
            let round = losers_of.round as usize;
            let losers = source.losers_of_round(round, &source_told);
            let id = found.reference.id();
            let mut taking = competition_of(competitions, id).await?;
            let told = told_of(tournament, id).map_err(|_| Stopped::Refused)?;
            for (place, loser) in (0_i64..).zip(&losers) {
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
/// Adding a losers knockout, restoring one, and adding, correcting, archiving and restoring a game
/// are the changes that call it. A refusal does not fail the change it follows.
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
///
/// # Panics
///
/// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
/// practice: only where `carry_losers_on` or `competition_of` does, and each says why it does not.
pub async fn keep_losers_knockouts_in_step<E: EventStore<Event = Event>>(
    competitions: &AggregateRepository<CompetitionState, E>,
    tournament: &Tournament,
    source_id: &CompetitionId,
    by: &AccountId,
    at: ReadOnlyDate,
    source: Option<&Competition>,
) -> Result<(), Failure> {
    let read;
    let source = if let Some(source) = source {
        source
    } else {
        read = competition_of(competitions, source_id).await?;
        &read
    };
    match carry_losers_on(competitions, tournament, source, source_id, by, at).await {
        Ok(()) | Err(Stopped::Refused) => Ok(()),
        Err(Stopped::Failed(failure)) => Err(failure),
    }
}

/// A competition of a tournament, as an operation on it finds it once the tournament has said the
/// account asking may change it.
#[derive(Debug)]
pub struct ManagedCompetition {
    /// Who asks.
    pub by: Asker,
    /// The tournament, as it is kept.
    pub tournament: Tournament,
    /// The competition's id.
    pub id: CompetitionId,
    /// The competition, rebuilt from its stream, or one with no players where nothing has been
    /// done to it.
    pub competition: Competition,
    /// What the tournament tells the competition of itself.
    pub told: CompetitionType,
    /// How the tournament says the competition is played and counted.
    pub rules: CompetitionRules,
}

/// The competition `competition` of the tournament `tournament`, once the tournament has said
/// `account` may change it, as it says for whatever is done to it. A competition knows nothing of
/// who may change it, so the tournament is asked first.
///
/// # Errors
///
/// In this order: as `asked_by`, `Account.Forgotten` among them; `no_such_tournament` for a
/// tournament there is not, or the id's own code for one written as no id could be; as
/// `refuse_unless_it_may_be_changed`, `Tournament.NotAManager` then `Tournament.Archived`; the id's
/// own code for a competition written as no id could be; `Tournament.NoSuchCompetition`; and
/// `Tournament.CompetitionArchived` for a competition that can only be restored.
///
/// # Panics
///
/// Never in practice: only where `competition_of` does, and it says why it does not.
pub async fn competition_managed_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    competitions: &AggregateRepository<CompetitionState, E>,
    request: CompetitionAskedAbout<'_>,
    no_such_tournament: &'static str,
) -> Result<ManagedCompetition, Failure> {
    let by = asked_by(accounts, request.account).await?;
    let tournament = tournament_for(tournaments, request.tournament, no_such_tournament).await?;
    refuse_unless_it_may_be_changed(&tournament, &by)?;
    competition_in_use(competitions, by, tournament, request.competition).await
}

/// As `competition_managed_by`, for what a scorer of the tournament may do as well as a manager,
/// which is whatever is done to a competition's games, since a scorer enters and keeps its scores.
///
/// # Errors
///
/// As `competition_managed_by`, but for anybody who neither manages nor scores the tournament, who
/// is refused with `Tournament.NotAManagerOrScorer`.
///
/// # Panics
///
/// Never in practice: only where `competition_of` does, and it says why it does not.
pub async fn competition_managed_or_scored_by<E: EventStore<Event = Event>>(
    tournaments: &AggregateRepository<TournamentState, E>,
    accounts: &AggregateRepository<AccountState, E>,
    competitions: &AggregateRepository<CompetitionState, E>,
    request: CompetitionAskedAbout<'_>,
    no_such_tournament: &'static str,
) -> Result<ManagedCompetition, Failure> {
    let by = asked_by(accounts, request.account).await?;
    let tournament = tournament_for(tournaments, request.tournament, no_such_tournament).await?;
    refuse_unless_managed_or_scored_by(&tournament, &by)?;
    if tournament.archived() {
        return Err(as_refusal(TournamentError::Archived).into());
    }
    competition_in_use(competitions, by, tournament, request.competition).await
}

// The competition `written` of `tournament`, once the tournament has said `by` may ask: found, not
// archived, and rebuilt from its stream.
async fn competition_in_use<E: EventStore<Event = Event>>(
    competitions: &AggregateRepository<CompetitionState, E>,
    by: Asker,
    tournament: Tournament,
    written: &str,
) -> Result<ManagedCompetition, Failure> {
    let id = CompetitionId::from_str(written).map_err(|failure| {
        Refused::new(
            failure.code(),
            "The competition asked about is not a competition's id.",
        )
    })?;
    let found = competition_in(&tournament, &id)?;
    if found.reference.archived() {
        return Err(as_refusal(TournamentError::CompetitionArchived).into());
    }
    let told = told_of_found(&tournament, found);
    let rules = found.rules.clone();
    let competition = competition_of(competitions, &id).await?;
    Ok(ManagedCompetition {
        by,
        tournament,
        id,
        competition,
        told,
        rules,
    })
}

/// The game `written`, by its id.
///
/// # Errors
///
/// The id's own code for one written as no game's id could be.
pub fn game_written(written: &str) -> Result<GameId, Refused> {
    GameId::from_str(written)
        .map_err(|failure| Refused::new(failure.code(), "The game asked about is not a game's id."))
}

/// The player of a game `written`: a player entered in the competition, or, in a test, which has no
/// players entered in it, a player of one of its teams by their id in the team. Read as whichever
/// kind it is written as, in any competition, since the competition refuses a player it does not
/// have.
///
/// # Errors
///
/// The id's own code for one written as neither could be.
pub fn game_player_written(written: &str) -> Result<CompetitionPlayerId, Refused> {
    match TeamPlayerId::from_str(written) {
        Ok(player) => Ok(CompetitionPlayerId::from(&player)),
        Err(IdError::WrongKind) => CompetitionPlayerId::from_str(written),
        Err(other) => Err(other),
    }
    .map_err(|failure| {
        Refused::new(
            failure.code(),
            "The player asked about is not a player's id.",
        )
    })
}

/// What a request about one of a tournament's competitions names, each as it was written.
#[derive(Debug, Clone, Copy)]
pub struct CompetitionAskedAbout<'a> {
    /// The account the reader is signed in to.
    pub account: &'a str,
    /// The tournament.
    pub tournament: &'a str,
    /// The competition.
    pub competition: &'a str,
}

/// The tournament player `id` entered in `competition`, the tournament's competition, as the player
/// `entered`, at the order the tournament has them at, or in the place `place` of the
/// competition's order where one is said. Entering one player and entering a list share this, so
/// that a player is refused for the same reasons by either.
///
/// # Errors
///
/// The code of the refusal: `Tournament.NoSuchPlayer` for a player the tournament does not have,
/// `TournamentPlayer.Archived` for one set aside, who is in no competition until they are
/// restored, and what the competition refuses. A refusal rather than a failure, since entering a
/// list says each player's refusal of them by its code and goes on.
///
/// # Panics
///
/// Never in practice: only where `Competition::enter_player` or
/// `Competition::enter_player_in_place` does, and each says why it does not.
#[expect(
    clippy::cast_precision_loss,
    reason = "an order is whole and kept within what an `f64` counts exactly, as the domain checks"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "what the competition is told of the player and of who asked, each named on its own"
)]
pub fn enter_tournament_player(
    tournament: &Tournament,
    competition: &mut Competition,
    entered: &CompetitionPlayerId,
    id: &TournamentPlayerId,
    place: Option<i64>,
    told: &CompetitionType,
    by: &AccountId,
    at: ReadOnlyDate,
) -> Result<(), Refused> {
    let player = tournament
        .players()
        .into_iter()
        .find(|each| each.id() == id)
        .ok_or_else(|| as_refusal(TournamentError::NoSuchPlayer))?;
    player.ensure_movable().map_err(as_refusal)?;
    match place {
        Some(place) => competition.enter_player_in_place(entered, id, place, told, by, at),
        None => competition.enter_player(entered, id, player.order() as f64, told, by, at),
    }
    .map_err(as_refusal)
}
