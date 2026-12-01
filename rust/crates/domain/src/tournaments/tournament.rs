//! A tournament: created on a website, and run by its managers.
//!
//! Everything it is, it says was caused by whoever asked for it, since organising a
//! tournament is many people's work. Whoever creates it is its first manager, and only a
//! manager can change it afterwards, so every operation that changes it is told who asks and
//! asks that before anything else. Its scorers enter scores, which nothing records yet, and
//! can do nothing else. Writing commentary is not a change of that kind: any account may
//! (`allow_writing_commentary`).
//!
//! What it is given is refused as each value would be on its own before it gets here; what
//! the tournament refuses is what it asks of them together, and of them against what it
//! already holds.

use std::fmt;

use crate::accounts::account_id::AccountId;
use crate::accounts::asker::Asker;
use crate::common::aggregate_root::{AggregateRoot, State};
use crate::common::read_only_date::ReadOnlyDate;
use crate::common::slug::Slug;
use crate::common::validation::{Code, ValidationError};
use crate::common::website::Website;
use crate::events::{
    Event, ManagerAdded, ManagerRemoved, ScorerAdded, ScorerRemoved, TournamentArchived,
    TournamentCreated, TournamentRestored, TournamentUpdated,
};
use crate::tournaments::free_slugs::slugs_for;
use crate::tournaments::tournament_id::{TournamentId, TournamentKind};
use crate::tournaments::value_objects::countries::Countries;
use crate::tournaments::value_objects::country::Country;
use crate::tournaments::value_objects::region::Region;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::sports::sports_offered;
use crate::tournaments::value_objects::tournament_address::{
    TournamentAddress, TournamentAddressCode,
};
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_formats::formats_offered;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;

/// Why a tournament will not do what it was asked, or is not rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TournamentError {
    /// The tournament is archived, and can only be restored.
    Archived,
    /// The website's site does not offer the sport.
    SportNotOffered,
    /// The website's site does not offer the format.
    FormatNotOffered,
    /// It finishes before it starts.
    FinishesBeforeStarts,
    /// It starts in the year after next, or later.
    StartsAfterNextYear,
    /// It finishes in the year after next, or later.
    FinishesAfterNextYear,
    /// The region is not one of the country's.
    RegionNotInCountry,
    /// It is said to be both national and international.
    NationalAndInternational,
    /// A level test is said to be drawn in a tournament that is not played by teams.
    DrawnTestsWithoutTeams,
    /// Whoever asks may not change the tournament.
    NotAManager,
    /// The account to take off is the last manager.
    LastManager,
    /// The account to make a scorer already manages the tournament.
    AlreadyAManager,
    /// Where it would be found is not an address: the year it starts is not one a
    /// tournament can start in.
    Address(ValidationError<TournamentAddressCode>),
    /// A stream that never creates the tournament is not a tournament's. The old site finds
    /// this out when something asks the tournament what it is, and throws. Not a code of the
    /// old site's.
    NotCreated,
    /// A kept event says something a tournament cannot be made from: a website, a name, a
    /// moment, a format, a sport, a place, an address or an account that is not one. Not a
    /// code of the old site's, which throws a type error.
    Unreadable {
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
}

impl TournamentError {
    /// The code of the refusal, which is the old site's where it has one.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Archived => "Tournament.Archived",
            Self::SportNotOffered => "Tournament.SportNotOffered",
            Self::FormatNotOffered => "Tournament.FormatNotOffered",
            Self::FinishesBeforeStarts => "Tournament.FinishesBeforeStarts",
            Self::StartsAfterNextYear => "Tournament.StartsAfterNextYear",
            Self::FinishesAfterNextYear => "Tournament.FinishesAfterNextYear",
            Self::RegionNotInCountry => "Tournament.RegionNotInCountry",
            Self::NationalAndInternational => "Tournament.NationalAndInternational",
            Self::DrawnTestsWithoutTeams => "Tournament.DrawnTestsWithoutTeams",
            Self::NotAManager => "Tournament.NotAManager",
            Self::LastManager => "Tournament.LastManager",
            Self::AlreadyAManager => "Tournament.AlreadyAManager",
            Self::Address(refusal) => refusal.code().as_str(),
            Self::NotCreated => "Tournament.NotCreated",
            Self::Unreadable { .. } => "Tournament.Unreadable",
        }
    }
}

