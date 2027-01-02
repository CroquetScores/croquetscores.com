//! The runner of the application's specs carried out against Postgres: every feature under
//! `specs/application` but those of the application's own runner (`application.rs`), each carried
//! out by the world of the steps file beside it, one steps file after another
//! (`application.feature`). One program for them all and not one to each steps file, as the
//! domain's are (`domain.rs`): each of those was linked with all it stood on, and each made a
//! template database of its own and dropped it again.
//!
//! A test target of the infrastructure's crate, since only the infrastructure may name Postgres.
//! The runner only puts the application's steps and the infrastructure's together, as every steps
//! file here did before, and defines no steps of its own (`layers.feature`).
//!
//! Run with `cargo test --locked --test application_over_postgres` in `src/`. A feature, or
//! several, is named by a glob from the root of the repository, as
//! `-- --input specs/application/ports/accounts/sessions.feature`, and a scenario by its name, as
//! `-- --name 'its name'`; told neither, every feature is carried out.

#![expect(
    clippy::duplicate_mod,
    reason = "a few small files, lookup.rs, written_moments.rs and imported_passwords.rs, are \
              included by the support files that use them, which the infrastructure's own runners \
              include too, so they are loaded again within those files as well as here"
)]

#[path = "../domain/support/runner.rs"]
#[allow(
    dead_code,
    reason = "shared by the runners of the domain and the application, each of which uses only part"
)]
mod runner;

// What the steps files share, the application's steps and what the infrastructure stands behind
// them, loaded once for them all, under the names the steps files gave them when each included its
// own: a file loaded as a module by each steps file that uses it would be built once for each.

