//! The countries there are, one for each name given, each made from its flag, found by
//! code and kept in order of their names.

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use super::country::{Country, CountryError, OnceGivenRefusal};
use super::country_names::COUNTRY_NAMES;
use super::country_regions::{COUNTRY_REGIONS, REGION_CODES_ONCE_GIVEN};
use super::flags::Flags;
use crate::text::trim;
use crate::text::unicode::case::lowercase;
use crate::text::unicode::collation::by_name;
use crate::validation::{Code, ValidationError};

/// Every rule a set of countries can break, besides those of each country.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountriesCode {
    /// A code has no flag.
    NoFlag,
    /// A code is named twice.
    SameCodeTwice,
    /// Regions are given for a code no country has.
    RegionsForNoCountry,
    /// A code a region was once known by is still one of the country's regions.
    FormerCodeStillARegion,
    /// A code a region was once known by is given for a region the country does not have.
    FormerCodeForNoRegion,
    /// A code a region was once known by is given twice for one country.
    FormerCodeGivenTwice,
}

impl Code for CountriesCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NoFlag => "Countries.NoFlag",
            Self::SameCodeTwice => "Countries.SameCodeTwice",
            Self::RegionsForNoCountry => "Countries.RegionsForNoCountry",
            Self::FormerCodeStillARegion => "Countries.FormerCodeStillARegion",
            Self::FormerCodeForNoRegion => "Countries.FormerCodeForNoRegion",
            Self::FormerCodeGivenTwice => "Countries.FormerCodeGivenTwice",
        }
    }
}

/// Why a set of countries could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountriesError {
    /// The set is wrong.
    Countries(ValidationError<CountriesCode>),
    /// One of its countries is.
    Country(CountryError),
}

impl CountriesError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Countries(refusal) => refusal.code().as_str(),
            Self::Country(refusal) => refusal.code(),
        }
    }
}

impl fmt::Display for CountriesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CountriesError {}

/// A region's code and name, as they are given.
pub type RegionGiven<'a> = (&'a str, &'a str);

/// A code a region was once known by, and the code of the region it is part of now.
pub type OnceGiven<'a> = (&'a str, &'a str);

// Taken as a flag's name is, so that regions given for "AU" are Australia's.
fn as_country_code(code: &str) -> String {
    lowercase(trim(code))
}

/// The countries there are.
#[derive(Debug, Clone)]
pub struct Countries {
    by_code: HashMap<String, Country>,
    in_order: Vec<String>,
}

impl Countries {
    /// A country for each of `names`, made from the flag among `flags` its code names,
    /// divided into the regions `regions` gives for that code, and finding them too by the
    /// codes `once_given` gives for that code.
    ///
    /// # Errors
    ///
    /// The first code no flag has, the first code named twice, the first regions or codes
    /// once given for a code no country has, the first code once given that cannot be kept,
    /// or the first name or region that cannot be a country's.
    ///
    /// # Panics
    ///
    /// Never in practice: the data for English collation is compiled in.
    pub fn new(
        flags: &Flags,
        names: &[(&str, &str)],
        regions: &[(&str, &[RegionGiven<'_>])],
        once_given: &[(&str, &[OnceGiven<'_>])],
    ) -> Result<Self, CountriesError> {
        let refuse = |code| CountriesError::Countries(ValidationError::of(code));
        // Regions given for one country more than once are put together, so that two with
        // one code among them are refused as the country refuses them.
        let mut regions_by_code: Vec<(String, Vec<RegionGiven<'_>>)> = Vec::new();
        for (code, given) in regions {
            let key = as_country_code(code);
            match regions_by_code.iter_mut().find(|(known, _)| *known == key) {
                Some((_, together)) => together.extend_from_slice(given),
                None => regions_by_code.push((key, given.to_vec())),
            }
        }
        let mut by_code: HashMap<String, Country> = HashMap::new();
        let mut in_given_order: Vec<String> = Vec::new();
        for (code, name) in names {
            // Every country has a flag, so a code no flag has would be a country nobody
            // could see the flag of.
            let flag = flags
                .find(code)
                .ok_or_else(|| refuse(CountriesCode::NoFlag))?;
            let own = regions_by_code
                .iter()
                .find(|(key, _)| key == flag.name())
                .map_or(&[][..], |(_, together)| together.as_slice());
            let country = Country::new(flag, name, own).map_err(CountriesError::Country)?;
            if by_code.contains_key(country.code()) {
                return Err(refuse(CountriesCode::SameCodeTwice));
            }
            in_given_order.push(country.code().to_owned());
            by_code.insert(country.code().to_owned(), country);
        }
        // Regions for a code no country has would be regions nobody could find.
        if regions_by_code
            .iter()
            .any(|(code, _)| !by_code.contains_key(code))
        {
            return Err(refuse(CountriesCode::RegionsForNoCountry));
        }
        // Kept once every region is, since a code once given finds one of them. One given for a
        // code no country has is refused as regions given for one are, and for the same reason.
        for (code, given) in once_given {
            let country = by_code
                .get_mut(&as_country_code(code))
                .ok_or_else(|| refuse(CountriesCode::RegionsForNoCountry))?;
            for (former, now) in *given {
                country.keep_once_given(former, now).map_err(|why| {
                    refuse(match why {
                        OnceGivenRefusal::StillARegion => CountriesCode::FormerCodeStillARegion,
                        OnceGivenRefusal::ForNoRegion => CountriesCode::FormerCodeForNoRegion,
                        OnceGivenRefusal::GivenTwice => CountriesCode::FormerCodeGivenTwice,
                    })
                })?;
            }
        }
        // In order as a reader looks for a name in a list, so that the Åland Islands come
        // among the countries beginning with A rather than after Zimbabwe, as comparing
        // the names character by character would put them. Where two are alike, in the
        // order they were given.
        in_given_order.sort_by(|one, other| by_name(by_code[one].name(), by_code[other].name()));
        Ok(Self {
            by_code,
            in_order: in_given_order,
        })
    }

    /// The countries there are: one for every flag there is, each divided into the regions
    /// written down for it, and finding them by the codes they were once known by.
    ///
    /// # Panics
    ///
    /// Where the tables of names and regions are not ones that make countries, which is a fault in
    /// them, or where the images are not ones that make flags or the data for English collation is
    /// not compiled in, as [`Flags::there_are`] and [`by_name`] say.
    #[must_use]
    pub fn there_are() -> &'static Self {
        static THERE_ARE: LazyLock<Countries> = LazyLock::new(|| {
            Countries::new(
                Flags::there_are(),
                &COUNTRY_NAMES,
                &COUNTRY_REGIONS,
                &REGION_CODES_ONCE_GIVEN,
            )
            .expect("the countries there are are countries")
        });
        &THERE_ARE
    }

    /// The country whose code is `code`, taken as a flag's name is, or nothing when no
    /// country has that code.
    ///
    /// Trimmed and lowered as a flag's name is, so that "AU" finds Australia.
    #[must_use]
    pub fn find(&self, code: &str) -> Option<&Country> {
        self.by_code.get(&as_country_code(code))
    }

    /// Every country, in order of its name.
    #[must_use]
    pub fn all(&self) -> Vec<&Country> {
        self.in_order
            .iter()
            .filter_map(|code| self.by_code.get(code))
            .collect()
    }
}