impl fmt::Display for TournamentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TournamentError {}

/// What creating a tournament says, and updating it says again. Its region, if it has one, is
/// given by its code and found among its country's, so that a region of another country is the
/// tournament's to refuse. National, international and whether a level test is drawn may each
/// be left unsaid, and what a tournament is when they are is its own to decide.
#[derive(Debug, Clone)]
pub struct TournamentDetails<'a> {
    /// What it is called.
    pub name: &'a TournamentName,
    /// When it starts.
    pub starts: ReadOnlyDate,
    /// When it finishes.
    pub finishes: ReadOnlyDate,
    /// How it is played.
    pub format: TournamentFormat,
    /// What it is played at.
    pub sport: Sport,
    /// The country it is played in.
    pub country: &'a Country,
    /// The code of the region of that country it is played in, if any.
    pub region: Option<&'a str>,
    /// What is said beneath its name, if anything.
    pub subtitle: Option<&'a TournamentSubtitle>,
    /// Whether a test level on matches is drawn, where that is said.
    pub level_tests_drawn: Option<bool>,
    /// Whether it is a national event, where that is said.
    pub national: Option<bool>,
    /// Whether it is an international event, where that is said.
    pub international: Option<bool>,
}

// Everything a tournament is apart from who runs it, as the last creating or updating left it.
#[derive(Debug, Clone)]
struct Settled {
    website: Website,
    name: TournamentName,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    format: TournamentFormat,
    sport: Sport,
    country: Country,
    region: Option<Region>,
    subtitle: Option<TournamentSubtitle>,
    // As it was kept, which is nothing for a tournament kept before it was said: the old site
    // then records an update of what has not changed, since it never wrote the field.
    level_tests_drawn: Option<bool>,
    national: bool,
    international: bool,
    address: TournamentAddress,
}

// What a tournament is, as an event writes it, so that two writings are the same when every
// field is, and an update that changes nothing records nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Written {
    name: String,
    starts: String,
    finishes: String,
    format: String,
    sport: String,
    country: String,
    region: Option<String>,
    subtitle: Option<String>,
    level_tests_drawn: Option<bool>,
    national: bool,
    international: bool,
    address: String,
}

impl Settled {
    fn written(&self) -> Written {
        Written {
            name: self.name.to_string(),
            starts: self.starts.to_iso_string(),
            finishes: self.finishes.to_iso_string(),
            format: self.format.name().to_owned(),
            sport: self.sport.code().to_owned(),
            country: self.country.code().to_owned(),
            region: self.region.as_ref().map(|region| region.code().to_owned()),
            subtitle: self
                .subtitle
                .as_ref()
                .map(|subtitle| subtitle.markdown().to_owned()),
            level_tests_drawn: self.level_tests_drawn,
            national: self.national,
            international: self.international,
            address: self.address.to_string(),
        }
    }
}

/// What a tournament is, as what has happened to it leaves it.
#[derive(Debug, Default)]
pub struct TournamentState {
    settled: Option<Settled>,
    // Every address it has been found at, the first first, each once.
    addresses: Vec<TournamentAddress>,
    archived: bool,
    // In the order they were made.
    managers: Vec<AccountId>,
    scorers: Vec<AccountId>,
}

fn unreadable(what: &str, why: impl fmt::Display) -> TournamentError {
    TournamentError::Unreadable {
        reason: format!("{what}: {why}"),
    }
}

fn moment(written: &str) -> Result<ReadOnlyDate, TournamentError> {
    ReadOnlyDate::from_iso_string(written).map_err(|why| unreadable("the moment", why.code()))
}

fn account(written: &str) -> Result<AccountId, TournamentError> {
    AccountId::read(written).map_err(|why| unreadable("the account", why.code()))
}

