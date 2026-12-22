//! The world rankings: their lists of events and the countries those name, their own site, and the ids
//! and games of their players as this site keeps them. The players themselves are kept in Postgres, in
//! `postgres::world_ranking_players`.

pub mod countries_of_lists;
pub mod file_countries;
pub mod ids;
pub mod player_games;
pub mod website;
