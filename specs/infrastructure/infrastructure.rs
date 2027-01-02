//! The runner of the infrastructure's specs: every feature under `specs/infrastructure` but the
//! tooling's, each carried out by the world of the steps file beside it, one steps file after
//! another (`infrastructure.feature`, ../domain/support/runner.rs). One program for them all and
//! not one to each steps file, as the domain's are (`domain.rs`): each of those was linked with all
//! the infrastructure stands on, and each made a template database of its own and dropped it again.
//!
//! Run with `cargo test --locked --test infrastructure` in `src/`. A feature, or several, is named
//! by a glob from the root of the repository, as `-- --input specs/infrastructure/config.feature`,
//! and a scenario by its name, as `-- --name 'its name'`; told neither, every feature is carried
//! out. Told `-- --shard 2/8`, it carries out the second of eight shares of its steps files.

#![expect(
    clippy::duplicate_mod,
    reason = "a few small files, lookup.rs, opaque.rs, imported_passwords.rs, stand_in_journal.rs \
              and world_ranking_tables.rs, are included by the support files that use them as well \
              as here, since each steps file that included one of them on its own still does"
)]

#[path = "../domain/support/runner.rs"]
#[allow(
    dead_code,
    reason = "shared by the runners of the domain, the application and the infrastructure, each of \
              which uses only part"
)]
mod runner;

#[path = "../domain/support/defined_twice.rs"]
mod defined_twice;

// What the steps files share, loaded once for them all, under the names the steps files gave them
// when each included its own: a file loaded as a module by each steps file that uses it would be
// built once for each. Among them is what the application's steps stand on, for the few steps
// files here that carry out the infrastructure through the application's parts.

#[path = "support/database/access_clock.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod access_clock;
#[path = "../application/support/accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod accounts;
#[path = "../application/support/tournaments/its_competitions/adding_blocks.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_blocks;
#[path = "../application/support/competitions/adding_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_competitions;
#[path = "../application/support/tournaments/its_competitions/adding_knockouts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_knockouts;
#[path = "../application/support/tournaments/its_players/adding_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_players;
#[path = "../application/support/tournaments/its_competitions/adding_swisses.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_swisses;
#[path = "../application/support/tournaments/its_teams/adding_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_team_players;
#[path = "../application/support/tournaments/its_teams/adding_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_teams;
#[path = "../application/support/tournaments/its_competitions/adding_tests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_tests;
#[path = "../application/support/tournaments/its_competitions/archiving_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_competitions;
#[path = "../application/support/tournaments/its_players/archiving_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_players;
#[path = "../application/support/tournaments/its_teams/archiving_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_team_players;
#[path = "../application/support/tournaments/its_teams/archiving_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_teams;
#[path = "../application/support/tournaments/itself/archiving_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_tournaments;
#[path = "../application/support/ports/tournaments/asking_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod asking_games;
#[path = "../application/support/ports/accounts/breach_checking.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod breach_checking;
#[path = "support/read_models/by_address.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_address;
#[path = "support/read_models/by_api_key.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_api_key;
#[path = "support/read_models/by_google.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_google;
#[path = "support/read_models/by_manager_notes.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_manager_notes;
#[path = "support/read_models/by_role.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_role;
#[path = "support/read_models/by_tournament.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod by_tournament;
#[path = "../application/support/tournaments/its_teams/changing_team_player_world_ranking_names.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_team_player_world_ranking_names;
#[path = "../application/support/tournaments/its_players/changing_world_ranking_names.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_world_ranking_names;
#[path = "../application/support/ports/database/claiming.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod claiming;
#[path = "../application/support/commentaries/commentaries.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod commentaries;
#[path = "support/read_models/confirmed.rs"]
mod confirmed;
#[path = "../application/support/accounts/registering/confirming.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod confirming;
#[path = "support/database/database.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod database;
#[path = "support/cli/emails_sent.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod emails_sent;
#[path = "../application/support/competitions/entering_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod entering_players;
#[path = "../application/support/ports/events/event_stores.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod event_stores;
#[path = "support/outside/fake_google.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod fake_google;
#[path = "support/passwords/fake_have_i_been_pwned.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod fake_have_i_been_pwned;
#[path = "support/outside/fake_recaptcha.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod fake_recaptcha;
#[path = "support/outside/fake_service.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod fake_service;
#[path = "support/outside/fake_world_rankings.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod fake_world_rankings;
#[path = "support/passwords/hashers.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod hashers;
#[path = "../application/support/ports/accounts/hashing.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod hashing;
#[path = "support/passwords/have_i_been_pwned.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod have_i_been_pwned;
#[path = "support/read_models/held_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod held_tournaments;
#[path = "../application/support/accounts/api_keys/identifying_api_keys.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod identifying_api_keys;
#[path = "support/passwords/imported_passwords.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod imported_passwords;
#[path = "support/read_models/in_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod in_tournaments;
#[path = "support/postgres/keeping_accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod keeping_accounts;
#[path = "support/postgres/kept_accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_accounts;
#[path = "support/read_models/kept_contents.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_contents;
#[path = "support/read_models/kept_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_games;
#[path = "support/read_models/kept_people.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_people;
#[path = "support/read_models/kept_search.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_search;
#[path = "../domain/support/lookup.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod lookup;
#[path = "../application/support/accounts/api_keys/making_api_keys.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod making_api_keys;
#[path = "../application/support/tournaments/its_notes/manager_notes.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod manager_notes;
#[path = "support/read_models/names.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod names;
#[path = "support/read_models/of_pages.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod of_pages;
#[path = "../application/support/competitions/opaque.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod opaque;
#[path = "support/read_models/parts_in_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod parts_in_tournaments;
#[path = "support/postgres/postgres_accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod postgres_accounts;
#[path = "support/postgres/postgres_claiming.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod postgres_claiming;
#[path = "support/postgres/postgres_event_stores.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod postgres_event_stores;
#[path = "support/cli/programs.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod programs;
#[path = "support/database/questions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod questions;
#[path = "../application/support/tournaments/public_pages/reading_public_block.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_public_block;
#[path = "../application/support/tournaments/public_pages/reading_tournament_pages.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_tournament_pages;
#[path = "../application/support/world_rankings/reading_world_ranking_lists.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_world_ranking_lists;
#[path = "../application/support/accounts/registering/registering.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod registering;
#[path = "../application/support/accounts/passwords/resetting.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod resetting;
#[path = "../application/support/accounts/registering/sending_again.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod sending_again;
#[path = "support/logs/server_logs.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod server_logs;
#[path = "../application/support/accounts/signing_in/signing_in.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod signing_in;
#[path = "../application/support/accounts/signing_in/signing_in_with_google.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod signing_in_with_google;
#[path = "support/logs/stand_in_journal.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod stand_in_journal;
#[path = "../application/support/tournaments/its_teams/team_player_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod team_player_requests;
#[path = "../application/support/tournaments/its_teams/team_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod team_requests;
#[path = "../application/support/tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod tournaments;
#[path = "support/postgres/transacting.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod transacting;
#[path = "../application/support/competitions/updating_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_competitions;
#[path = "../application/support/tournaments/its_teams/updating_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_teams;
#[path = "../application/support/tournaments/its_competitions/updating_tests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_tests;
#[path = "support/world_rankings/world_ranking_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod world_ranking_players;
#[path = "support/world_rankings/world_ranking_site.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod world_ranking_site;
#[path = "../application/support/world_rankings/world_rankings.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod world_rankings;