impl TournamentState {
    // What an event of creating or updating says, made into what a tournament is, all of it
    // read before any of it changes the tournament.
    fn settle_from(&self, website: Website, written: &Written) -> Result<Settled, TournamentError> {
        let country = Countries::there_are()
            .find(&written.country)
            .ok_or_else(|| unreadable("the country", &written.country))?;
        let region = match &written.region {
            None => None,
            Some(code) => Some(
                country
                    .find_region(code)
                    .ok_or_else(|| unreadable("the region", code))?
                    .clone(),
            ),
        };
        let address = TournamentAddress::read(&written.address)
            .map_err(|why| unreadable("the address", why.code()))?;
        Ok(Settled {
            website,
            name: TournamentName::from(&written.name).map_err(|why| unreadable("the name", why))?,
            starts: moment(&written.starts)?,
            finishes: moment(&written.finishes)?,
            format: TournamentFormat::from(&written.format)
                .map_err(|why| unreadable("the format", why))?,
            sport: Sport::from(&written.sport).map_err(|why| unreadable("the sport", why))?,
            country: country.clone(),
            region,
            subtitle: match &written.subtitle {
                None => None,
                Some(text) => {
                    TournamentSubtitle::from(text).map_err(|why| unreadable("the subtitle", why))?
                }
            },
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address,
        })
    }

    fn become_settled(&mut self, settled: Settled) {
        if !self.addresses.contains(&settled.address) {
            self.addresses.push(settled.address.clone());
        }
        self.settled = Some(settled);
    }
}

impl State for TournamentState {
    type Event = Event;
    type Kind = TournamentKind;
    type Error = TournamentError;

    fn apply(&mut self, event: &Event) -> Result<(), TournamentError> {
        // Read all of what an event says before any of it changes the tournament, so that an
        // event that cannot be applied leaves it as it was.
        match event {
            Event::TournamentCreated(created) => {
                let website = Website::from(&created.website)
                    .map_err(|why| unreadable("the website", why.code()))?;
                let settled = self.settle_from(website, &written_by(created))?;
                moment(&created.occurred_at)?;
                // Whoever created it is its first manager, and says so by having caused its
                // creation.
                let creator = account(&created.created_by)?;
                self.become_settled(settled);
                add_once(&mut self.managers, creator);
            }
            Event::TournamentUpdated(updated) => {
                let website = self
                    .settled
                    .as_ref()
                    .ok_or(TournamentError::NotCreated)?
                    .website;
                let settled = self.settle_from(website, &written_by_update(updated))?;
                moment(&updated.occurred_at)?;
                self.become_settled(settled);
            }
            Event::TournamentArchived(archived) => {
                moment(&archived.occurred_at)?;
                self.archived = true;
            }
            Event::TournamentRestored(restored) => {
                moment(&restored.occurred_at)?;
                self.archived = false;
            }
            Event::ManagerAdded(added) => {
                let manager = account(&added.account)?;
                moment(&added.occurred_at)?;
                self.scorers.retain(|scorer| *scorer != manager);
                add_once(&mut self.managers, manager);
            }
            Event::ManagerRemoved(removed) => {
                moment(&removed.occurred_at)?;
                // Named by the words the event has it in, and an account that is not one is
                // taken off nothing, as on the old site.
                self.managers
                    .retain(|manager| manager.value() != removed.account);
            }
            Event::ScorerAdded(added) => {
                let scorer = account(&added.account)?;
                moment(&added.occurred_at)?;
                add_once(&mut self.scorers, scorer);
            }
            Event::ScorerRemoved(removed) => {
                moment(&removed.occurred_at)?;
                self.scorers
                    .retain(|scorer| scorer.value() != removed.account);
            }
            // What a tournament holds, and what is done to it, comes with the players, the
            // competitions and the teams; the old site passes over any other kind of event
            // without a word.
            _ => {}
        }
        Ok(())
    }
}

fn add_once(accounts: &mut Vec<AccountId>, account: AccountId) {
    if !accounts.contains(&account) {
        accounts.push(account);
    }
}

