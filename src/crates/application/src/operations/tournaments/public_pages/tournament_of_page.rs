//! What the pages of a tournament share: the tournament found by the address a reader's browser
//! names, read of the read models, and what every page shows of it above its own section.

use std::str::FromStr;

use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::tournaments::its_competitions::competition_games::{
    CompetitionGames, GamesKept,
};
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::{
    CommentaryChanged, CompetitionOfTournament, ManagerNoteChanged, TournamentCommentaries,
};
use crate::operations::tournaments::public_pages::tournament_pages::{
    CompetitionInUse, CompetitionOfPage, TournamentOfPage, TournamentPages,
};

/// The tournament of `website` found at `address`, now or before, as a reader may follow it, or
/// refused as `no_such_tournament`: where no tournament has been found at the address, where the
/// one found is another website's, since an address is a website's own, and where it is archived,
/// since an archived tournament is not one a reader is sent to.
///
/// # Errors
///
/// `no_such_tournament` as above, the website's own code where `website` is no website's, and the
/// read models' own failure.
pub async fn tournament_of_page(
    addresses: &dyn TournamentAddresses,
    pages: &dyn TournamentPages,
    website: &str,
    address: &str,
    no_such_tournament: &'static str,
) -> Result<TournamentOfPage, Failure> {
    let refused = || -> Failure {
        Box::new(Refused::new(
            no_such_tournament,
            "There is no such tournament.",
        ))
    };
    let found = match addresses.tournament_at(address).await? {
        Some(id) => pages.tournament(id.value()).await?,
        None => None,
    };
    // The website asked from is read only once a tournament is found, so that an address no
    // tournament has is refused as that whatever website asked.
    let tournament = found.ok_or_else(refused)?;
    let asked = Website::from_str(website).map_err(as_refusal)?;
    if Website::from_str(&tournament.website).ok() != Some(asked) || tournament.archived {
        return Err(refused());
    }
    Ok(tournament)
}

/// The codes a page of one kind of competition refuses with, and what the second says.
#[derive(Debug, Clone, Copy)]
pub struct CompetitionRefusals {
    /// For a slug no competition in use of the tournament has.
    pub no_such_competition: &'static str,
    /// For a competition of another kind.
    pub not_of_kind: &'static str,
    /// What the second says.
    pub sentence: &'static str,
}

/// The competition of `tournament` found by `slug`, which must be of `kind`, as its page reads it.
///
/// # Errors
///
/// `refusals.no_such_competition` where the tournament has none in use found by `slug`, since an
/// archived one is not one a reader is sent to; `refusals.not_of_kind` where it is another kind;
/// and the read models' own failure.
pub async fn competition_of_page(
    pages: &dyn TournamentPages,
    tournament: &TournamentOfPage,
    slug: &str,
    kind: &str,
    refusals: CompetitionRefusals,
) -> Result<CompetitionOfPage, Failure> {
    let found = pages
        .competition(&tournament.id, slug)
        .await?
        .ok_or_else(|| {
            Box::new(Refused::new(
                refusals.no_such_competition,
                "The tournament has no such competition.",
            )) as Failure
        })?;
    if found.kind != kind {
        return Err(Box::new(Refused::new(
            refusals.not_of_kind,
            refusals.sentence,
        )));
    }
    Ok(found)
}

/// Each of `in_use` that `tournament` shows its readers, in order, with how it is shown and what is
/// kept of its games, all asked for at once.
///
/// # Errors
///
/// The read models' own failure.
///
/// # Panics
///
/// Never in practice: only where the games of a competition asked for are not answered, and
/// `CompetitionGames::games_kept_of_each` answers every one.
pub async fn games_of_page<'a>(
    tournament: &'a TournamentOfPage,
    in_use: &'a [CompetitionInUse],
    games: &dyn CompetitionGames,
) -> Result<Vec<(&'a CompetitionInUse, &'a CompetitionOfTournament, GamesKept)>, Failure> {
    let shown: Vec<_> = in_use
        .iter()
        .filter_map(|shape| {
            let competition = tournament
                .competitions
                .iter()
                .find(|each| each.id == shape.id)?;
            Some((shape, competition))
        })
        .collect();
    let ids: Vec<&str> = shown.iter().map(|(shape, _)| shape.id.as_str()).collect();
    let mut kept = games.games_kept_of_each(&ids).await?;
    Ok(shown
        .into_iter()
        .map(|(shape, competition)| {
            let kept = kept
                .remove(&shape.id)
                .expect("every competition asked for is answered");
            (shape, competition, kept)
        })
        .collect())
}

/// The format of `tournament`. A tournament whose format was not kept, as one is before the read
/// models are made again, is not guessed at: a page that counts by it would answer wrongly, so it
/// fails.
///
/// # Errors
///
/// A failure naming the tournament where no format was kept, and the format's own code where what
/// was kept is no format.
pub fn format_of_page(tournament: &TournamentOfPage) -> Result<TournamentFormat, Failure> {
    let format = tournament.format.as_deref().ok_or_else(|| {
        format!(
            "The tournament {} has no format kept: the read models are to be made again.",
            tournament.id
        )
    })?;
    Ok(TournamentFormat::from_str(format).map_err(as_refusal)?)
}

/// Where a player's page is found. A player with no slug is an archived one kept before it was
/// said, whom nobody is sent to but who may still be named as an opponent, so they lead to the
/// players' page, where they are not.
#[must_use]
pub fn player_page_of(tournament_address: &str, slug: Option<&str>) -> String {
    slug.map_or_else(
        || format!("{tournament_address}/players"),
        |slug| format!("{tournament_address}/players/{slug}"),
    )
}

/// A tournament as every page of it shows it above its own section: what it is, and what its
/// section bar leads to and marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentHeading {
    /// What it is called.
    pub name: String,
    /// Where it is found now, as "2026/ac/spring-open".
    pub address: String,
    /// Its subtitle, in Markdown, or nothing where it has none.
    pub subtitle: Option<String>,
    /// Each of its notes with when it last changed, the most recently written first, for its
    /// section bar to mark Notes by.
    pub manager_notes: Vec<ManagerNoteChanged>,
    /// Each of its commentaries with when it last changed, for its section bar to mark Commentary
    /// by.
    pub commentaries_changed: Vec<CommentaryChanged>,
    /// Its competitions in use, in the tournament's order.
    pub competitions: Vec<CompetitionOfTournament>,
}

/// What every page of `tournament` shows of it above its own section, its notes and commentaries
/// read of their own read models.
///
/// # Errors
///
/// The read models' own failure, and the tournament's id's own code where what was kept is no id.
pub async fn heading_of(
    tournament: &TournamentOfPage,
    notes: &dyn TournamentManagerNotes,
    commentaries: &dyn TournamentCommentaries,
) -> Result<TournamentHeading, Failure> {
    let id = TournamentId::from_str(&tournament.id).map_err(as_refusal)?;
    Ok(TournamentHeading {
        name: tournament.name.clone(),
        address: tournament.address.clone(),
        subtitle: tournament.subtitle.clone(),
        manager_notes: notes
            .of(&id)
            .await?
            .into_iter()
            .map(|note| ManagerNoteChanged {
                id: note.id,
                changed_at: note.changed_at,
            })
            .collect(),
        commentaries_changed: commentaries.of(&id).await?,
        competitions: tournament.competitions.clone(),
    })
}