// Every steps file the runner carries out, as a module of its own.

#[path = "keys/account_keys.steps.rs"]
mod account_keys;
#[path = "read_models/account_names.steps.rs"]
mod account_names;
#[path = "read_models/accounts_by_api_key.steps.rs"]
mod accounts_by_api_key;
#[path = "read_models/accounts_by_email_address.steps.rs"]
mod accounts_by_email_address;
#[path = "read_models/accounts_by_google_account.steps.rs"]
mod accounts_by_google_account;
#[path = "read_models/accounts_by_role.steps.rs"]
mod accounts_by_role;
#[path = "read_models/accounts_changed_at.steps.rs"]
mod accounts_changed_at;
#[path = "passwords/argon2_hasher.steps.rs"]
mod argon2_password_hasher;
#[path = "cli/backup.steps.rs"]
mod backup_cli;
#[path = "database/batching_connection.steps.rs"]
mod batching_connection;
#[path = "build_version.steps.rs"]
mod build_version;
#[path = "read_models/commentaries_by_tournament.steps.rs"]
mod commentaries_by_tournament;
#[path = "read_models/competition_games.steps.rs"]
mod competition_games;
#[path = "read_models/competition_standings.steps.rs"]
mod competition_standings;
#[path = "config.steps.rs"]
mod config;
#[path = "read_models/confirmed_accounts.steps.rs"]
mod confirmed_accounts;
#[path = "keys/crypto_api_keys.steps.rs"]
mod crypto_api_keys;
#[path = "cli/database_access.steps.rs"]
mod database_access_cli;
#[path = "cli/deploy.steps.rs"]
mod deploy_cli;
#[path = "cli/export_tournaments/export_tournaments.steps.rs"]
mod export_tournaments_cli;
#[path = "database/file_database_access.steps.rs"]
mod file_database_access;
#[path = "email/file_email_sender.steps.rs"]
mod file_email_sender;
#[path = "world_rankings/file_countries.steps.rs"]
mod file_world_ranking_countries;
#[path = "outside/google_open_id_connect.steps.rs"]
mod google_open_id_connect;
#[path = "passwords/have_i_been_pwned.steps.rs"]
mod have_i_been_pwned_passwords;
#[path = "passwords/imported_hasher.steps.rs"]
mod imported_password_hasher;
#[path = "infrastructure.steps.rs"]
mod infrastructure_steps;
#[path = "logs/journal_server_log.steps.rs"]
mod journal_server_log;
#[path = "read_models/manager_notes_by_tournament.steps.rs"]
mod manager_notes_by_tournament;
#[path = "database/migrate.steps.rs"]
mod migrate;
#[path = "read_models/people_by_website.steps.rs"]
mod people_by_website;
#[path = "database/pg_dump.steps.rs"]
mod pg_dump;
#[path = "database/pg_restore.steps.rs"]
mod pg_restore;
#[path = "events/player_event_anonymising.steps.rs"]
mod player_event_anonymising;
#[path = "database/pool.steps.rs"]
mod pool;
#[path = "cli/postgres_container.steps.rs"]
mod postgres_container_cli;
#[path = "postgres/email_queue.steps.rs"]
mod postgres_email_queue;
#[path = "postgres/emails_written.steps.rs"]
mod postgres_emails_written;
#[path = "postgres/event_store.steps.rs"]
mod postgres_event_store;
#[path = "postgres/handled_requests.steps.rs"]
mod postgres_handled_requests;
#[path = "postgres/help_search_index.steps.rs"]
mod postgres_help_search_index;
#[path = "postgres/world_ranking_players.steps.rs"]
mod postgres_world_ranking_players;
#[path = "database/read_only_transaction_behaviour.steps.rs"]
mod read_only_transaction_behaviour;
#[path = "read_models/rebuild.steps.rs"]
mod rebuild_read_models;
#[path = "cli/rebuild_read_models.steps.rs"]
mod rebuild_read_models_cli;
#[path = "outside/recaptcha_reader_check.steps.rs"]
mod recaptcha_reader_check;
#[path = "cli/restore.steps.rs"]
mod restore_cli;
#[path = "read_models/search_by_website.steps.rs"]
mod search_by_website;
#[path = "passwords/sha1_hasher.steps.rs"]
mod sha1_password_hasher;
#[path = "email/smtp_email_sender.steps.rs"]
mod smtp_email_sender;
#[path = "cli/ssh.steps.rs"]
mod ssh_cli;
#[path = "cli/summarise_log.steps.rs"]
mod summarise_log_cli;
#[path = "read_models/tournament_contents/tournament_contents.steps.rs"]
mod tournament_contents;
#[path = "read_models/tournament_pages.steps.rs"]
mod tournament_pages;
#[path = "read_models/tournament_read_models_changed_at.steps.rs"]
mod tournament_read_models_changed_at;
#[path = "cli/tournaments_added.steps.rs"]
mod tournaments_added_cli;
#[path = "read_models/tournaments_by_account.steps.rs"]
mod tournaments_by_account;
#[path = "read_models/tournaments_by_address.steps.rs"]
mod tournaments_by_address;
#[path = "read_models/tournaments_by_website/tournaments_by_website.steps.rs"]
mod tournaments_by_website;
#[path = "read_models/tournaments.steps.rs"]
mod tournaments_steps;
#[path = "database/transaction_behaviour.steps.rs"]
mod transaction_behaviour;
#[path = "world_rankings/website.steps.rs"]
mod world_ranking_website;