fn written_by(created: &TournamentCreated) -> Written {
    Written {
        name: created.name.clone(),
        starts: created.starts.clone(),
        finishes: created.finishes.clone(),
        format: created.format.clone(),
        sport: created.sport.clone(),
        country: created.country.clone(),
        region: created.region.clone(),
        subtitle: created.subtitle.clone(),
        level_tests_drawn: created.level_tests_drawn,
        national: created.national,
        international: created.international,
        address: created.address.clone(),
    }
}

fn written_by_update(updated: &TournamentUpdated) -> Written {
    Written {
        name: updated.name.clone(),
        starts: updated.starts.clone(),
        finishes: updated.finishes.clone(),
        format: updated.format.clone(),
        sport: updated.sport.clone(),
        country: updated.country.clone(),
        region: updated.region.clone(),
        subtitle: updated.subtitle.clone(),
        level_tests_drawn: updated.level_tests_drawn,
        national: updated.national,
        international: updated.international,
        address: updated.address.clone(),
    }
}

// Whether a test level on matches is drawn: as it is said, or where nothing is said, as the
// format has always had it. Only a tournament played by teams has tests to draw.
fn level_tests_drawn_for(
    format: TournamentFormat,
    said: Option<bool>,
) -> Result<bool, TournamentError> {
    if said == Some(true) && !format.is_team_format() {
        return Err(TournamentError::DrawnTestsWithoutTeams);
    }
    Ok(said.unwrap_or_else(|| format.draws_level_tests()))
}

// The moment the year begins, in milliseconds since the start of 1970. The old site's
// `Date.UTC(year, 0, 1)` reads a year from 0 to 99 as one of the twentieth century, which is
// not reproduced: the year it is asked of is the year of a clock, and no clock says one.
fn start_of_year(year: i64) -> i64 {
    // Days from the civil calendar's own count, the first of January being the first day of a
    // year in which March is the first month, shifted back.
    let shifted = year - 1;
    let era = shifted.div_euclid(400);
    let year_of_era = shifted.rem_euclid(400);
    let day_of_year = 306;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    (era * 146_097 + day_of_era - 719_468) * 86_400_000
}

// What `details` make of a tournament on `website`, asked for at `at`, refused on the first
// thing asked of them together that they do not hold to, and found where `address_in` says for
// the year and the sport it is in. One `brought_over` from the old sites keeps the finish they
// gave it.
fn settle(
    website: Website,
    details: &TournamentDetails<'_>,
    at: ReadOnlyDate,
    brought_over: bool,
    address_in: impl FnOnce(i64, Sport) -> Result<TournamentAddress, TournamentError>,
) -> Result<Settled, TournamentError> {
    let TournamentDetails {
        starts,
        finishes,
        format,
        sport,
        country,
        ..
    } = *details;
    if !sports_offered(website.site()).contains(&sport) {
        return Err(TournamentError::SportNotOffered);
    }
    if !formats_offered(website.site()).contains(&format) {
        return Err(TournamentError::FormatNotOffered);
    }
    if finishes.to_millis() < starts.to_millis() {
        return Err(TournamentError::FinishesBeforeStarts);
    }
    // Counted in UTC, as the year of the tournament's address is, so that the year a
    // tournament may be found at is the year it may start in.
    let year_after_next = start_of_year(at.utc_year() + 2);
    if starts.to_millis() >= year_after_next {
        return Err(TournamentError::StartsAfterNextYear);
    }
    // Asked after its start, so that one wholly too far ahead is refused for its start, where
    // the year was most likely typed wrongly.
    if !brought_over && finishes.to_millis() >= year_after_next {
        return Err(TournamentError::FinishesAfterNextYear);
    }
    let region = match details.region {
        None => None,
        Some(code) => Some(
            country
                .find_region(code)
                .ok_or(TournamentError::RegionNotInCountry)?
                .clone(),
        ),
    };
    let national = details.national.unwrap_or(false);
    let international = details.international.unwrap_or(false);
    if national && international {
        return Err(TournamentError::NationalAndInternational);
    }
    let level_tests_drawn = level_tests_drawn_for(format, details.level_tests_drawn)?;
    Ok(Settled {
        website,
        name: details.name.clone(),
        starts,
        finishes,
        format,
        sport,
        country: country.clone(),
        region,
        subtitle: details.subtitle.cloned(),
        level_tests_drawn: Some(level_tests_drawn),
        national,
        international,
        address: address_in(TournamentAddress::year_of(starts), sport)?,
    })
}

