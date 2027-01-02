//! The read models: what the events say, kept in step with every append in tables of their own, so that a
//! query reads a table and not the events, and made again from every event by `rebuild`.

pub mod account_names;
pub mod accounts_by_api_key;
pub mod accounts_by_email_address;
pub mod accounts_by_google_account;
pub mod accounts_by_role;
pub mod archived_tournaments;
pub mod commentaries_by_tournament;
pub mod competition_games;
pub mod competition_standings;
pub mod confirmed_accounts;
pub mod manager_notes_by_tournament;
mod people_by_website;
pub mod rebuild;
pub mod search_by_website;
pub mod tournament_contents;
pub mod tournament_pages;
pub mod tournament_rankings;
pub mod tournament_year_changes;
pub mod tournaments;
pub mod tournaments_by_account;
pub mod tournaments_by_address;
pub mod tournaments_by_website;
pub mod tournaments_tied_to;
