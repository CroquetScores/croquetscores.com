//! The players' lists as the world rankings keep them on their own site
//! (`world_rankings/website.feature`): a file for each sport, a line to a player, the player's
//! details separated by commas. Only each player's full name is read, and the number the rankings
//! give them, and where they are from.

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    DuplicateName, ListRefused, ListedPlayer, WorldRankingLists, WorldRankingSport,
};

use crate::world_rankings::countries_of_lists::{country_named_in_list, country_of_letters};

/// Where the world rankings keep each sport's list.
#[must_use]
pub fn world_ranking_address(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => {
            "http://rank.worldcroquet.org/cgs/data_dir/names.dat"
        }
        WorldRankingSport::GolfCroquet => {
            "http://rank.worldcroquet.org/gctest/data_source/players.txt"
        }
    }
}

/// Half a minute: each list is most of a megabyte, and the rankings' site is not quick. The import
/// is waited on by an administrator who asked for it, not by a reader on their way somewhere else.
pub const DEFAULT_WAIT: Duration = Duration::from_secs(30);

// How each sport's lines are laid out: how many details a line has, and which make up the full
// name, counted from nought. Association croquet's first name is its seventh detail; golf
// croquet's is the name the player is known by, its fourth, rather than the name they were given,
// its third. Golf croquet's line also says the country the player is from, its sixth detail, in the
// three letters that sport uses, and not the seventh, which is another country again for some
// players. Association croquet's says it in its fifth, by name.
struct Layout {
    details: usize,
    first_name: usize,
    surname: usize,
    country: usize,
    // Whether a line with none is refused. Golf croquet's players are told apart by their country;
    // association croquet's are only told of it.
    country_required: bool,
}

const fn layout_of(sport: WorldRankingSport) -> Layout {
    match sport {
        WorldRankingSport::AssociationCroquet => Layout {
            details: 25,
            first_name: 6,
            surname: 1,
            country: 4,
            country_required: false,
        },
        WorldRankingSport::GolfCroquet => Layout {
            details: 17,
            first_name: 3,
            surname: 1,
            country: 5,
            country_required: true,
        },
    }
}

// The site's code for the country the rankings write as `written`, which is how the rest of the
// site knows it. A country the site has no code for is kept as the rankings write it, so that the
// player is still told apart by it and a list is not refused for a country the site has yet to
// learn.
fn site_country_of(sport: WorldRankingSport, written: &str) -> String {
    let found = match sport {
        WorldRankingSport::AssociationCroquet => country_named_in_list(written),
        WorldRankingSport::GolfCroquet => country_of_letters(written),
    };
    found.map_or_else(|| written.to_owned(), |country| country.code().to_owned())
}

fn unreachable(sport: WorldRankingSport, what: &str) -> ListRefused {
    ListRefused::new(
        "WorldRankingLists.Unreachable",
        format!("The world rankings' {} list {what}.", sport.name()),
    )
}

fn unreadable(sport: WorldRankingSport, what: &str) -> ListRefused {
    ListRefused::new(
        "WorldRankingLists.Unreadable",
        format!(
            "The world rankings' {} list {what}, so none of it was read.",
            sport.name()
        ),
    )
}

/// The lists, read from the world rankings' own site.
#[derive(Debug)]
pub struct WorldRankingWebsite {
    addresses: HashMap<WorldRankingSport, String>,
    client: reqwest::Client,
}

impl WorldRankingWebsite {
    /// The lists read from `addresses`, one for each sport, waiting `wait` for each.
    ///
    /// # Errors
    ///
    /// The HTTP client's failure to be made.
    pub fn new(
        association_croquet: &str,
        golf_croquet: &str,
        wait: Duration,
    ) -> Result<Self, Failure> {
        Ok(Self {
            addresses: HashMap::from([
                (
                    WorldRankingSport::AssociationCroquet,
                    association_croquet.to_owned(),
                ),
                (WorldRankingSport::GolfCroquet, golf_croquet.to_owned()),
            ]),
            // The time allowed covers reading the body as well as being answered, since a site that
            // answers and then stalls is as unreachable as one that never answers. Said generically:
            // what asks has no business telling an outside site whose site it is.
            client: reqwest::Client::builder()
                .timeout(wait)
                .user_agent("world-ranking-lists")
                .build()?,
        })
    }

    /// The lists read from where the world rankings keep them, waiting as long as `DEFAULT_WAIT`.
    ///
    /// # Errors
    ///
    /// The HTTP client's failure to be made.
    pub fn of_the_world_rankings() -> Result<Self, Failure> {
        Self::new(
            world_ranking_address(WorldRankingSport::AssociationCroquet),
            world_ranking_address(WorldRankingSport::GolfCroquet),
            DEFAULT_WAIT,
        )
    }