// The address of a tournament named `name` starting in `year` and played at `sport`: the one it
// is found at already where that is of the same year and sport, or else the first of the slugs
// its name makes that `taken` does not say is somebody else's.
fn address_for(
    id: &TournamentId,
    current: Option<&TournamentAddress>,
    name: &TournamentName,
    year: i64,
    sport: Sport,
    taken: &dyn Fn(&TournamentAddress) -> bool,
) -> Result<TournamentAddress, TournamentError> {
    #[allow(clippy::cast_precision_loss)]
    let year = year as f64;
    if let Some(current) = current
        && f64::from(current.year()) == year
        && current.sport() == sport
    {
        return Ok(current.clone());
    }
    let slug = Slug::from_name(name.as_str()).expect("a name is one a slug can be made of");
    let mut last = None;
    for candidate in slugs_for(&slug, id) {
        let address =
            TournamentAddress::from(year, sport, candidate).map_err(TournamentError::Address)?;
        if !taken(&address) {
            return Ok(address);
        }
        last = Some(address);
    }
    // The last slug has the tournament id's own characters, which nobody else can have, so it
    // is the tournament's whatever `taken` says of it.
    Ok(last.expect("the slugs a thing may be found at end with its own characters"))
}

fn creation(settled: &Settled, by: &Asker, at: ReadOnlyDate) -> TournamentCreated {
    let written = settled.written();
    TournamentCreated {
        created_by: by.account().to_string(),
        occurred_at: at.to_iso_string(),
        website: settled.website.host().to_owned(),
        name: written.name,
        starts: written.starts,
        finishes: written.finishes,
        format: written.format,
        sport: written.sport,
        country: written.country,
        region: written.region,
        subtitle: written.subtitle,
        level_tests_drawn: written.level_tests_drawn,
        national: written.national,
        international: written.international,
        address: written.address,
    }
}

/// A tournament.
pub type Tournament = AggregateRoot<TournamentState>;

impl Tournament {
    /// A new tournament `id` on `website`, as `details` say, found at the first address of its
    /// year, its sport and its name that `taken` does not say is somebody else's. Whether an
    /// address is taken is not the tournament's to know, since it does not know what other
    /// tournaments there are.
    ///
    /// # Errors
    ///
    /// The first thing asked of `details` together that they do not hold to.
    ///
    /// # Panics
    ///
    /// Never in practice: a name is one a slug can be made of, and what is recorded is what a
    /// tournament can apply.
    pub fn create(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        let settled = settle(website, details, at, false, |year, sport| {
            address_for(&id, None, details.name, year, sport, taken)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// A tournament brought over from the old sites, as `create` would make it but found at the
    /// year it starts, its sport and `slug`, the slug the old site gave it, so that links to it
    /// still find it. Nothing is asked of whether the address is taken: the old sites never
    /// gave one twice, and the site has no tournament of its own when they are brought over.
    ///
    /// # Errors
    ///
    /// As `create`, but for how far ahead it finishes.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn bring_over(
        id: TournamentId,
        website: Website,
        details: &TournamentDetails<'_>,
        slug: &Slug,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<Self, TournamentError> {
        #[allow(clippy::cast_precision_loss)]
        let settled = settle(website, details, at, true, |year, sport| {
            TournamentAddress::from(year as f64, sport, slug.clone())
                .map_err(TournamentError::Address)
        })?;
        let mut tournament = Self::new(id, TournamentState::default());
        tournament.record(Event::TournamentCreated(creation(&settled, by, at)));
        Ok(tournament)
    }

    /// The tournament `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Tournament.Unreadable` where an event says something a tournament cannot be made from,
    /// and `Tournament.NotCreated` where the stream never creates it. A stream like either is
    /// refused whole, and not made into half of a tournament. Where it creates it after something
    /// else, or creates it twice, it is read as the old site reads it, each event as it comes.
    pub fn from_stream(id: TournamentId, events: &[Event]) -> Result<Self, TournamentError> {
        let tournament = Self::rebuilt_from(id, TournamentState::default(), events)?;
        if tournament.state().settled.is_none() {
            return Err(TournamentError::NotCreated);
        }
        Ok(tournament)
    }

    // Every tournament's stream begins by creating it, which `create`, `bring_over` and
    // `from_stream` see to, so what it was created with is always there.
    const CREATED: &'static str = "a tournament's stream begins by creating it";

    fn now(&self) -> &Settled {
        self.state().settled.as_ref().expect(Self::CREATED)
    }

    /// The website it is run on.
    ///
    /// # Panics
    ///
    /// Never: a tournament is made by creating it, or rebuilt from a stream that did.
    #[must_use]
    pub fn website(&self) -> Website {
        self.now().website
    }

    /// What it is called.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn name(&self) -> &TournamentName {
        &self.now().name
    }

    /// When it starts.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn starts(&self) -> ReadOnlyDate {
        self.now().starts
    }

    /// When it finishes.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn finishes(&self) -> ReadOnlyDate {
        self.now().finishes
    }

