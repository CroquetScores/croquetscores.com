//! A country a tournament is played in, or a player plays for: known by its code, and
//! shown by its name and its flag.
//!
//! It is made from its flag rather than from a code, and its code is its flag's name, so
//! there is no code for a country to have that its flag does not.
//!
//! It has at least one region, so that there is always a region to put a tournament in:
//! one given none is its own one region.

use std::collections::HashMap;
use std::fmt;

use super::flag::Flag;
use super::region::{Region, RegionCode, as_region_code};
use crate::text::trim;
use crate::text::unicode::collation::by_name;
use crate::validation::{Code, Field, FieldRule, ValidationError, Validator};

/// The one thing a country is made of besides its flag and its regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountryField {
    /// The name.
    Name,
    /// The regions.
    Regions,
}

impl Field for CountryField {
    fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Regions => "regions",
        }
    }
}

/// Every rule a country can break, besides those of its flag and its regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountryCode {
    /// There is no name.
    NameMissing,
    /// Two regions have one code.
    SameRegionTwice,
}

impl Code for CountryCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::NameMissing => "Country.NameMissing",
            Self::SameRegionTwice => "Country.SameRegionTwice",
        }
    }
}

/// Why a country could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountryError {
    /// The country is wrong.
    Country(ValidationError<CountryCode>),
    /// One of its regions is.
    Region(ValidationError<RegionCode>),
}

impl CountryError {
    /// The code of the rule broken.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Country(refusal) => refusal.code().as_str(),
            Self::Region(refusal) => refusal.code().as_str(),
        }
    }
}

impl fmt::Display for CountryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for CountryError {}

type NameRule = FieldRule<String, CountryField, CountryCode>;

// Nothing is asked of a name but that there is one. The names of countries are not a shape
// rules can be written for.
static NAMES: Validator<String, CountryField, CountryCode> = Validator::new(
    &[NameRule {
        field: CountryField::Name,
        code: CountryCode::NameMissing,
        is_broken_by: |given| given.is_empty(),
    }],
    &[],
);

/// A country a tournament is played in, or a player plays for.
#[derive(Debug, Clone)]
pub struct Country {
    flag: Flag,
    name: String,
    // By the code of each, and the order they are listed in: that of their names.
    regions: Vec<Region>,
    by_code: HashMap<String, usize>,
    // The codes its regions were once known by, each to the region it is part of now, apart
    // from `by_code` so that none of them is ever one of its regions.
    once_given: HashMap<String, usize>,
}

/// Why a code a region was once known by cannot be kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnceGivenRefusal {
    /// It is still one of the country's regions, so there is no saying which it means.
    StillARegion,
    /// The region it is given for is not one of the country's, so it would find nothing.
    ForNoRegion,
    /// It was kept already, so there is no saying which of the two regions it finds.
    GivenTwice,
}

impl Country {
    /// The country whose flag is `flag`, called `name` less any whitespace at either end,
    /// divided into `regions`, or its own one region when none are given.
    ///
    /// # Errors
    ///
    /// The first rule it, or one of its regions, breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: the data for English collation is compiled in.
    pub fn new(flag: &Flag, name: &str, regions: &[(&str, &str)]) -> Result<Self, CountryError> {
        let name = trim(name).to_owned();
        NAMES.ensure_valid(&name).map_err(CountryError::Country)?;
        // A country that is not divided, or whose regions nobody has listed, is coded and
        // named as the country is, so it can be found by its own code.
        let own = [(flag.name(), name.as_str())];
        let given: &[(&str, &str)] = if regions.is_empty() { &own } else { regions };
        let mut made: Vec<Region> = Vec::new();
        for (code, region_name) in given {
            let region = Region::new(code, region_name).map_err(CountryError::Region)?;
            if made.iter().any(|known| known.code() == region.code()) {
                return Err(CountryError::Country(ValidationError::of(
                    CountryCode::SameRegionTwice,
                )));
            }
            made.push(region);
        }
        // In order as a reader looks for a name in a list; as they were given where two
        // are alike, since the sort keeps that order.
        made.sort_by(|one, other| by_name(one.name(), other.name()));
        let by_code = made
            .iter()
            .enumerate()
            .map(|(at, region)| (region.code().to_owned(), at))
            .collect();
        Ok(Self {
            flag: flag.clone(),
            name,
            regions: made,
            by_code,
            once_given: HashMap::new(),
        })
    }

    /// Keeps `code`, a code one of its regions was once known by, as finding the region coded
    /// `now`, which it is part of now. A tournament recorded with it still finds a region, and
    /// it is never one of the regions offered.
    ///
    /// # Errors
    ///
    /// Where `code` is still one of its regions' codes, or was kept already, or `now` is none of
    /// its regions' codes.
    pub fn keep_once_given(&mut self, code: &str, now: &str) -> Result<(), OnceGivenRefusal> {
        let code = as_region_code(code);
        if self.by_code.contains_key(&code) {
            return Err(OnceGivenRefusal::StillARegion);
        }
        // Refused rather than the later taking the place of the earlier, as two regions with one
        // code are, since a mistake in the table would otherwise move every tournament recorded
        // with the code without anything saying so.
        if self.once_given.contains_key(&code) {
            return Err(OnceGivenRefusal::GivenTwice);
        }
        let at = *self
            .by_code
            .get(&as_region_code(now))
            .ok_or(OnceGivenRefusal::ForNoRegion)?;
        self.once_given.insert(code, at);
        Ok(())
    }

    /// Its code, which is its flag's name, and how it is known.
    #[must_use]
    pub fn code(&self) -> &str {
        self.flag.name()
    }

    /// Its flag.
    #[must_use]
    pub fn flag(&self) -> &Flag {
        &self.flag
    }

    /// What a reader calls it, in English.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Every region it is divided into, in order of its name.
    #[must_use]
    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    /// The region whose code is `code`, taken as a region's code is, or the region it is part
    /// of now where it is a code a region was once known by, or nothing when it is neither.
    #[must_use]
    pub fn find_region(&self, code: &str) -> Option<&Region> {
        let code = as_region_code(code);
        self.by_code
            .get(&code)
            .or_else(|| self.once_given.get(&code))
            .map(|at| &self.regions[*at])
    }
}

/// Two countries are the same when their codes are, whatever their names.
impl PartialEq for Country {
    fn eq(&self, other: &Self) -> bool {
        self.code() == other.code()
    }
}

impl Eq for Country {}

impl fmt::Display for Country {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}
