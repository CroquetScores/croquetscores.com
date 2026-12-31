//! The runner of the specs of the website alone: every feature under `specs/web`, carried out
//! against the site, started as a process of its own and known only by its address
//! (support/running/site.rs).
//!
//! Every step definition is loaded into this one runner: a feature uses steps defined beside
//! other features, so a runner to a feature would have to know which of the others each one leans
//! on.
//!
//! Run with `cargo test --test web` in `src/`, which builds the site's programs first. A feature,
//! or several, is named by a glob after `--`, as `-- --input 'specs/web/common/**/*.feature'`,
//! and a scenario by its name, as `-- --name 'its name'`; told neither, every feature is run.
//! `-- --shard 2/16` runs a sixteenth of the features, shared out by how long each takes, as CI's
//! shards each do.
//! Scenarios are run one at a time, since they share one site, which each tells to forget what the
//! last one left.

#![expect(
    clippy::unused_async,
    reason = "every step is async whether it waits on anything or not, since cucumber asks one \
              shape of them all"
)]

mod support;

#[path = "admin/administrator/accounts/accounts.steps.rs"]
mod admin_administrator_accounts_accounts;
#[path = "admin/administrator/anonymise_player/anonymise_player.steps.rs"]
mod admin_administrator_anonymise_player_anonymise_player;
#[path = "admin/administrator/api_keys/api_keys.steps.rs"]
mod admin_administrator_api_keys_api_keys;
#[path = "admin/administrator/countries/countries.steps.rs"]
mod admin_administrator_countries_countries;
#[path = "admin/administrator/database_status/database_status.steps.rs"]
mod admin_administrator_database_status_database_status;
#[path = "admin/administrator/import_world_ranking_players/import_world_ranking_players.steps.rs"]
mod admin_administrator_import_world_ranking_players_import_world_ranking_players;
#[path = "admin/administrator/logs/logs.steps.rs"]
mod admin_administrator_logs_logs;
#[path = "admin/administrator/notable_tournament/notable_tournament.steps.rs"]
mod admin_administrator_notable_tournament_notable_tournament;
#[path = "admin/app.steps.rs"]
mod admin_app;
#[path = "admin/(home)/admin.steps.rs"]
mod admin_home_admin;
#[path = "admin/(home)/tournaments/tournaments.steps.rs"]
mod admin_home_tournaments;
#[path = "admin/in_case_of_emergency/in_case_of_emergency.steps.rs"]
mod admin_in_case_of_emergency_in_case_of_emergency;
#[path = "admin/newer_build.steps.rs"]
mod admin_newer_build;
#[path = "admin/tournaments/new/new.steps.rs"]
mod admin_tournaments_new_new;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/modal_dialogs/add_players/add_players.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_modal_dialogs_add_players_add_players;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/modal_dialogs/carry_forward/carry_forward.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_modal_dialogs_carry_forward_carry_forward;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/modal_dialogs/score_modal_dialog/score_modal_dialog.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_modal_dialogs_score_modal_dialog;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/tabs/losers/losers_tab.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_tabs_losers_losers_tab;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/tabs/players/competition_players_tab.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/tabs/scores/scores_tab.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_tabs_scores_scores_tab;
#[path = "admin/{year}/{sport}/{slug}/competitions/{competition_slug}/view/view.steps.rs"]
mod admin_year_sport_slug_competitions_competition_slug_view_view;
#[path = "admin/{year}/{sport}/{slug}/edit/edit.steps.rs"]
mod admin_year_sport_slug_edit_edit;
#[path = "admin/{year}/{sport}/{slug}/events/events.steps.rs"]
mod admin_year_sport_slug_events_events;
#[path = "admin/{year}/{sport}/{slug}/teams/{team_slug}/view/view.steps.rs"]
mod admin_year_sport_slug_teams_team_slug_view_view;
#[path = "admin/{year}/{sport}/{slug}/tests/{test_slug}/view/modal_dialogs/test_score/test_score.steps.rs"]
mod admin_year_sport_slug_tests_test_slug_view_modal_dialogs_test_score_test_score;
#[path = "admin/{year}/{sport}/{slug}/tests/{test_slug}/view/view.steps.rs"]
mod admin_year_sport_slug_tests_test_slug_view_view;
#[path = "admin/{year}/{sport}/{slug}/tournament_sections.steps.rs"]
mod admin_year_sport_slug_tournament_sections;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/competition/competition.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_competition_competition;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/delete/delete.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_delete_delete;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/pair/pair.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_pair_pair;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/player/player.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_player_player;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/players/players.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_players_players;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/team/team.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_team_team;
#[path = "admin/{year}/{sport}/{slug}/view/modal_dialogs/test/test.steps.rs"]
mod admin_year_sport_slug_view_modal_dialogs_test_test;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/competitions/competitions_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_competitions_competitions_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/managers/managers_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_managers_managers_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/notes/note_panel.steps.rs"]
mod admin_year_sport_slug_view_tabs_notes_note_panel;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/notes/notes_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_notes_notes_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/players/players_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_players_players_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/rankings/rankings_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_rankings_rankings_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/teams/teams_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_teams_teams_tab;
#[path = "admin/{year}/{sport}/{slug}/view/tabs/tests/tests_tab.steps.rs"]
mod admin_year_sport_slug_view_tabs_tests_tests_tab;
#[path = "admin/{year}/{sport}/{slug}/view/view.steps.rs"]
mod admin_year_sport_slug_view_view;
#[path = "api/site/administrator_actions/administrator_actions.steps.rs"]
mod api_site_administrator_actions_administrator_actions;
#[path = "api/site/administrator/administrator.steps.rs"]
mod api_site_administrator_administrator;
#[path = "api/site/advantage/advantage.steps.rs"]
mod api_site_advantage_advantage;
#[path = "api/site/advantage/advantage_games.steps.rs"]
mod api_site_advantage_advantage_games;
#[path = "api/site/advantage/api_scene.rs"]
mod api_site_advantage_api_scene;
#[path = "api/site/as_caller.rs"]
mod api_site_as_caller;
#[path = "api/site/competition_players/competition_players.steps.rs"]
mod api_site_competition_players_competition_players;
#[path = "api/site/competitions/competitions.steps.rs"]
mod api_site_competitions_competitions;
#[path = "api/site/help_search.steps.rs"]
mod api_site_help_search;
#[path = "api/site/tournament_at_address/tournament_at_address.steps.rs"]
mod api_site_tournament_at_address_tournament_at_address;
#[path = "api/site/tournament_people/tournament_people.steps.rs"]
mod api_site_tournament_people_tournament_people;
#[path = "api/site/tournament_players/tournament_players.steps.rs"]
mod api_site_tournament_players_tournament_players;
#[path = "api/site/tournament_teams/tournament_teams.steps.rs"]
mod api_site_tournament_teams_tournament_teams;
#[path = "api/v1/ac/world_ranking_player_games/world_ranking_player_games.steps.rs"]
mod api_v1_ac_world_ranking_player_games_world_ranking_player_games;
#[path = "api/v1/ac/world_ranking_players/world_ranking_players.steps.rs"]
mod api_v1_ac_world_ranking_players_world_ranking_players;
#[path = "api/v1/add_competition/add_competition.steps.rs"]
mod api_v1_add_competition_add_competition;
#[path = "api/v1/api_of_apps.rs"]
mod api_v1_api_of_apps;
#[path = "api/v1/archived/archived.steps.rs"]
mod api_v1_archived_archived;
#[path = "api/v1/changed_year/changed_year.steps.rs"]
mod api_v1_changed_year_changed_year;
#[path = "api/v1/competition_actions/competition_actions.steps.rs"]
mod api_v1_competition_actions_competition_actions;
#[path = "api/v1/competition_changes/competition_changes.steps.rs"]
mod api_v1_competition_changes_competition_changes;
#[path = "api/v1/competition/competition.steps.rs"]
mod api_v1_competition_competition;
#[path = "api/v1/competition_game_actions/competition_game_actions.steps.rs"]
mod api_v1_competition_game_actions_competition_game_actions;
#[path = "api/v1/competition_games/competition_games.steps.rs"]
mod api_v1_competition_games_competition_games;
#[path = "api/v1/competition_player_actions/competition_player_actions.steps.rs"]
mod api_v1_competition_player_actions_competition_player_actions;
#[path = "api/v1/competition_players/competition_players.steps.rs"]
mod api_v1_competition_players_competition_players;
#[path = "api/v1/countries/countries.steps.rs"]
mod api_v1_countries_countries;
#[path = "api/v1/create_tournament/create_tournament.steps.rs"]
mod api_v1_create_tournament_create_tournament;
#[path = "api/v1/errors/errors.steps.rs"]
mod api_v1_errors_errors;
#[path = "api/v1/formats/formats.steps.rs"]
mod api_v1_formats_formats;
#[path = "api/v1/gc/world_ranking_player_games/world_ranking_player_games.steps.rs"]
mod api_v1_gc_world_ranking_player_games_world_ranking_player_games;
#[path = "api/v1/gc/world_ranking_players/world_ranking_players.steps.rs"]
mod api_v1_gc_world_ranking_players_world_ranking_players;
#[path = "api/v1/manager_notes/manager_notes.steps.rs"]
mod api_v1_manager_notes_manager_notes;
#[path = "api/v1/moved_from_v0/moved_from_v0.steps.rs"]
mod api_v1_moved_from_v0_moved_from_v0;
#[path = "api/v1/my_tournaments/my_tournaments.steps.rs"]
mod api_v1_my_tournaments_my_tournaments;
#[path = "api/v1/permissions/permissions.steps.rs"]
mod api_v1_permissions_permissions;
#[path = "api/v1/rate_limit/day_with_no_key.steps.rs"]
mod api_v1_rate_limit_day_with_no_key;
#[path = "api/v1/rate_limit/rate_limit.steps.rs"]
mod api_v1_rate_limit_rate_limit;
#[path = "api/v1/read_models_only/read_models_only.steps.rs"]
mod api_v1_read_models_only_read_models_only;
#[path = "api/v1/sports/sports.steps.rs"]
mod api_v1_sports_sports;
#[path = "api/v1/team_actions/team_actions.steps.rs"]
mod api_v1_team_actions_team_actions;
#[path = "api/v1/team_player_actions/team_player_actions.steps.rs"]
mod api_v1_team_player_actions_team_player_actions;
#[path = "api/v1/teams_corrected/teams_corrected.steps.rs"]
mod api_v1_teams_corrected_teams_corrected;
#[path = "api/v1/tournament_actions/tournament_actions.steps.rs"]
mod api_v1_tournament_actions_tournament_actions;
#[path = "api/v1/tournament_details/tournament_details.steps.rs"]
mod api_v1_tournament_details_tournament_details;
#[path = "api/v1/tournament_people/tournament_people.steps.rs"]
mod api_v1_tournament_people_tournament_people;
#[path = "api/v1/tournament_player_actions/tournament_player_actions.steps.rs"]
mod api_v1_tournament_player_actions_tournament_player_actions;
#[path = "api/v1/tournament_players/tournament_players.steps.rs"]
mod api_v1_tournament_players_tournament_players;
#[path = "api/v1/tournament_teams/tournament_teams.steps.rs"]
mod api_v1_tournament_teams_tournament_teams;
#[path = "api/v1/tournament_tests/tournament_tests.steps.rs"]
mod api_v1_tournament_tests_tournament_tests;
#[path = "api/v1/tournament/tournament.steps.rs"]
mod api_v1_tournament_tournament;
#[path = "api/v1/tournaments/tournaments.steps.rs"]
mod api_v1_tournaments_tournaments;
#[path = "api/v1/writer/writer.steps.rs"]
mod api_v1_writer_writer;
#[path = "auth/google/google.steps.rs"]
mod auth_google_google;
#[path = "auth/signing_in_with_google/signing_in_with_google.steps.rs"]
mod auth_signing_in_with_google_signing_in_with_google;
#[path = "common/account_menu/account_menu.steps.rs"]
mod common_account_menu_account_menu;
#[path = "common/anonymous_limit/anonymous_limit.steps.rs"]
mod common_anonymous_limit_anonymous_limit;
#[path = "common/canonical_link/canonical_link.steps.rs"]
mod common_canonical_link_canonical_link;
#[path = "common/cross_site/cross_site.steps.rs"]
mod common_cross_site_cross_site;
#[path = "common/database_unavailable/database_unavailable.steps.rs"]
mod common_database_unavailable_database_unavailable;
#[path = "common/dialog/dialog.steps.rs"]
mod common_dialog_dialog;
#[path = "common/errors/errors.steps.rs"]
mod common_errors_errors;
#[path = "common/help_home_screen/help_home_screen.steps.rs"]
mod common_help_home_screen_help_home_screen;
#[path = "common/help_home_screen/home_screen_link.steps.rs"]
mod common_help_home_screen_home_screen_link;
#[path = "common/help_pages/help_pages.steps.rs"]
mod common_help_pages_help_pages;
#[path = "common/language/language.steps.rs"]
mod common_language_language;
#[path = "common/layout/layout.steps.rs"]
mod common_layout_layout;
#[path = "common/maintenance/maintenance.steps.rs"]
mod common_maintenance_maintenance;
#[path = "common/page_description/page_description.steps.rs"]
mod common_page_description_page_description;
#[path = "common/remembered_sorting/remembered_sorting.steps.rs"]
mod common_remembered_sorting_remembered_sorting;
#[path = "common/search_engines/search_engines.steps.rs"]
mod common_search_engines_search_engines;
#[path = "common/security_headers/security_headers.steps.rs"]
mod common_security_headers_security_headers;
#[path = "common/security_txt/security_txt.steps.rs"]
mod common_security_txt_security_txt;
#[path = "common/sent_once/sent_once.steps.rs"]
mod common_sent_once_sent_once;
#[path = "common/session/session.steps.rs"]
mod common_session_session;
#[path = "common/site_fit_for_production/site_fit_for_production.steps.rs"]
mod common_site_fit_for_production_site_fit_for_production;
#[path = "common/sitemap/sitemap.steps.rs"]
mod common_sitemap_sitemap;
#[path = "common/static_files/static_files.steps.rs"]
mod common_static_files_static_files;
#[path = "common/text_size/text_size.steps.rs"]
mod common_text_size_text_size;
#[path = "common/trusted_proxy/trusted_proxy.steps.rs"]
mod common_trusted_proxy_trusted_proxy;
#[path = "common/unknown_host/unknown_host.steps.rs"]
mod common_unknown_host_unknown_host;
#[path = "common/visited_tournaments/visited_tournaments.steps.rs"]
mod common_visited_tournaments_visited_tournaments;
#[path = "common/web_app_manifest/web_app_manifest.steps.rs"]
mod common_web_app_manifest_web_app_manifest;
#[path = "common/whats_new/whats_new.steps.rs"]
mod common_whats_new_whats_new;
#[path = "help_screenshots/help_screenshots.steps.rs"]
mod help_screenshots_help_screenshots;
#[path = "public/accounts/api_keys/api_keys.steps.rs"]
mod public_api_keys_api_keys;
#[path = "public/tournaments/block/block.steps.rs"]
mod public_block_block;
#[path = "public/tournaments/block_summary/block_summary.steps.rs"]
mod public_block_summary_block_summary;
#[path = "public/tournaments/change_commentary_title/change_commentary_title.steps.rs"]
mod public_change_commentary_title_change_commentary_title;
#[path = "public/accounts/change_email_address/change_email_address.steps.rs"]
mod public_change_email_address_change_email_address;
#[path = "public/accounts/change_name/change_name.steps.rs"]
mod public_change_name_change_name;
#[path = "public/accounts/change_password/change_password.steps.rs"]
mod public_change_password_change_password;
#[path = "public/tournaments/commentaries/commentaries.steps.rs"]
mod public_commentaries_commentaries;
#[path = "public/tournaments/commentary/commentary.steps.rs"]
mod public_commentary_commentary;
#[path = "public/tournaments/competition_print/competition_print.steps.rs"]
mod public_competition_print_competition_print;
#[path = "public/accounts/confirm_email_address/confirm_email_address.steps.rs"]
mod public_confirm_email_address_confirm_email_address;
#[path = "public/site_pages/data_deletion_policy/data_deletion_policy.steps.rs"]
mod public_data_deletion_policy_data_deletion_policy;
#[path = "public/tournaments/edit_comment/edit_comment.steps.rs"]
mod public_edit_comment_edit_comment;
#[path = "public/accounts/forget_account/forget_account.steps.rs"]
mod public_forget_account_forget_account;
#[path = "public/accounts/forgot_password/forgot_password.steps.rs"]
mod public_forgot_password_forgot_password;
#[path = "public/tournaments/group/group.steps.rs"]
mod public_group_group;
#[path = "public/site_pages/help/help.steps.rs"]
mod public_help_help;
#[path = "public/site_pages/help_in_english/help_in_english.steps.rs"]
mod public_help_in_english_help_in_english;
#[path = "public/site_pages/help_landing_page/help_landing_page.steps.rs"]
mod public_help_landing_page_help_landing_page;
#[path = "public/lists/home/home.steps.rs"]
mod public_home_home;
#[path = "public/site_pages/java_script_required/java_script_required.steps.rs"]
mod public_java_script_required_java_script_required;
#[path = "public/tournaments/knockout/knockout.steps.rs"]
mod public_knockout_knockout;
#[path = "public/site_pages/navigation/navigation.steps.rs"]
mod public_navigation_navigation;
#[path = "public/accounts/new_confirmation_link/new_confirmation_link.steps.rs"]
mod public_new_confirmation_link_new_confirmation_link;
#[path = "public/tournaments/note/note.steps.rs"]
mod public_note_note;
#[path = "public/tournaments/notes/notes.steps.rs"]
mod public_notes_notes;
#[path = "public/tournaments/order_of_play/order_of_play.steps.rs"]
mod public_order_of_play_order_of_play;
#[path = "public/tournaments/player/player.steps.rs"]
mod public_player_player;
#[path = "public/tournaments/players/players.steps.rs"]
mod public_players_players;
#[path = "public/site_pages/privacy/privacy.steps.rs"]
mod public_privacy_privacy;
#[path = "public/accounts/profile/profile.steps.rs"]
mod public_profile_profile;
#[path = "public/tournaments/rankings/rankings.steps.rs"]
mod public_rankings_rankings;
#[path = "public/tournaments/rankings_text_file/rankings_text_file.steps.rs"]
mod public_rankings_text_file_rankings_text_file;
#[path = "public/tournaments/rankings/the_file.rs"]
mod public_rankings_the_file;
#[path = "public/tournaments/rankings_workbook/rankings_workbook.steps.rs"]
mod public_rankings_workbook_rankings_workbook;
#[path = "public/accounts/register/register.steps.rs"]
mod public_register_register;
#[path = "public/accounts/registrations_suspended/registrations_suspended.steps.rs"]
mod public_registrations_suspended_registrations_suspended;
#[path = "public/lists/search/search.steps.rs"]
mod public_search_search;
#[path = "public/accounts/set_password/set_password.steps.rs"]
mod public_set_password_set_password;
#[path = "public/accounts/sign_in/sign_in.steps.rs"]
mod public_sign_in_sign_in;
#[path = "public/tournaments/start_commentary/start_commentary.steps.rs"]
mod public_start_commentary_start_commentary;
#[path = "public/tournaments/swiss/swiss.steps.rs"]
mod public_swiss_swiss;
#[path = "public/tournaments/team_summary/team_summary.steps.rs"]
mod public_team_summary_team_summary;
#[path = "public/site_pages/terms_of_use/terms_of_use.steps.rs"]
mod public_terms_of_use_terms_of_use;
#[path = "public/tournaments/test/test.steps.rs"]
mod public_test_test;
#[path = "public/site_pages/theme/theme.steps.rs"]
mod public_theme_theme;
#[path = "public/tournaments/tournament/tournament.steps.rs"]
mod public_tournament_tournament;
#[path = "public/lists/tournaments_in_days/tournaments_in_days.steps.rs"]
mod public_tournaments_in_days_tournaments_in_days;
#[path = "public/lists/website_player/website_player.steps.rs"]
mod public_website_player_website_player;
#[path = "public/lists/website_players/website_players.steps.rs"]
mod public_website_players_website_players;
#[path = "public/site_pages/welcome/welcome.steps.rs"]
mod public_welcome_welcome;
#[path = "public/lists/year_months/year_months.steps.rs"]
mod public_year_months_year_months;
#[path = "public/lists/year_sport/year_sport.steps.rs"]
mod public_year_sport_year_sport;
#[path = "public/lists/year/year.steps.rs"]
mod public_year_year;
#[path = "public/lists/years_fitted/years_fitted.steps.rs"]
mod public_years_fitted_years_fitted;
#[path = "web.steps.rs"]
mod web_steps;

