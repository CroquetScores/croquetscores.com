//! The countries the world rankings' lists name, read from the files the lists are kept in
//! (`world_rankings/file_countries.feature`).

use std::collections::{HashMap, HashSet};

use croquetscores_application::ports::world_rankings::world_ranking_countries::{
    UNREADABLE_ROW, WorldRankingCountries,
};
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;

use crate::world_rankings::countries_of_lists::{country_named_in_list, country_of_letters};

const AC_COUNTRIES: &str = "ac-world-ranking-countries.csv";
const GC_EVENTS: &str = "gc-world-ranking-events.csv";

// The fields of each row that is not blank, or the file and line of one with other than `fields`.
fn rows_of<'a>(file: &str, text: &'a str, fields: usize) -> Result<Vec<Vec<&'a str>>, Refused> {
    let mut rows = Vec::new();
    for (index, row) in text.lines().enumerate() {
        if trim(row).is_empty() {
            continue;
        }
        let split: Vec<&str> = row.split(',').collect();
        if split.len() != fields {
            return Err(Refused::new(
                UNREADABLE_ROW,
                format!(
                    "{file} line {}: {} fields, not {fields}.",
                    index + 1,
                    split.len()
                ),
            ));
        }
        rows.push(split);
    }
    Ok(rows)
}

/// The text of the two files the countries are read from.
#[derive(Debug, Clone, Copy)]
pub struct WorldRankingCountryFiles<'a> {
    /// The association croquet list of countries.
    pub ac_countries: &'a str,
    /// The golf croquet list of events.
    pub gc_events: &'a str,
}

/// The countries the lists name.
#[derive(Debug)]
pub struct FileWorldRankingCountries {
    countries: HashMap<WorldRankingSport, HashSet<String>>,
}

impl FileWorldRankingCountries {
    /// The countries the files name.
    ///
    /// The association croquet list lists its countries by name, in the second field; the golf
    /// croquet list gives each event's in its fourth. A country the site does not have is left
    /// out.
    ///
    /// # Errors
    ///
    /// `WorldRankingCountries.UnreadableRow`, by the file and the line of a row that cannot be
    /// read.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
    pub fn parse(files: WorldRankingCountryFiles<'_>) -> Result<Self, Refused> {
        let ac = rows_of(AC_COUNTRIES, files.ac_countries, 5)?
            .iter()
            .filter_map(|fields| country_named_in_list(fields[1]))
            .map(|country| country.code().to_owned())
            .collect();
        let gc = rows_of(GC_EVENTS, files.gc_events, 10)?
            .iter()
            .filter_map(|fields| country_of_letters(fields[3]))
            .map(|country| country.code().to_owned())
            .collect();
        Ok(Self {
            countries: HashMap::from([
                (WorldRankingSport::AssociationCroquet, ac),
                (WorldRankingSport::GolfCroquet, gc),
            ]),
        })
    }
}

impl WorldRankingCountries for FileWorldRankingCountries {
    /// The codes of the site's countries the list of `sport` names.
    ///
    /// # Panics
    ///
    /// Never in practice: the countries are read for both sports, the only two there are.
    fn countries_of(&self, sport: WorldRankingSport) -> HashSet<String> {
        self.countries[&sport].clone()
    }
}