#[path = "support/accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod accounts;
#[path = "support/tournaments/its_competitions/adding_blocks.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_blocks;
#[path = "support/commentaries/adding_comments.rs"]
mod adding_comments;
#[path = "support/competitions/adding_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_competitions;
#[path = "support/competitions/adding_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_games;
#[path = "support/tournaments/its_competitions/adding_knockouts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_knockouts;
#[path = "support/tournaments/its_players/adding_lists_of_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_lists_of_players;
#[path = "support/tournaments/its_competitions/adding_losers_knockouts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_losers_knockouts;
#[path = "support/tournaments/its_notes/adding_manager_notes.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_manager_notes;
#[path = "support/tournaments/its_players/adding_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_players;
#[path = "support/tournaments/its_competitions/adding_swisses.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_swisses;
#[path = "support/tournaments/its_teams/adding_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_team_players;
#[path = "support/tournaments/its_teams/adding_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_teams;
#[path = "support/tournaments/its_competitions/adding_tests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod adding_tests;
#[path = "support/tournaments/anonymising/anonymising_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod anonymising_players;
#[path = "support/tournaments/its_competitions/archiving_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_competitions;
#[path = "support/competitions/archiving_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_games;
#[path = "support/tournaments/its_players/archiving_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_players;
#[path = "support/tournaments/its_teams/archiving_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_team_players;
#[path = "support/tournaments/its_teams/archiving_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_teams;
#[path = "support/tournaments/itself/archiving_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod archiving_tournaments;
#[path = "support/tournaments/itself/asking_for_archived_tournaments.rs"]
mod asking_for_archived_tournaments;
#[path = "support/tournaments/for_apps/asking_for_competitions_for_apps.rs"]
mod asking_for_competitions_for_apps;
#[path = "support/emergency/asking_for_emergency_access.rs"]
mod asking_for_emergency_access;
#[path = "support/tournaments/for_apps/asking_for_games_for_apps.rs"]
mod asking_for_games_for_apps;
#[path = "support/tournaments/its_notes/asking_for_manager_notes_to_edit.rs"]
mod asking_for_manager_notes_to_edit;
#[path = "support/tournaments/for_apps/asking_for_players_for_apps.rs"]
mod asking_for_players_for_apps;
#[path = "support/tournaments/websites/asking_for_players_of_websites.rs"]
mod asking_for_players_of_websites;
#[path = "support/tournaments/public_pages/asking_for_team_pages.rs"]
mod asking_for_team_pages;
#[path = "support/tournaments/itself/asking_for_tournament_fingerprints.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod asking_for_tournament_fingerprints;
#[path = "support/tournaments/public_pages/asking_for_tournament_pages.rs"]
mod asking_for_tournament_pages;
#[path = "support/tournaments/for_apps/asking_for_tournaments_for_apps.rs"]
mod asking_for_tournaments_for_apps;
#[path = "support/tournaments/itself/asking_for_tournaments_to_change.rs"]
mod asking_for_tournaments_to_change;
#[path = "support/ports/tournaments/asking_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod asking_games;
#[path = "support/accounts/passwords/asking_to_set_password.rs"]
mod asking_to_set_password;
#[path = "support/tournaments/itself/asking_what_a_key_may_do.rs"]
mod asking_what_a_key_may_do;
#[path = "support/ports/accounts/breach_checking.rs"]
mod breach_checking;
#[path = "support/competitions/changing_carry_forwards.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_carry_forwards;
#[path = "support/tournaments/its_commentaries/changing_commentary_titles.rs"]
mod changing_commentary_titles;
#[path = "support/tournaments/its_competitions/changing_competition_kinds.rs"]
mod changing_competition_kinds;
#[path = "support/accounts/email_address/changing_email_address.rs"]
mod changing_email_address;
#[path = "support/accounts/profile/changing_name.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_name;
#[path = "support/accounts/passwords/changing_password.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_password;
#[path = "support/tournaments/its_teams/changing_team_player_world_ranking_names.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_team_player_world_ranking_names;
#[path = "support/tournaments/its_players/changing_world_ranking_names.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod changing_world_ranking_names;
#[path = "support/ports/database/claiming.rs"]
mod claiming;
#[path = "support/commentaries/commentaries.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod commentaries;
#[path = "support/competitions/competition_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod competition_requests;
#[path = "support/accounts/registering/confirming.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod confirming;
#[path = "support/competitions/correcting_games.rs"]
mod correcting_games;
#[path = "support/ports/accounts/counting_askings.rs"]
mod counting_askings;
#[path = "support/tournaments/public_pages/counting_questions.rs"]
mod counting_questions;
#[path = "support/ports/accounts/counting_sign_ins.rs"]
mod counting_sign_ins;
#[path = "support/tournaments/itself/creating_tournaments.rs"]
mod creating_tournaments;
#[path = "../infrastructure/support/database/database.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod database;
#[path = "support/commentaries/deleting_comments.rs"]
mod deleting_comments;
#[path = "support/tournaments/its_notes/deleting_manager_notes.rs"]
mod deleting_manager_notes;
#[path = "support/tournaments/itself/deleting_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod deleting_tournaments;
#[path = "support/commentaries/editing_comments.rs"]
mod editing_comments;
#[path = "support/tournaments/its_notes/editing_manager_notes.rs"]
mod editing_manager_notes;
#[path = "support/competitions/entering_lists_of_players.rs"]
mod entering_lists_of_players;
#[path = "support/competitions/entering_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod entering_players;
#[path = "support/ports/events/event_stores.rs"]
mod event_stores;
#[path = "../infrastructure/support/passwords/fake_have_i_been_pwned.rs"]
mod fake_have_i_been_pwned;
#[path = "../infrastructure/support/outside/fake_world_rankings.rs"]
mod fake_world_rankings;
#[path = "support/accounts/profile/finding_profiles.rs"]
mod finding_profiles;
#[path = "support/accounts/signing_in/finding_signed_in_accounts.rs"]
mod finding_signed_in_accounts;
#[path = "support/tournaments/its_players/finding_what_players_represent.rs"]
mod finding_what_players_represent;
#[path = "support/world_rankings/finding_world_ranking_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod finding_world_ranking_players;
#[path = "support/accounts/forgetting/forgetting.rs"]
mod forgetting;
#[path = "support/competitions/game_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod game_requests;
#[path = "support/accounts/roles/giving_roles.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod giving_roles;
#[path = "../infrastructure/support/passwords/hashers.rs"]
mod hashers;
#[path = "support/ports/accounts/hashing.rs"]
mod hashing;
#[path = "../infrastructure/support/passwords/have_i_been_pwned.rs"]
mod have_i_been_pwned;
#[path = "support/accounts/api_keys/identifying_api_keys.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod identifying_api_keys;
#[path = "../infrastructure/support/passwords/imported_passwords.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod imported_passwords;
#[path = "support/world_rankings/importing_world_ranking_players.rs"]
mod importing_world_ranking_players;
#[path = "support/ports/accounts/keeping_sessions.rs"]
mod keeping_sessions;
#[path = "../infrastructure/support/postgres/kept_accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod kept_accounts;
#[path = "support/logs/kept_log.rs"]
mod kept_log;
#[path = "support/tournaments/websites/listing_addresses_of_website.rs"]
mod listing_addresses_of_website;
#[path = "support/tournaments/websites/listing_competition_names_of_website.rs"]
mod listing_competition_names_of_website;
#[path = "support/competitions/listing_competition_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_competition_players;
#[path = "support/tournaments/its_competitions/listing_competitions.rs"]
mod listing_competitions;
#[path = "support/competitions/listing_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_games;
#[path = "support/tournaments/its_notes/listing_manager_notes.rs"]
mod listing_manager_notes;
#[path = "support/tournaments/its_people/listing_managers.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_managers;
#[path = "support/tournaments/its_players/listing_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_players;
#[path = "support/tournaments/websites/listing_recent_results.rs"]
mod listing_recent_results;
#[path = "support/tournaments/its_people/listing_scorers.rs"]
mod listing_scorers;
#[path = "support/tournaments/its_teams/listing_team_players.rs"]
mod listing_team_players;
#[path = "support/tournaments/its_teams/listing_teams.rs"]
mod listing_teams;
#[path = "support/competitions/listing_test_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_test_players;
#[path = "support/tournaments/websites/listing_tournament_names_of_website.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_tournament_names_of_website;
#[path = "support/tournaments/itself/listing_tournament_years.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_tournament_years;
#[path = "support/tournaments/itself/listing_tournament_years_of_account.rs"]
mod listing_tournament_years_of_account;
#[path = "support/tournaments/websites/listing_tournaments_at_addresses.rs"]
mod listing_tournaments_at_addresses;
#[path = "support/tournaments/itself/listing_tournaments_changed_year.rs"]
mod listing_tournaments_changed_year;
#[path = "support/tournaments/for_apps/listing_tournaments_for_apps.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_tournaments_for_apps;
#[path = "support/tournaments/websites/listing_tournaments_in_days.rs"]
mod listing_tournaments_in_days;
#[path = "support/world_rankings/listing_tournaments_in_unlisted_countries.rs"]
mod listing_tournaments_in_unlisted_countries;
#[path = "support/tournaments/websites/listing_tournaments_in_year.rs"]
mod listing_tournaments_in_year;
#[path = "support/tournaments/itself/listing_tournaments_of_account.rs"]
mod listing_tournaments_of_account;
#[path = "support/tournaments/websites/listing_tournaments_of_website.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod listing_tournaments_of_website;
#[path = "support/tournaments/websites/listing_upcoming_tournaments.rs"]
mod listing_upcoming_tournaments;
#[path = "support/world_rankings/listing_world_ranking_players_for_apps.rs"]
mod listing_world_ranking_players_for_apps;
#[path = "support/accounts/api_keys/making_api_keys.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod making_api_keys;
#[path = "support/tournaments/its_people/making_managers.rs"]
mod making_managers;
#[path = "support/tournaments/its_people/making_scorers.rs"]
mod making_scorers;
#[path = "support/tournaments/its_notes/manager_notes.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod manager_notes;
#[path = "support/competitions/moving_competition_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod moving_competition_players;
#[path = "support/tournaments/its_competitions/moving_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod moving_competitions;
#[path = "support/competitions/moving_games.rs"]
mod moving_games;
#[path = "support/tournaments/its_players/moving_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod moving_players;
#[path = "support/tournaments/its_teams/moving_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod moving_team_players;
#[path = "support/tournaments/its_teams/moving_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod moving_teams;
#[path = "support/tournaments/websites/naming_tournaments.rs"]
mod naming_tournaments;
#[path = "support/competitions/opaque.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod opaque;
#[path = "support/tournaments/its_players/pairing_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod pairing_players;
#[path = "../infrastructure/support/postgres/postgres_accounts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod postgres_accounts;
#[path = "../infrastructure/support/postgres/postgres_askings.rs"]
mod postgres_askings;
#[path = "../infrastructure/support/postgres/postgres_claiming.rs"]
mod postgres_claiming;
#[path = "../infrastructure/support/postgres/postgres_event_stores.rs"]
mod postgres_event_stores;
#[path = "../infrastructure/support/postgres/postgres_failed_sign_ins.rs"]
mod postgres_failed_sign_ins;
#[path = "../infrastructure/support/postgres/postgres_projecting.rs"]
mod postgres_projecting;
#[path = "../infrastructure/support/postgres/postgres_sessions.rs"]
mod postgres_sessions;
#[path = "../infrastructure/support/postgres/postgres_things.rs"]
mod postgres_things;
#[path = "support/projecting.rs"]
mod projecting;
#[path = "../infrastructure/support/database/questions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod questions;
#[path = "support/tournaments/anonymising/reading_anonymisings.rs"]
mod reading_anonymisings;
#[path = "support/tournaments/public_pages/reading_public_block.rs"]
mod reading_public_block;
#[path = "support/tournaments/public_pages/reading_public_commentaries.rs"]
mod reading_public_commentaries;
#[path = "support/tournaments/public_pages/reading_public_commentary.rs"]
mod reading_public_commentary;
#[path = "support/tournaments/its_competitions/reading_public_games.rs"]
mod reading_public_games;
#[path = "support/tournaments/public_pages/reading_public_group.rs"]
mod reading_public_group;
#[path = "support/tournaments/public_pages/reading_public_knockout.rs"]
mod reading_public_knockout;
#[path = "support/tournaments/public_pages/reading_public_manager_note.rs"]
mod reading_public_manager_note;
#[path = "support/tournaments/public_pages/reading_public_manager_notes.rs"]
mod reading_public_manager_notes;
#[path = "support/tournaments/public_pages/reading_public_player.rs"]
mod reading_public_player;
#[path = "support/tournaments/public_pages/reading_public_players.rs"]
mod reading_public_players;
#[path = "support/tournaments/public_pages/reading_public_rankings.rs"]
mod reading_public_rankings;
#[path = "support/tournaments/public_pages/reading_public_swiss.rs"]
mod reading_public_swiss;
#[path = "support/tournaments/public_pages/reading_public_team_summary.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_public_team_summary;
#[path = "support/tournaments/public_pages/reading_public_test.rs"]
mod reading_public_test;
#[path = "support/tournaments/for_apps/reading_standings_for_apps.rs"]
mod reading_standings_for_apps;
#[path = "support/logs/reading_the_log.rs"]
mod reading_the_log;
#[path = "support/tournaments/itself/reading_tournament_events.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_tournament_events;
#[path = "support/tournaments/public_pages/reading_tournament_pages.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod reading_tournament_pages;
#[path = "support/world_rankings/refreshing_world_ranking_player_names.rs"]
mod refreshing_world_ranking_player_names;
#[path = "support/accounts/registering/registering.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod registering;
#[path = "support/competitions/removing_competition_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod removing_competition_players;
#[path = "support/tournaments/itself/removing_notable_status.rs"]
mod removing_notable_status;
#[path = "support/accounts/registering/reporting.rs"]
mod reporting;
#[path = "support/accounts/passwords/resetting.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod resetting;
#[path = "support/tournaments/its_competitions/restoring_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod restoring_competitions;
#[path = "support/competitions/restoring_games.rs"]
mod restoring_games;
#[path = "support/tournaments/its_players/restoring_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod restoring_players;
#[path = "support/tournaments/its_teams/restoring_team_players.rs"]
mod restoring_team_players;
#[path = "support/tournaments/its_teams/restoring_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod restoring_teams;
#[path = "support/tournaments/itself/restoring_tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod restoring_tournaments;
#[path = "support/competitions/reversing_game_withdrawals.rs"]
mod reversing_game_withdrawals;
#[path = "support/tournaments/websites/searching.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod searching;
#[path = "support/tournaments/websites/searching_players_of_websites.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod searching_players_of_websites;
#[path = "support/accounts/registering/sending_again.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod sending_again;
#[path = "support/accounts/passwords/setting_new_password.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod setting_new_password;
#[path = "support/tournaments/public_pages/showing_competition_pages.rs"]
mod showing_competition_pages;
#[path = "support/accounts/signing_in/signing_in.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod signing_in;
#[path = "support/accounts/signing_in/signing_in_with_google.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod signing_in_with_google;
#[path = "support/tournaments/its_commentaries/starting_commentaries.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod starting_commentaries;
#[path = "support/tournaments/its_people/taking_managers_off.rs"]
mod taking_managers_off;
#[path = "support/tournaments/its_people/taking_scorers_off.rs"]
mod taking_scorers_off;
#[path = "support/tournaments/its_teams/team_player_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod team_player_requests;
#[path = "support/tournaments/its_teams/team_requests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod team_requests;
#[path = "support/things.rs"]
mod things;
#[path = "support/tournaments.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod tournaments;
#[path = "support/tournaments/its_competitions/updating_blocks.rs"]
mod updating_blocks;
#[path = "support/competitions/updating_competitions.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_competitions;
#[path = "support/tournaments/its_competitions/updating_knockouts.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_knockouts;
#[path = "support/tournaments/its_players/updating_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_players;
#[path = "support/tournaments/its_competitions/updating_swisses.rs"]
mod updating_swisses;
#[path = "support/tournaments/its_teams/updating_team_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_team_players;
#[path = "support/tournaments/its_teams/updating_teams.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_teams;
#[path = "support/tournaments/its_competitions/updating_tests.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod updating_tests;
#[path = "support/tournaments/itself/updating_tournaments.rs"]
mod updating_tournaments;
#[path = "support/competitions/withdrawing_competition_players.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod withdrawing_competition_players;
#[path = "support/competitions/withdrawing_games.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod withdrawing_games;
#[path = "../infrastructure/support/world_rankings/world_ranking_site.rs"]
mod world_ranking_site;
#[path = "support/world_rankings/world_rankings.rs"]
mod world_rankings;

