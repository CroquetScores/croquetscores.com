//! What a tournament is, as `tournament/state.rs` applies what has happened to it: the events of
//! the tournament itself, created, updated, archived and restored, and what it is settled to be
//! and written as when it is created or updated.

use std::str::FromStr;

use super::super::details::TournamentDetails;
use super::super::error::TournamentError;
use super::super::id::TournamentId;
use crate::accounts::account::AccountId;
use crate::accounts::asker::Asker;
use crate::events::{Event, TournamentCreated, TournamentUpdated};
use crate::read_only_date::ReadOnlyDate;
use crate::text::Slug;
use crate::tournaments::free_slugs::slugs_for;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::sports::sports_offered;
use crate::tournaments::value_objects::tournament_address::TournamentAddress;
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_formats::formats_offered;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::website::Website;

use super::{Settled, TournamentState, Written, account, moment, unreadable};

pub(in crate::tournaments::tournament) fn add_once(
    accounts: &mut Vec<AccountId>,
    account: AccountId,
) {
    if !accounts.contains(&account) {
        accounts.push(account);
    }
}

pub(in crate::tournaments::tournament) fn written_by(created: &TournamentCreated) -> Written {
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

pub(in crate::tournaments::tournament) fn written_by_update(
    updated: &TournamentUpdated,
) -> Written {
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
pub(in crate::tournaments::tournament) fn level_tests_drawn_for(
    format: TournamentFormat,
    said: Option<bool>,
) -> Result<bool, TournamentError> {
    if said == Some(true) && !format.is_team_format() {
        return Err(TournamentError::DrawnTestsWithoutTeams);
    }
    Ok(said.unwrap_or_else(|| format.draws_level_tests()))
}

// The moment the year begins, in milliseconds since the start of 1970. JavaScript's
// `Date.UTC(year, 0, 1)` reads a year from 0 to 99 as one of the twentieth century, which is
// not reproduced: the year it is asked of is the year of a clock, and no clock says one.
pub(in crate::tournaments::tournament) fn start_of_year(year: i64) -> i64 {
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
// the year and the sport it is in. One `brought_over` by the import keeps the finish it was
// given.
pub(in crate::tournaments::tournament) fn settle(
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
pub(in crate::tournaments::tournament) fn address_for(
    id: &TournamentId,
    current: Option<&TournamentAddress>,
    name: &TournamentName,
    year: i64,
    sport: Sport,
    taken: &dyn Fn(&TournamentAddress) -> bool,
) -> Result<TournamentAddress, TournamentError> {
    if let Some(current) = current
        && i64::from(current.year()) == year
        && current.sport() == sport
    {
        return Ok(current.clone());
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a year is far below 2^53, so it is held exactly"
    )]
    let year = year as f64;
    let slug = Slug::from_name(name.as_str()).expect("a name is one a slug can be made of");
    let mut last = None;
    for candidate in slugs_for(&slug, id) {
        let address =
            TournamentAddress::new(year, sport, candidate).map_err(TournamentError::Address)?;
        if !taken(&address) {
            return Ok(address);
        }
        last = Some(address);
    }
    // The last slug has the tournament id's own characters, which nobody else can have, so it
    // is the tournament's whatever `taken` says of it.
    Ok(last.expect("the slugs a thing may be found at end with its own characters"))
}

pub(in crate::tournaments::tournament) fn creation(
    settled: &Settled,
    by: &Asker,
    at: ReadOnlyDate,
) -> TournamentCreated {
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

impl TournamentState {
    pub(super) fn apply_to_the_tournament(&mut self, event: &Event) -> Result<(), TournamentError> {
        match event {
            Event::TournamentCreated(created) => {
                let website = Website::from_str(&created.website)
                    .map_err(|why| unreadable("the website", why.code()))?;
                let settled = Self::settle_from(website, &written_by(created))?;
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
                let settled = Self::settle_from(website, &written_by_update(updated))?;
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
                // taken off nothing.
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
            _ => {}
        }
        Ok(())
    }
}
