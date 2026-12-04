//! What the application asks for and the world supplies: where events are kept, and the unit of
//! work they are kept inside. Nothing here is named by the domain or the application, which only
//! name what they ask for.

pub mod account_event_sealing;
pub mod account_keys;
pub mod accounts_by_api_key;
pub mod accounts_by_email_address;
pub mod accounts_by_google_account;
pub mod accounts_by_role;
pub mod argon2_password_hasher;
pub mod argon2id;
pub mod commentaries_by_tournament;
pub mod competition_games;
pub mod countries_of_lists;
pub mod crypto_api_keys;
pub mod event_registry;
pub mod file_email_sender;
pub mod file_world_ranking_countries;
pub mod google_open_id_connect;
pub mod have_i_been_pwned_passwords;
pub mod imported_password_hasher;
pub mod keyed_email_address_hasher;
pub mod manager_notes_by_tournament;
pub mod old_site_password_hasher;
mod outside_answer;
pub mod pool;
pub mod postgres_email_queue;
pub mod postgres_emails_written;
pub mod postgres_event_store;
pub mod postgres_handled_requests;
pub mod postgres_server_log;
pub mod postgres_tournament_events;
pub mod postgres_world_ranking_players;
pub mod read_only_transaction_behaviour;
pub mod recaptcha_reader_check;
pub mod search_by_website;
pub mod signed_links;
pub mod site_events;
pub mod tournament_contents;
pub mod tournament_pages;
pub mod tournaments;
pub mod tournaments_by_account;
pub mod tournaments_by_address;
pub mod tournaments_by_website;
pub mod transaction_behaviour;
pub mod unit_of_work;
pub mod world_ranking_ids;
pub mod world_ranking_website;