    /// How it is played.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn format(&self) -> TournamentFormat {
        self.now().format
    }

    /// What it is played at.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn sport(&self) -> Sport {
        self.now().sport
    }

    /// The country it is played in.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn country(&self) -> &Country {
        &self.now().country
    }

    /// The region of its country it is played in, or nothing when it is in none.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn region(&self) -> Option<&Region> {
        self.now().region.as_ref()
    }

    /// What is said beneath its name, if anything.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn subtitle(&self) -> Option<&TournamentSubtitle> {
        self.now().subtitle.as_ref()
    }

    /// Whether a test level on matches is drawn, rather than decided by net games and then net
    /// hoops. Only a tournament played by teams draws one.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn level_tests_drawn(&self) -> bool {
        self.now().level_tests_drawn.unwrap_or(false)
    }

    /// Whether it is a national event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn national(&self) -> bool {
        self.now().national
    }

    /// Whether it is an international event.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn international(&self) -> bool {
        self.now().international
    }

    /// Where it is found now.
    ///
    /// # Panics
    ///
    /// Never: see `website`.
    #[must_use]
    pub fn address(&self) -> &TournamentAddress {
        &self.now().address
    }

    /// Every address it has been found at, the first first, so that an old link can be sent on
    /// to where it is now.
    #[must_use]
    pub fn addresses(&self) -> &[TournamentAddress] {
        &self.state().addresses
    }

    /// Whether it is set aside.
    #[must_use]
    pub fn archived(&self) -> bool {
        self.state().archived
    }

    /// Its managers, in the order they were made, the one who created it first.
    #[must_use]
    pub fn managers(&self) -> &[AccountId] {
        &self.state().managers
    }

    /// Its scorers, in the order they were made.
    #[must_use]
    pub fn scorers(&self) -> &[AccountId] {
        &self.state().scorers
    }

    /// Whether `account` is one of its managers.
    #[must_use]
    pub fn manages(&self, account: &AccountId) -> bool {
        self.state().managers.contains(account)
    }

    /// Whether `account` is one of its scorers.
    #[must_use]
    pub fn scores(&self, account: &AccountId) -> bool {
        self.state().scorers.contains(account)
    }

    /// Whether `by` may do what a manager may: one of its managers, or an account asking as an
    /// administrator, which may do it to every tournament. Kept apart from `manages`, which
    /// says who the managers are: an administrator let through is not one, so is never counted
    /// among them, nor as the manager a tournament must keep.
    #[must_use]
    pub fn may_manage(&self, by: &Asker) -> bool {
        self.manages(by.account()) || by.is_administrator()
    }

    /// That `account` is a manager of the tournament. A scorer made one is no longer a scorer,
    /// since a manager can do everything a scorer can. Making a manager of a manager records
    /// nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    pub fn add_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Ok(());
        }
        self.record(Event::ManagerAdded(ManagerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer manages the tournament. A tournament always has a manager,
    /// since nobody else can change it, so the last is refused. Taking off an account that does
    /// not manage records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.LastManager` for the last.
    pub fn remove_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.manages(account) {
            return Ok(());
        }
        if self.managers().len() == 1 {
            return Err(TournamentError::LastManager);
        }
        self.record(Event::ManagerRemoved(ManagerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` is a scorer of the tournament. A manager is refused: they can already do
    /// everything a scorer can, and one who wants to do less is taken off the managers first.
    /// Making a scorer of a scorer records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.AlreadyAManager` for a manager.
    pub fn add_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Err(TournamentError::AlreadyAManager);
        }
        if self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerAdded(ScorerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer scores the tournament. Taking off an account that does not
    /// score records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`.
    pub fn remove_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerRemoved(ScorerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That the tournament is now as `details` say. It keeps its address unless the year it
    /// starts or its sport changes, and is then found at the first address of the new year or
    /// sport that `taken` does not say is somebody else's, which is to say the tournament's own
    /// earlier addresses are not somebody else's: whatever answers `taken` does not count them,
    /// as the old site's does not. An update that changes nothing records nothing.
    ///
    /// Once the tournament holds players, competitions or teams, an update that changes whether
    /// it is played by teams is refused (`Tournament.PlayedByTeamsFixed`); that comes with them.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, `Tournament.Archived` once it is
    /// archived, and the first thing asked of `details` together that they do not hold to.
    pub fn update(
        &mut self,
        details: &TournamentDetails<'_>,
        taken: &dyn Fn(&TournamentAddress) -> bool,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        let current = self.now();
        let settled = settle(current.website, details, at, false, |year, sport| {
            address_for(
                self.id(),
                Some(&current.address),
                details.name,
                year,
                sport,
                taken,
            )
        })?;
        let written = settled.written();
        if written == current.written() {
            return Ok(());
        }
        self.record(Event::TournamentUpdated(TournamentUpdated {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            name: written.name,
            starts: written.starts,
            finishes: written.finishes,
            format: written.format,
            sport: written.sport,
            country: written.country,
            region: written.region,
            subtitle: written.subtitle,
            level_tests_drawn: written.level_tests_drawn,
            national: written.national,
            international: written.international,
            address: written.address,
        }));
        Ok(())
    }

    /// That the tournament is set aside. Archiving it again records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    pub fn archive(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentArchived(TournamentArchived {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// That the tournament is as it was before it was archived. Restoring one that is not
    /// archived records nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it.
    pub fn restore(&mut self, by: &Asker, at: ReadOnlyDate) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        if !self.archived() {
            return Ok(());
        }
        self.record(Event::TournamentRestored(TournamentRestored {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// Refused unless `by` may write its notes: add one, edit one or delete one. Only its
    /// managers may, and not once it is archived. It records nothing, since a note is kept in a
    /// stream of its own, so that a long one is not read on every page of the tournament;
    /// whatever writes a note asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    pub fn allow_writing_manager_notes(&self, by: &Asker) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()
    }

    /// Refused unless commentary may be written on it: a commentary started, its title changed,
    /// or a comment added, edited or deleted. Any account may, since commentary is anybody's to
    /// write and not a change only a manager may make, but not once it is archived. It records
    /// nothing, since a commentary is kept in a stream of its own; whatever writes commentary
    /// asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.Archived` once it is archived.
    pub fn allow_writing_commentary(&self) -> Result<(), TournamentError> {
        self.refuse_once_archived()
    }

    // Asked before anything else, so that somebody who may not ask is told no more than that,
    // whatever they asked for.
    fn refuse_unless_manager(&self, by: &Asker) -> Result<(), TournamentError> {
        if self.may_manage(by) {
            Ok(())
        } else {
            Err(TournamentError::NotAManager)
        }
    }

    fn refuse_once_archived(&self) -> Result<(), TournamentError> {
        if self.archived() {
            Err(TournamentError::Archived)
        } else {
            Ok(())
        }
    }
}