    // Both lists are read the same way, a number to a player and a name to a number, so a list
    // that breaks either is refused the same way.
    async fn players_of(&self, sport: WorldRankingSport) -> Result<Vec<ListedPlayer>, Failure> {
        let layout = layout_of(sport);
        let mut players = Vec::new();
        for (index, details) in lines_of(sport, &self.fetched(sport).await?)? {
            let number = details[0];
            let well_formed =
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
            let world_ranking_id = number.parse::<i32>().ok().filter(|_| well_formed);
            let Some(world_ranking_id) = world_ranking_id else {
                return Err(Box::new(unreadable(
                    sport,
                    &format!("could not be read at line {}", index + 1),
                )));
            };
            let written = details[layout.country];
            players.push(ListedPlayer {
                world_ranking_id,
                name: format!("{} {}", details[layout.first_name], details[layout.surname]),
                country: (!written.is_empty()).then(|| site_country_of(sport, written)),
            });
        }
        if players.is_empty() {
            return Err(Box::new(unreadable(sport, "has nobody on it")));
        }
        refuse_what_is_given_twice(sport, &players)?;
        Ok(players)
    }

    // The whole of the list, as it was sent.
    async fn fetched(&self, sport: WorldRankingSport) -> Result<Vec<u8>, Failure> {
        let asked = || unreachable(sport, "could not be asked for, or was not answered in time");
        let address = self
            .addresses
            .get(&sport)
            .expect("an address for each sport");
        let response = self.client.get(address).send().await.map_err(|_| asked())?;
        if !response.status().is_success() {
            return Err(Box::new(unreachable(
                sport,
                &format!("was answered {}", response.status().as_u16()),
            )));
        }
        let body = response.bytes().await.map_err(|_| asked())?;
        Ok(body.to_vec())
    }
}

// Every line that is a player's, with its details, refused where any is not laid out as its
// sport's are.
fn lines_of(sport: WorldRankingSport, body: &[u8]) -> Result<Vec<(usize, Vec<&str>)>, ListRefused> {
    // Refused rather than read with a stand-in for what is not UTF-8, which would keep names
    // spelled wrong.
    let text = std::str::from_utf8(body).map_err(|_| unreadable(sport, "is not UTF-8"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let layout = layout_of(sport);
    let mut lines = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.trim().is_empty() {
            continue;
        }
        let said: Vec<&str> = line.split(',').map(str::trim).collect();
        if said.len() != layout.details
            || said[layout.first_name].is_empty()
            || said[layout.surname].is_empty()
            || (layout.country_required && said[layout.country].is_empty())
        {
            return Err(unreadable(
                sport,
                &format!("could not be read at line {}", index + 1),
            ));
        }
        lines.push((index, said));
    }
    Ok(lines)
}

// Refused whole where a name is two players or a number is two names: the site finds a player by
// either, and could not tell them apart. Names are matched exactly, as the site spells them. A
// golf croquet name is told apart by its country, so the same name in another country is another
// player. An association croquet name is not, whatever country it is from.
fn refuse_what_is_given_twice(
    sport: WorldRankingSport,
    players: &[ListedPlayer],
) -> Result<(), ListRefused> {
    let mut numbers_of: Vec<(String, Vec<i32>)> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut name_of: HashMap<i32, String> = HashMap::new();
    let mut number_given_twice = None;
    for player in players {
        let told = match (&sport, &player.country) {
            (WorldRankingSport::GolfCroquet, Some(country)) => {
                format!("{}\u{0}{country}", player.name)
            }
            _ => player.name.clone(),
        };
        if let Some(&position) = at.get(&told) {
            numbers_of[position].1.push(player.world_ranking_id);
        } else {
            at.insert(told.clone(), numbers_of.len());
            numbers_of.push((told.clone(), vec![player.world_ranking_id]));
        }
        if name_of
            .get(&player.world_ranking_id)
            .is_some_and(|had| *had != told)
        {
            number_given_twice = Some(player.world_ranking_id);
        }
        name_of.insert(player.world_ranking_id, told);
    }
    let duplicates: Vec<DuplicateName> = numbers_of
        .into_iter()
        .filter(|(_, numbers)| numbers.len() > 1)
        .map(|(told, world_ranking_ids)| DuplicateName {
            name: told.split('\u{0}').next().unwrap_or(&told).to_owned(),
            world_ranking_ids,
        })
        .collect();
    if !duplicates.is_empty() {
        let named: Vec<String> = duplicates
            .iter()
            .map(|duplicate| {
                let numbers: Vec<String> = duplicate
                    .world_ranking_ids
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                format!("{} ({})", duplicate.name, numbers.join(", "))
            })
            .collect();
        return Err(ListRefused::duplicate_names(
            format!(
                "The world rankings' {} list gives a full name to more than one player, so none of it was read: {}.",
                sport.name(),
                named.join("; ")
            ),
            duplicates,
        ));
    }
    if let Some(number) = number_given_twice {
        return Err(ListRefused::new(
            "WorldRankingLists.DuplicateNumbers",
            format!(
                "The world rankings' {} list gives the number {number} to more than one name, so none of it was read.",
                sport.name()
            ),
        ));
    }
    Ok(())
}

#[async_trait]
impl WorldRankingLists for WorldRankingWebsite {
    /// Every player on association croquet's list, each world ranking number once.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says;
    /// and the lists have an address for each sport.
    async fn association_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.players_of(WorldRankingSport::AssociationCroquet).await
    }

    /// Every player on golf croquet's list, each with their country, each world ranking number once
    /// and each full name and country once.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says;
    /// and the lists have an address for each sport.
    async fn golf_croquet_players(&self) -> Result<Vec<ListedPlayer>, Failure> {
        self.players_of(WorldRankingSport::GolfCroquet).await
    }
}