use cucumber::World as _;
use cucumber::WriterExt as _;
use support::world::WebWorld;

#[tokio::main]
async fn main() {
    // From the root of the repository, so that a feature named by `--input` is named by its path
    // from there, as it is everywhere else, and not from the folder of this crate, where Cargo
    // starts a runner.
    std::env::set_current_dir(support::running::site::root()).expect("the root of the repository");
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The browser and the site
    // are stopped first, whatever the run said: `main` returning with the browser open never
    // ends, and the site's database would be left behind.
    // A failed scenario is named again at the end, and kept among the reports, since by the end of
    // a long run what was said of it as it failed has gone from the terminal
    // (support/running/failures.rs).
    let writer = WebWorld::cucumber::<&str>()
        .with_writer(support::running::failures::Failures::new(
            cucumber::writer::Basic::stdout().summarized(),
        ))
        .with_parser(support::running::features::Features)
        .fail_on_skipped()
        .max_concurrent_scenarios(1)
        .before(|feature, rule, scenario, world| {
            Box::pin(async move {
                let with_browser =
                    support::browsing::browser::tagged(feature, rule, scenario, "browser");
                support::browsing::browser::before(world, with_browser).await;
            })
        })
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                support::browsing::browser::after(world).await;
            })
        })
        .run("specs/web")
        .await;
    support::running::hooks::after_all();
    support::browsing::browser::stop().await;
    support::running::site::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