// Every steps file the runner carries out, as a module of its own.
#[path = "operations/accounts/profile/account_profile.steps.rs"]
mod account_profile;
#[path = "operations/accounts/roles/accounts_with_role.steps.rs"]
mod accounts_with_role;
#[path = "operations/tournaments/its_competitions/add_block.steps.rs"]
mod add_block;
#[path = "operations/commentaries/add_comment.steps.rs"]
mod add_comment;
#[path = "operations/competitions/add_game.steps.rs"]
mod add_game;
#[path = "operations/tournaments/its_competitions/add_knockout.steps.rs"]
mod add_knockout;
#[path = "operations/tournaments/its_competitions/add_losers_knockout.steps.rs"]
mod add_losers_knockout;
#[path = "operations/tournaments/its_people/add_manager.steps.rs"]
mod add_manager;
#[path = "operations/tournaments/its_notes/add_manager_note.steps.rs"]
mod add_manager_note;
#[path = "operations/tournaments/its_players/add_pair.steps.rs"]
mod add_pair;
#[path = "operations/tournaments/its_players/add_player.steps.rs"]
mod add_player;
#[path = "operations/tournaments/its_players/add_players.steps.rs"]
mod add_players;
#[path = "operations/accounts/roles/add_role.steps.rs"]
mod add_role;
#[path = "operations/tournaments/its_people/add_scorer.steps.rs"]
mod add_scorer;
#[path = "operations/tournaments/its_competitions/add_swiss.steps.rs"]
mod add_swiss;
#[path = "operations/tournaments/its_teams/add_team.steps.rs"]
mod add_team;
#[path = "operations/tournaments/its_teams/add_team_player.steps.rs"]
mod add_team_player;
#[path = "operations/tournaments/its_competitions/add_test.steps.rs"]
mod add_test;
#[path = "operations/tournaments/websites/addresses_of_website.steps.rs"]
mod addresses_of_website;
#[path = "operations/tournaments/itself/administrators.steps.rs"]
mod administrators;
#[path = "aggregate_repository.steps.rs"]
mod aggregate_repository;
#[path = "operations/tournaments/anonymising/anonymise_players.steps.rs"]
mod anonymise_players;
#[path = "operations/tournaments/anonymising/anonymisings_done.steps.rs"]
mod anonymisings_done;
#[path = "operations/accounts/api_keys/api_keys_of_every_account.steps.rs"]
mod api_keys_of_every_account;
#[path = "operations/tournaments/its_competitions/archive_competition.steps.rs"]
mod archive_competition;
#[path = "operations/competitions/archive_game.steps.rs"]
mod archive_game;
#[path = "operations/tournaments/its_players/archive_player.steps.rs"]
mod archive_player;
#[path = "operations/tournaments/its_teams/archive_team.steps.rs"]
mod archive_team;
#[path = "operations/tournaments/its_teams/archive_team_player.steps.rs"]
mod archive_team_player;
#[path = "operations/tournaments/itself/archive_tournament.steps.rs"]
mod archive_tournament;
#[path = "operations/emergency/ask_for_emergency_access.steps.rs"]
mod ask_for_emergency_access;
#[path = "operations/accounts/passwords/ask_to_set_password.steps.rs"]
mod ask_to_set_password;
#[path = "ports/accounts/breached_passwords.steps.rs"]
mod breached_passwords;
#[path = "operations/accounts/api_keys/change_api_key_limits.steps.rs"]
mod change_api_key_limits;
#[path = "operations/competitions/change_carry_forward.steps.rs"]
mod change_carry_forward;
#[path = "operations/tournaments/its_commentaries/change_commentary_title.steps.rs"]
mod change_commentary_title;
#[path = "operations/tournaments/its_competitions/change_competition_kind.steps.rs"]
mod change_competition_kind;
#[path = "operations/accounts/email_address/change_email_address.steps.rs"]
mod change_email_address;
#[path = "operations/accounts/profile/change_name.steps.rs"]
mod change_name;
#[path = "operations/accounts/passwords/change_password.steps.rs"]
mod change_password;
#[path = "operations/tournaments/its_players/change_player_world_ranking_name.steps.rs"]
mod change_player_world_ranking_name;
#[path = "operations/tournaments/its_teams/change_team_player_world_ranking_name.steps.rs"]
mod change_team_player_world_ranking_name;
#[path = "operations/tournaments/websites/competition_names_of_website.steps.rs"]
mod competition_names_of_website;
#[path = "operations/tournaments/for_apps/competition_of_tournament_for_apps.steps.rs"]
mod competition_of_tournament_for_apps;
#[path = "operations/tournaments/public_pages/competition_page.steps.rs"]
mod competition_page;
#[path = "operations/tournaments/its_competitions/competitions_of_tournament.steps.rs"]
mod competitions_of_tournament;
#[path = "operations/accounts/registering/confirm_email_address.steps.rs"]
mod confirm_email_address;
#[path = "operations/competitions/correct_game.steps.rs"]
mod correct_game;
#[path = "operations/accounts/api_keys/create_api_key.steps.rs"]
mod create_api_key;
#[path = "operations/tournaments/itself/create_tournament.steps.rs"]
mod create_tournament;
#[path = "operations/commentaries/delete_comment.steps.rs"]
mod delete_comment;
#[path = "operations/tournaments/its_notes/delete_manager_note.steps.rs"]
mod delete_manager_note;
#[path = "operations/tournaments/itself/delete_tournament.steps.rs"]
mod delete_tournament;
#[path = "operations/commentaries/edit_comment.steps.rs"]
mod edit_comment;
#[path = "operations/tournaments/its_notes/edit_manager_note.steps.rs"]
mod edit_manager_note;
#[path = "operations/competitions/enter_player.steps.rs"]
mod enter_player;
#[path = "operations/competitions/enter_players.steps.rs"]
mod enter_players;
#[path = "ports/events/event_store.steps.rs"]
mod event_store;
#[path = "operations/tournaments/itself/events_of_tournament.steps.rs"]
mod events_of_tournament;
#[path = "ports/accounts/failed_sign_ins.steps.rs"]
mod failed_sign_ins;
#[path = "operations/accounts/forgetting/forget_account.steps.rs"]
mod forget_account;
#[path = "ports/tournaments/games.steps.rs"]
mod games;
#[path = "operations/tournaments/for_apps/games_for_apps.steps.rs"]
mod games_for_apps;
#[path = "operations/competitions/games_of_competition.steps.rs"]
mod games_of_competition;
#[path = "operations/tournaments/its_competitions/games_of_tournament.steps.rs"]
mod games_of_tournament;
#[path = "ports/database/handled_requests.steps.rs"]
mod handled_requests;
#[path = "operations/accounts/api_keys/identify_api_key.steps.rs"]
mod identify_api_key;
#[path = "operations/world_rankings/import_world_ranking_players.steps.rs"]
mod import_world_ranking_players;
#[path = "operations/logs/log_entries.steps.rs"]
mod log_entries;
#[path = "operations/tournaments/its_notes/manager_note_to_edit.steps.rs"]
mod manager_note_to_edit;
#[path = "operations/tournaments/its_notes/manager_notes_of_tournament.steps.rs"]
mod manager_notes_of_tournament;
#[path = "operations/tournaments/its_people/managers_of_tournament.steps.rs"]
mod managers_of_tournament;
#[path = "operations/tournaments/its_competitions/move_competition.steps.rs"]
mod move_competition;
#[path = "operations/competitions/move_competition_player.steps.rs"]
mod move_competition_player;
#[path = "operations/competitions/move_game.steps.rs"]
mod move_game;
#[path = "operations/tournaments/its_players/move_player.steps.rs"]
mod move_player;
#[path = "operations/tournaments/its_teams/move_team.steps.rs"]
mod move_team;
#[path = "operations/tournaments/its_teams/move_team_player.steps.rs"]
mod move_team_player;
#[path = "ports/accounts/password_hasher.steps.rs"]
mod password_hasher;
#[path = "ports/accounts/password_reset_askings.steps.rs"]
mod password_reset_askings;
#[path = "operations/tournaments/websites/player_of_website.steps.rs"]
mod player_of_website;
#[path = "operations/tournaments/for_apps/players_for_apps.steps.rs"]
mod players_for_apps;
#[path = "operations/competitions/players_of_competition.steps.rs"]
mod players_of_competition;
#[path = "operations/tournaments/its_teams/players_of_team.steps.rs"]
mod players_of_team;
#[path = "operations/competitions/players_of_test.steps.rs"]
mod players_of_test;
#[path = "operations/tournaments/its_players/players_of_tournament.steps.rs"]
mod players_of_tournament;
#[path = "operations/tournaments/anonymising/players_to_anonymise.steps.rs"]
mod players_to_anonymise;
#[path = "projecting_event_store.steps.rs"]
mod projecting_event_store;
#[path = "operations/tournaments/public_pages/public_block_of_tournament/public_block_of_tournament.steps.rs"]
mod public_block_of_tournament;
#[path = "operations/tournaments/public_pages/public_commentaries_of_tournament.steps.rs"]
mod public_commentaries_of_tournament;
#[path = "operations/tournaments/public_pages/public_commentary_of_tournament.steps.rs"]
mod public_commentary_of_tournament;
#[path = "operations/tournaments/public_pages/public_group_of_tournament.steps.rs"]
mod public_group_of_tournament;
#[path = "operations/tournaments/public_pages/public_knockout_of_tournament.steps.rs"]
mod public_knockout_of_tournament;
#[path = "operations/tournaments/public_pages/public_manager_note_of_tournament.steps.rs"]
mod public_manager_note_of_tournament;
#[path = "operations/tournaments/public_pages/public_manager_notes_of_tournament.steps.rs"]
mod public_manager_notes_of_tournament;
#[path = "operations/tournaments/public_pages/public_player_of_tournament.steps.rs"]
mod public_player_of_tournament;
#[path = "operations/tournaments/public_pages/public_players_of_tournament.steps.rs"]
mod public_players_of_tournament;
#[path = "operations/tournaments/public_pages/public_rankings_of_tournament.steps.rs"]
mod public_rankings_of_tournament;
#[path = "operations/tournaments/public_pages/public_swiss_of_tournament.steps.rs"]
mod public_swiss_of_tournament;
#[path = "operations/tournaments/public_pages/public_team_summary_of_tournament.steps.rs"]
mod public_team_summary_of_tournament;
#[path = "operations/tournaments/public_pages/public_test_of_tournament.steps.rs"]
mod public_test_of_tournament;
#[path = "operations/tournaments/websites/recent_results.steps.rs"]
mod recent_results;
#[path = "operations/world_rankings/refresh_world_ranking_player_names.steps.rs"]
mod refresh_world_ranking_player_names;
#[path = "operations/accounts/registering/register_account.steps.rs"]
mod register_account;
#[path = "operations/tournaments/its_people/remove_manager.steps.rs"]
mod remove_manager;
#[path = "operations/tournaments/itself/remove_notable_status.steps.rs"]
mod remove_notable_status;
#[path = "operations/competitions/remove_player.steps.rs"]
mod remove_player;
#[path = "operations/accounts/roles/remove_role.steps.rs"]
mod remove_role;
#[path = "operations/tournaments/its_people/remove_scorer.steps.rs"]
mod remove_scorer;
#[path = "operations/accounts/registering/report_unreachable_service.steps.rs"]
mod report_unreachable_service;
#[path = "operations/tournaments/its_players/representing_matching.steps.rs"]
mod representing_matching;
#[path = "operations/accounts/passwords/reset_password.steps.rs"]
mod reset_password;
#[path = "operations/tournaments/its_competitions/restore_competition.steps.rs"]
mod restore_competition;
#[path = "operations/competitions/restore_game.steps.rs"]
mod restore_game;
#[path = "operations/tournaments/its_players/restore_player.steps.rs"]
mod restore_player;
#[path = "operations/tournaments/its_teams/restore_team.steps.rs"]
mod restore_team;
#[path = "operations/tournaments/its_teams/restore_team_player.steps.rs"]
mod restore_team_player;
#[path = "operations/tournaments/itself/restore_tournament.steps.rs"]
mod restore_tournament;
#[path = "operations/competitions/reverse_game_withdrawal.steps.rs"]
mod reverse_game_withdrawal;
#[path = "operations/accounts/api_keys/revoke_api_key.steps.rs"]
mod revoke_api_key;
#[path = "operations/tournaments/its_people/scorers_of_tournament.steps.rs"]
mod scorers_of_tournament;
#[path = "operations/tournaments/websites/search.steps.rs"]
mod search;
#[path = "operations/tournaments/websites/search_players_of_website.steps.rs"]
mod search_players_of_website;
#[path = "operations/accounts/registering/send_confirmation_link_again.steps.rs"]
mod send_confirmation_link_again;
#[path = "ports/accounts/sessions.steps.rs"]
mod sessions;
#[path = "operations/accounts/passwords/set_new_password.steps.rs"]
mod set_new_password;
#[path = "operations/accounts/signing_in/sign_in.steps.rs"]
mod sign_in;
#[path = "operations/accounts/signing_in/sign_in_with_google.steps.rs"]
mod sign_in_with_google;
#[path = "operations/accounts/signing_in/signed_in_account.steps.rs"]
mod signed_in_account;
#[path = "operations/tournaments/for_apps/standings_for_apps.steps.rs"]
mod standings_for_apps;
#[path = "operations/tournaments/its_commentaries/start_commentary.steps.rs"]
mod start_commentary;
#[path = "operations/tournaments/public_pages/team_page.steps.rs"]
mod team_page;
#[path = "operations/tournaments/its_teams/teams_of_tournament.steps.rs"]
mod teams_of_tournament;
#[path = "operations/tournaments/itself/tournament_fingerprints.steps.rs"]
mod tournament_fingerprints;
#[path = "operations/tournaments/for_apps/tournament_for_apps.steps.rs"]
mod tournament_for_apps;
#[path = "operations/tournaments/websites/tournament_names_of_website.steps.rs"]
mod tournament_names_of_website;
#[path = "operations/tournaments/public_pages/tournament_page.steps.rs"]
mod tournament_page;
#[path = "operations/tournaments/itself/tournament_to_change.steps.rs"]
mod tournament_to_change;
#[path = "operations/tournaments/itself/tournament_years.steps.rs"]
mod tournament_years;
#[path = "operations/tournaments/itself/tournament_years_of_account.steps.rs"]
mod tournament_years_of_account;
#[path = "operations/tournaments/itself/tournaments_archived.steps.rs"]
mod tournaments_archived;
#[path = "operations/tournaments/websites/tournaments_at_addresses.steps.rs"]
mod tournaments_at_addresses;
#[path = "operations/tournaments/itself/tournaments_changed_year.steps.rs"]
mod tournaments_changed_year;
#[path = "operations/tournaments/for_apps/tournaments_for_apps.steps.rs"]
mod tournaments_for_apps;
#[path = "operations/tournaments/websites/tournaments_in_days.steps.rs"]
mod tournaments_in_days;
#[path = "operations/world_rankings/tournaments_in_unlisted_countries.steps.rs"]
mod tournaments_in_unlisted_countries;
#[path = "operations/tournaments/websites/tournaments_in_year.steps.rs"]
mod tournaments_in_year;
#[path = "operations/tournaments/websites/tournaments_named.steps.rs"]
mod tournaments_named;
#[path = "operations/tournaments/itself/tournaments_of_account.steps.rs"]
mod tournaments_of_account;
#[path = "operations/tournaments/websites/upcoming_tournaments.steps.rs"]
mod upcoming_tournaments;
#[path = "operations/tournaments/its_competitions/update_block.steps.rs"]
mod update_block;
#[path = "operations/tournaments/its_competitions/update_knockout.steps.rs"]
mod update_knockout;
#[path = "operations/tournaments/its_players/update_player.steps.rs"]
mod update_player;
#[path = "operations/tournaments/its_competitions/update_swiss.steps.rs"]
mod update_swiss;
#[path = "operations/tournaments/its_teams/update_team.steps.rs"]
mod update_team;
#[path = "operations/tournaments/its_teams/update_team_player.steps.rs"]
mod update_team_player;
#[path = "operations/tournaments/its_competitions/update_test.steps.rs"]
mod update_test;
#[path = "operations/tournaments/itself/update_tournament.steps.rs"]
mod update_tournament;
#[path = "operations/accounts/registering/what_a_confirmation_link_is_worth.steps.rs"]
mod what_a_confirmation_link_is_worth;
#[path = "operations/accounts/forgetting/what_a_forgetting_link_is_worth.steps.rs"]
mod what_a_forgetting_link_is_worth;
#[path = "operations/tournaments/itself/what_a_key_may_do_in_tournament.steps.rs"]
mod what_a_key_may_do_in_tournament;
#[path = "operations/accounts/passwords/what_a_set_new_password_link_is_worth.steps.rs"]
mod what_a_set_new_password_link_is_worth;
#[path = "operations/emergency/when_emergency_access_may_be_asked_again.steps.rs"]
mod when_emergency_access_may_be_asked_again;
#[path = "operations/competitions/withdraw_game.steps.rs"]
mod withdraw_game;
#[path = "operations/competitions/withdraw_player.steps.rs"]
mod withdraw_player;
#[path = "operations/world_rankings/world_ranking_players_for_apps.steps.rs"]
mod world_ranking_players_for_apps;
#[path = "operations/world_rankings/world_ranking_players_matching.steps.rs"]
mod world_ranking_players_matching;

