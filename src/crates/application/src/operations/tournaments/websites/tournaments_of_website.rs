//! The tournaments of each website as a read model keeps them, for the questions that ask them
//! across the sites. The application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_filter::{
    Chosen, TournamentFilter,
};
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::{Failure, as_refusal};

/// A tournament, and the mark that says whether anything was kept of it since the mark was last
/// read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentFingerprint {
    /// The tournament's id, as it is written.
    pub id: String,
    /// What the mark is, which means nothing but that it is the same as before or is not.
    pub fingerprint: String,
}

/// A tournament as a row of a list shows it and leads to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentOfWebsite {
    /// The tournament's id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The day it starts, written as the year, the month and the day.
    pub starts: String,
    /// The day it finishes, written the same way.
    pub finishes: String,
    /// The code of the country it is played in.
    pub country: String,
    /// The code of the region of it that it is played in, or nothing where it is in none.
    pub region: Option<String>,
    /// The code of its sport.
    pub sport: String,
    /// Where it is found, as `2026/ac/spring-open`.
    pub address: String,
    /// Whether its organiser ticked national. Never both this and `international`.
    pub national: bool,
    /// Whether its organiser ticked international.
    pub international: bool,
}

/// A tournament, and when anything was last kept of it or of any of its competitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentChanged {
    /// The tournament as a row of a list shows it.
    pub tournament: TournamentOfWebsite,
    /// When anything was last kept of it or of any of its competitions.
    pub changed_at: ReadOnlyDate,
}

/// The tournaments of each website, none of them archived: an archived tournament is not one a
/// reader is sent to.
#[async_trait]
pub trait TournamentsByWebsite: Send + Sync + 'static {
    /// Every tournament of every website, each with its sport, the soonest first and those
    /// starting on the same day by name.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn with_sports(&self) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// Those on `website` the filter lets through with a game in use, in a competition in use,
    /// last changed at `since` or after: the one played most lately first, and those last played
    /// at the same moment by name.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn played_since(
        &self,
        website: Website,
        since: ReadOnlyDate,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// Those on `website` the filter lets through starting from the day `first` to the day
    /// `last`, both written as the year, the month and the day, and both ends with them: the
    /// soonest first, and those starting on the same day by name.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn starting_between(
        &self,
        website: Website,
        first: &str,
        last: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// As `starting_between`, each with when anything was last kept of it or of any of its
    /// competitions, and those starting on the same day with the same name by their ids, so that
    /// a list cut into pages cuts it in the same place each time.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn starting_between_with_change(
        &self,
        website: Website,
        first: &str,
        last: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentChanged>, Failure>;

    /// Those on `website` the filter lets through that are played on some day from `first` to
    /// `last` and started no earlier than `started_from`, every day written as the year, the
    /// month and the day, and every end with them: the soonest started first, and those starting
    /// on the same day by name. Kept apart from `starting_between`, which must go on leaving out
    /// what started before `first`.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn underway_or_starting_between(
        &self,
        website: Website,
        first: &str,
        last: &str,
        started_from: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// Those on `website`, none archived, found at `addresses` now, each written as
    /// `2026/ac/spring-open`, in the order the addresses are given. An address no such tournament
    /// is found at is left out, as is one a tournament has moved on from.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn at_addresses(
        &self,
        website: Website,
        addresses: &[String],
    ) -> Result<Vec<TournamentOfWebsite>, Failure>;

    /// Where each tournament of `website`, none archived, is found now, each written as
    /// `2026/ac/spring-open`, in the order of the addresses. Only the address a tournament has now,
    /// so each tournament is answered once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn addresses_of(&self, website: Website) -> Result<Vec<String>, Failure>;

    /// What the tournaments of `website`, none archived, are called now, each name once, in the
    /// order of the names.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn names_of(&self, website: Website) -> Result<Vec<String>, Failure>;

    /// The years `website` has a tournament starting in, of `sport` where one is given, the newest
    /// first, each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn years_of(&self, website: Website, sport: Option<Sport>) -> Result<Vec<i32>, Failure>;

    /// A mark for each tournament of `website`, none archived, that changes whenever anything is
    /// kept of the tournament or of any of its competitions, and not otherwise.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn fingerprints_of(
        &self,
        website: Website,
    ) -> Result<Vec<TournamentFingerprint>, Failure>;
}

/// What a reader chose to narrow the tournaments by, each by its code, as the request names it.
#[derive(Debug, Clone, Default)]
pub struct FilterChosen {
    /// The country's code.
    pub country: Option<String>,
    /// The code of a region of that country.
    pub region: Option<String>,
    /// The sport's code.
    pub sport: Option<String>,
    /// The first day, written `2026-03-01`, and asked for only with the last.
    pub first_day: Option<String>,
    /// The last day, written the same way.
    pub last_day: Option<String>,
}

/// The filter of what was `chosen` on `website`.
///
/// # Errors
///
/// A country there is not is refused as `no_such_country`, the operation's own code, as creating
/// a tournament refuses one, and anything else the filter cannot be is the filter's to refuse.
///
/// # Panics
///
/// Where the domain's tables of countries are not ones that make countries, which is a fault in
/// them (`Countries::there_are`).
pub fn filter_for(
    website: Website,
    chosen: &FilterChosen,
    no_such_country: &'static str,
) -> Result<TournamentFilter, Failure> {
    let country = match &chosen.country {
        Some(code) => Some(
            Countries::there_are()
                .find(code)
                .ok_or_else(|| -> Failure {
                    Box::new(Refused::new(no_such_country, "There is no such country."))
                })?,
        ),
        None => None,
    };
    TournamentFilter::new(
        website,
        &Chosen {
            country,
            region: chosen.region.as_deref(),
            sport: chosen.sport.as_deref(),
            first_day: chosen.first_day.as_deref(),
            last_day: chosen.last_day.as_deref(),
        },
    )
    .map_err(|broken| as_refusal(broken).into())
}