/// The runtime the features are run on, one for the whole run, so that what is made once for a
/// run, the template the scenarios' databases are made from, is made once and not once for each
/// steps file. A world that needs no runtime is carried out beside it, as it was before.
static RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime")
});

/// Runs `run` on the run's runtime, and says whether its features passed.
fn on_tokio(run: impl Future<Output = bool>) -> bool {
    RUNTIME.block_on(run)
}

/// Lists every steps file, by its path from specs/infrastructure, with what it carries out. The
/// modules are declared above as plain items and not by this, since rustfmt does not format a
/// module a macro declares. A steps file declared and not listed, or listed by a path that is not
/// its own, is one the runner does not carry out, which fails the run before anything is run.
macro_rules! every {
    ($($steps:literal => $module:ident,)*) => {
        /// Every steps file, from specs/infrastructure, with what it carries out.
        fn every() -> Vec<(&'static str, runner::Carried)> {
            vec![$(($steps, $module::carried_out()),)*]
        }
    };
}

every! {
    "keys/account_keys.steps.rs" => account_keys,
    "read_models/account_names.steps.rs" => account_names,
    "read_models/accounts_by_api_key.steps.rs" => accounts_by_api_key,
    "read_models/accounts_by_email_address.steps.rs" => accounts_by_email_address,
    "read_models/accounts_by_google_account.steps.rs" => accounts_by_google_account,
    "read_models/accounts_by_role.steps.rs" => accounts_by_role,
    "read_models/accounts_changed_at.steps.rs" => accounts_changed_at,
    "passwords/argon2_hasher.steps.rs" => argon2_password_hasher,
    "cli/backup.steps.rs" => backup_cli,
    "database/batching_connection.steps.rs" => batching_connection,
    "build_version.steps.rs" => build_version,
    "read_models/commentaries_by_tournament.steps.rs" => commentaries_by_tournament,
    "read_models/competition_games.steps.rs" => competition_games,
    "read_models/competition_standings.steps.rs" => competition_standings,
    "config.steps.rs" => config,
    "read_models/confirmed_accounts.steps.rs" => confirmed_accounts,
    "keys/crypto_api_keys.steps.rs" => crypto_api_keys,
    "cli/database_access.steps.rs" => database_access_cli,
    "cli/deploy.steps.rs" => deploy_cli,
    "cli/export_tournaments/export_tournaments.steps.rs" => export_tournaments_cli,
    "database/file_database_access.steps.rs" => file_database_access,
    "email/file_email_sender.steps.rs" => file_email_sender,
    "world_rankings/file_countries.steps.rs" => file_world_ranking_countries,
    "outside/google_open_id_connect.steps.rs" => google_open_id_connect,
    "passwords/have_i_been_pwned.steps.rs" => have_i_been_pwned_passwords,
    "passwords/imported_hasher.steps.rs" => imported_password_hasher,
    "infrastructure.steps.rs" => infrastructure_steps,
    "logs/journal_server_log.steps.rs" => journal_server_log,
    "read_models/manager_notes_by_tournament.steps.rs" => manager_notes_by_tournament,
    "database/migrate.steps.rs" => migrate,
    "read_models/people_by_website.steps.rs" => people_by_website,
    "database/pg_dump.steps.rs" => pg_dump,
    "database/pg_restore.steps.rs" => pg_restore,
    "events/player_event_anonymising.steps.rs" => player_event_anonymising,
    "database/pool.steps.rs" => pool,
    "cli/postgres_container.steps.rs" => postgres_container_cli,
    "postgres/email_queue.steps.rs" => postgres_email_queue,
    "postgres/emails_written.steps.rs" => postgres_emails_written,
    "postgres/event_store.steps.rs" => postgres_event_store,
    "postgres/handled_requests.steps.rs" => postgres_handled_requests,
    "postgres/help_search_index.steps.rs" => postgres_help_search_index,
    "postgres/world_ranking_players.steps.rs" => postgres_world_ranking_players,
    "database/read_only_transaction_behaviour.steps.rs" => read_only_transaction_behaviour,
    "read_models/rebuild.steps.rs" => rebuild_read_models,
    "cli/rebuild_read_models.steps.rs" => rebuild_read_models_cli,
    "outside/recaptcha_reader_check.steps.rs" => recaptcha_reader_check,
    "cli/restore.steps.rs" => restore_cli,
    "read_models/search_by_website.steps.rs" => search_by_website,
    "passwords/sha1_hasher.steps.rs" => sha1_password_hasher,
    "email/smtp_email_sender.steps.rs" => smtp_email_sender,
    "cli/ssh.steps.rs" => ssh_cli,
    "cli/summarise_log.steps.rs" => summarise_log_cli,
    "read_models/tournament_contents/tournament_contents.steps.rs" => tournament_contents,
    "read_models/tournament_pages.steps.rs" => tournament_pages,
    "read_models/tournament_read_models_changed_at.steps.rs" => tournament_read_models_changed_at,
    "read_models/tournaments.steps.rs" => tournaments_steps,
    "cli/tournaments_added.steps.rs" => tournaments_added_cli,
    "read_models/tournaments_by_account.steps.rs" => tournaments_by_account,
    "read_models/tournaments_by_address.steps.rs" => tournaments_by_address,
    "read_models/tournaments_by_website/tournaments_by_website.steps.rs" => tournaments_by_website,
    "database/transaction_behaviour.steps.rs" => transaction_behaviour,
    "world_rankings/website.steps.rs" => world_ranking_website,
}

fn main() {
    let passed = runner::run("infrastructure", "specs/infrastructure", &every(), &[]);
    // Once every steps file's features are over, and not after each, since they all make their
    // scenarios' databases from the one template.
    RUNTIME.block_on(database::finish());
    if !passed {
        std::process::exit(1);
    }
}