/// The runtime the features carried out against Postgres are run on, one for the whole run, so
/// that what is made once for a run, the template the scenarios' databases are made from, is made
/// once and not once for each steps file.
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

/// How the features of the accounts' world are carried out, which is how most steps files here
/// carry out theirs.
mod over_postgres {
    use cucumber::World as _;

    use crate::runner::Carried;

    /// The feature file `features`, from the root of the repository, carried out by the accounts'
    /// world over Postgres. Four scenarios at a time, each in its own database, as making and
    /// dropping them is mostly waiting on the disk. A database is dropped once its scenario is
    /// over, whether it passed or not.
    pub fn accounts(features: &str) -> Carried {
        Carried::with(features, |features, filter| {
            crate::on_tokio(async move {
                let writer = crate::accounts::Accounts::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world.and_then(|world| {
                                world
                                    .behind
                                    .0
                                    .as_ref()?
                                    .downcast_ref::<std::sync::Arc<
                                        crate::postgres_accounts::PostgresAccounts,
                                    >>()
                                    .map(|postgres| postgres.database())
                            }) {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        })
    }
}

/// Lists every steps file, by its path from specs/application, with what it carries out. The
/// modules are declared above as plain items and not by this, since rustfmt does not format a
/// module a macro declares. A steps file declared and not listed, or listed by a path that is not
/// its own, is one the runner does not carry out, which fails the run before anything is run.
macro_rules! every {
    ($($steps:literal => $module:ident,)*) => {
        /// Every steps file, from specs/application, with what it carries out.
        fn every() -> Vec<(&'static str, runner::Carried)> {
            vec![$(($steps, $module::carried_out()),)*]
        }
    };
}

every! {
    "aggregate_repository.steps.rs" => aggregate_repository,
    "ports/accounts/breached_passwords.steps.rs" => breached_passwords,
    "ports/events/event_store.steps.rs" => event_store,
    "ports/accounts/failed_sign_ins.steps.rs" => failed_sign_ins,
    "ports/tournaments/games.steps.rs" => games,
    "ports/database/handled_requests.steps.rs" => handled_requests,
    "operations/accounts/profile/account_profile.steps.rs" => account_profile,
    "operations/accounts/roles/accounts_with_role.steps.rs" => accounts_with_role,
    "operations/accounts/roles/add_role.steps.rs" => add_role,
    "operations/accounts/api_keys/api_keys_of_every_account.steps.rs" => api_keys_of_every_account,
    "operations/accounts/passwords/ask_to_set_password.steps.rs" => ask_to_set_password,
    "operations/accounts/api_keys/change_api_key_limits.steps.rs" => change_api_key_limits,
    "operations/accounts/email_address/change_email_address.steps.rs" => change_email_address,
    "operations/accounts/profile/change_name.steps.rs" => change_name,
    "operations/accounts/passwords/change_password.steps.rs" => change_password,
    "operations/accounts/registering/confirm_email_address.steps.rs" => confirm_email_address,
    "operations/accounts/api_keys/create_api_key.steps.rs" => create_api_key,
    "operations/accounts/forgetting/forget_account.steps.rs" => forget_account,
    "operations/accounts/api_keys/identify_api_key.steps.rs" => identify_api_key,
    "operations/accounts/registering/register_account.steps.rs" => register_account,
    "operations/accounts/roles/remove_role.steps.rs" => remove_role,
    "operations/accounts/registering/report_unreachable_service.steps.rs" => report_unreachable_service,
    "operations/accounts/passwords/reset_password.steps.rs" => reset_password,
    "operations/accounts/api_keys/revoke_api_key.steps.rs" => revoke_api_key,
    "operations/accounts/registering/send_confirmation_link_again.steps.rs" => send_confirmation_link_again,
    "operations/accounts/passwords/set_new_password.steps.rs" => set_new_password,
    "operations/accounts/signing_in/sign_in.steps.rs" => sign_in,
    "operations/accounts/signing_in/sign_in_with_google.steps.rs" => sign_in_with_google,
    "operations/accounts/signing_in/signed_in_account.steps.rs" => signed_in_account,
    "operations/accounts/registering/what_a_confirmation_link_is_worth.steps.rs" => what_a_confirmation_link_is_worth,
    "operations/accounts/forgetting/what_a_forgetting_link_is_worth.steps.rs" => what_a_forgetting_link_is_worth,
    "operations/accounts/passwords/what_a_set_new_password_link_is_worth.steps.rs" => what_a_set_new_password_link_is_worth,
    "operations/commentaries/add_comment.steps.rs" => add_comment,
    "operations/commentaries/delete_comment.steps.rs" => delete_comment,
    "operations/commentaries/edit_comment.steps.rs" => edit_comment,
    "operations/competitions/add_game.steps.rs" => add_game,
    "operations/competitions/archive_game.steps.rs" => archive_game,
    "operations/competitions/change_carry_forward.steps.rs" => change_carry_forward,
    "operations/competitions/correct_game.steps.rs" => correct_game,
    "operations/competitions/enter_player.steps.rs" => enter_player,
    "operations/competitions/enter_players.steps.rs" => enter_players,
    "operations/competitions/games_of_competition.steps.rs" => games_of_competition,
    "operations/competitions/move_competition_player.steps.rs" => move_competition_player,
    "operations/competitions/move_game.steps.rs" => move_game,
    "operations/competitions/players_of_competition.steps.rs" => players_of_competition,
    "operations/competitions/players_of_test.steps.rs" => players_of_test,
    "operations/competitions/remove_player.steps.rs" => remove_player,
    "operations/competitions/restore_game.steps.rs" => restore_game,
    "operations/competitions/reverse_game_withdrawal.steps.rs" => reverse_game_withdrawal,
    "operations/competitions/withdraw_game.steps.rs" => withdraw_game,
    "operations/competitions/withdraw_player.steps.rs" => withdraw_player,
    "operations/emergency/ask_for_emergency_access.steps.rs" => ask_for_emergency_access,
    "operations/emergency/when_emergency_access_may_be_asked_again.steps.rs" => when_emergency_access_may_be_asked_again,
    "operations/logs/log_entries.steps.rs" => log_entries,
    "operations/tournaments/its_competitions/add_block.steps.rs" => add_block,
    "operations/tournaments/its_competitions/add_knockout.steps.rs" => add_knockout,
    "operations/tournaments/its_competitions/add_losers_knockout.steps.rs" => add_losers_knockout,
    "operations/tournaments/its_people/add_manager.steps.rs" => add_manager,
    "operations/tournaments/its_notes/add_manager_note.steps.rs" => add_manager_note,
    "operations/tournaments/its_players/add_pair.steps.rs" => add_pair,
    "operations/tournaments/its_players/add_player.steps.rs" => add_player,
    "operations/tournaments/its_players/add_players.steps.rs" => add_players,
    "operations/tournaments/its_people/add_scorer.steps.rs" => add_scorer,
    "operations/tournaments/its_competitions/add_swiss.steps.rs" => add_swiss,
    "operations/tournaments/its_teams/add_team.steps.rs" => add_team,
    "operations/tournaments/its_teams/add_team_player.steps.rs" => add_team_player,
    "operations/tournaments/its_competitions/add_test.steps.rs" => add_test,
    "operations/tournaments/websites/addresses_of_website.steps.rs" => addresses_of_website,
    "operations/tournaments/itself/administrators.steps.rs" => administrators,
    "operations/tournaments/anonymising/anonymise_players.steps.rs" => anonymise_players,
    "operations/tournaments/anonymising/anonymisings_done.steps.rs" => anonymisings_done,
    "operations/tournaments/its_competitions/archive_competition.steps.rs" => archive_competition,
    "operations/tournaments/its_players/archive_player.steps.rs" => archive_player,
    "operations/tournaments/its_teams/archive_team.steps.rs" => archive_team,
    "operations/tournaments/its_teams/archive_team_player.steps.rs" => archive_team_player,
    "operations/tournaments/itself/archive_tournament.steps.rs" => archive_tournament,
    "operations/tournaments/its_commentaries/change_commentary_title.steps.rs" => change_commentary_title,
    "operations/tournaments/its_competitions/change_competition_kind.steps.rs" => change_competition_kind,
    "operations/tournaments/its_players/change_player_world_ranking_name.steps.rs" => change_player_world_ranking_name,
    "operations/tournaments/its_teams/change_team_player_world_ranking_name.steps.rs" => change_team_player_world_ranking_name,
    "operations/tournaments/websites/competition_names_of_website.steps.rs" => competition_names_of_website,
    "operations/tournaments/for_apps/competition_of_tournament_for_apps.steps.rs" => competition_of_tournament_for_apps,
    "operations/tournaments/public_pages/competition_page.steps.rs" => competition_page,
    "operations/tournaments/its_competitions/competitions_of_tournament.steps.rs" => competitions_of_tournament,
    "operations/tournaments/itself/create_tournament.steps.rs" => create_tournament,
    "operations/tournaments/its_notes/delete_manager_note.steps.rs" => delete_manager_note,
    "operations/tournaments/itself/delete_tournament.steps.rs" => delete_tournament,
    "operations/tournaments/its_notes/edit_manager_note.steps.rs" => edit_manager_note,
    "operations/tournaments/itself/events_of_tournament.steps.rs" => events_of_tournament,
    "operations/tournaments/for_apps/games_for_apps.steps.rs" => games_for_apps,
    "operations/tournaments/its_competitions/games_of_tournament.steps.rs" => games_of_tournament,
    "operations/tournaments/its_notes/manager_note_to_edit.steps.rs" => manager_note_to_edit,
    "operations/tournaments/its_notes/manager_notes_of_tournament.steps.rs" => manager_notes_of_tournament,
    "operations/tournaments/its_people/managers_of_tournament.steps.rs" => managers_of_tournament,
    "operations/tournaments/its_competitions/move_competition.steps.rs" => move_competition,
    "operations/tournaments/its_players/move_player.steps.rs" => move_player,
    "operations/tournaments/its_teams/move_team.steps.rs" => move_team,
    "operations/tournaments/its_teams/move_team_player.steps.rs" => move_team_player,
    "operations/tournaments/websites/player_of_website.steps.rs" => player_of_website,
    "operations/tournaments/for_apps/players_for_apps.steps.rs" => players_for_apps,
    "operations/tournaments/its_teams/players_of_team.steps.rs" => players_of_team,
    "operations/tournaments/its_players/players_of_tournament.steps.rs" => players_of_tournament,
    "operations/tournaments/anonymising/players_to_anonymise.steps.rs" => players_to_anonymise,
    "operations/tournaments/public_pages/public_block_of_tournament/public_block_of_tournament.steps.rs" => public_block_of_tournament,
    "operations/tournaments/public_pages/public_commentaries_of_tournament.steps.rs" => public_commentaries_of_tournament,
    "operations/tournaments/public_pages/public_commentary_of_tournament.steps.rs" => public_commentary_of_tournament,
    "operations/tournaments/public_pages/public_group_of_tournament.steps.rs" => public_group_of_tournament,
    "operations/tournaments/public_pages/public_knockout_of_tournament.steps.rs" => public_knockout_of_tournament,
    "operations/tournaments/public_pages/public_manager_note_of_tournament.steps.rs" => public_manager_note_of_tournament,
    "operations/tournaments/public_pages/public_manager_notes_of_tournament.steps.rs" => public_manager_notes_of_tournament,
    "operations/tournaments/public_pages/public_player_of_tournament.steps.rs" => public_player_of_tournament,
    "operations/tournaments/public_pages/public_players_of_tournament.steps.rs" => public_players_of_tournament,
    "operations/tournaments/public_pages/public_rankings_of_tournament.steps.rs" => public_rankings_of_tournament,
    "operations/tournaments/public_pages/public_swiss_of_tournament.steps.rs" => public_swiss_of_tournament,
    "operations/tournaments/public_pages/public_team_summary_of_tournament.steps.rs" => public_team_summary_of_tournament,
    "operations/tournaments/public_pages/public_test_of_tournament.steps.rs" => public_test_of_tournament,
    "operations/tournaments/websites/recent_results.steps.rs" => recent_results,
    "operations/tournaments/its_people/remove_manager.steps.rs" => remove_manager,
    "operations/tournaments/itself/remove_notable_status.steps.rs" => remove_notable_status,
    "operations/tournaments/its_people/remove_scorer.steps.rs" => remove_scorer,
    "operations/tournaments/its_players/representing_matching.steps.rs" => representing_matching,
    "operations/tournaments/its_competitions/restore_competition.steps.rs" => restore_competition,
    "operations/tournaments/its_players/restore_player.steps.rs" => restore_player,
    "operations/tournaments/its_teams/restore_team.steps.rs" => restore_team,
    "operations/tournaments/its_teams/restore_team_player.steps.rs" => restore_team_player,
    "operations/tournaments/itself/restore_tournament.steps.rs" => restore_tournament,
    "operations/tournaments/its_people/scorers_of_tournament.steps.rs" => scorers_of_tournament,
    "operations/tournaments/websites/search.steps.rs" => search,
    "operations/tournaments/websites/search_players_of_website.steps.rs" => search_players_of_website,
    "operations/tournaments/for_apps/standings_for_apps.steps.rs" => standings_for_apps,
    "operations/tournaments/its_commentaries/start_commentary.steps.rs" => start_commentary,
    "operations/tournaments/public_pages/team_page.steps.rs" => team_page,
    "operations/tournaments/its_teams/teams_of_tournament.steps.rs" => teams_of_tournament,
    "operations/tournaments/itself/tournament_fingerprints.steps.rs" => tournament_fingerprints,
    "operations/tournaments/for_apps/tournament_for_apps.steps.rs" => tournament_for_apps,
    "operations/tournaments/websites/tournament_names_of_website.steps.rs" => tournament_names_of_website,
    "operations/tournaments/public_pages/tournament_page.steps.rs" => tournament_page,
    "operations/tournaments/itself/tournament_to_change.steps.rs" => tournament_to_change,
    "operations/tournaments/itself/tournament_years.steps.rs" => tournament_years,
    "operations/tournaments/itself/tournament_years_of_account.steps.rs" => tournament_years_of_account,
    "operations/tournaments/itself/tournaments_archived.steps.rs" => tournaments_archived,
    "operations/tournaments/websites/tournaments_at_addresses.steps.rs" => tournaments_at_addresses,
    "operations/tournaments/itself/tournaments_changed_year.steps.rs" => tournaments_changed_year,
    "operations/tournaments/for_apps/tournaments_for_apps.steps.rs" => tournaments_for_apps,
    "operations/tournaments/websites/tournaments_in_days.steps.rs" => tournaments_in_days,
    "operations/tournaments/websites/tournaments_in_year.steps.rs" => tournaments_in_year,
    "operations/tournaments/websites/tournaments_named.steps.rs" => tournaments_named,
    "operations/tournaments/itself/tournaments_of_account.steps.rs" => tournaments_of_account,
    "operations/tournaments/websites/upcoming_tournaments.steps.rs" => upcoming_tournaments,
    "operations/tournaments/its_competitions/update_block.steps.rs" => update_block,
    "operations/tournaments/its_competitions/update_knockout.steps.rs" => update_knockout,
    "operations/tournaments/its_players/update_player.steps.rs" => update_player,
    "operations/tournaments/its_competitions/update_swiss.steps.rs" => update_swiss,
    "operations/tournaments/its_teams/update_team.steps.rs" => update_team,
    "operations/tournaments/its_teams/update_team_player.steps.rs" => update_team_player,
    "operations/tournaments/its_competitions/update_test.steps.rs" => update_test,
    "operations/tournaments/itself/update_tournament.steps.rs" => update_tournament,
    "operations/tournaments/itself/what_a_key_may_do_in_tournament.steps.rs" => what_a_key_may_do_in_tournament,
    "operations/world_rankings/import_world_ranking_players.steps.rs" => import_world_ranking_players,
    "operations/world_rankings/refresh_world_ranking_player_names.steps.rs" => refresh_world_ranking_player_names,
    "operations/world_rankings/tournaments_in_unlisted_countries.steps.rs" => tournaments_in_unlisted_countries,
    "operations/world_rankings/world_ranking_players_for_apps.steps.rs" => world_ranking_players_for_apps,
    "operations/world_rankings/world_ranking_players_matching.steps.rs" => world_ranking_players_matching,
    "ports/accounts/password_hasher.steps.rs" => password_hasher,
    "ports/accounts/password_reset_askings.steps.rs" => password_reset_askings,
    "projecting_event_store.steps.rs" => projecting_event_store,
    "ports/accounts/sessions.steps.rs" => sessions,
}

/// The steps files of specs/application that the application's own runner carries out, from
/// specs/application.
fn elsewhere() -> Vec<String> {
    runner::steps_of(
        &runner::root().join("specs/application/application.rs"),
        &runner::root().join("specs/application"),
    )
}

fn main() {
    let passed = runner::run(
        "application_over_postgres",
        "specs/application",
        &every(),
        &elsewhere(),
    );
    // Once every steps file's features are over, and not after each, since they all make their
    // scenarios' databases from the one template.
    RUNTIME.block_on(database::finish());
    if !passed {
        std::process::exit(1);
    }
}
