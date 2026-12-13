//! What the specs of the website alone share: the site started as a process, its test control,
//! the browser, the world every scenario holds, and the steps and helpers more than one feature
//! uses. Each module is the Rust of the file of `specs/web/support` named as it is, in Rust's
//! casing, except `http`, `hooks`, `features` and `network`, which the TypeScript harness has no
//! need of, and `ids`, `matching` and `page_reads`, which hold what the Rust steps each wrote for
//! themselves where Playwright for TypeScript or the TypeScript steps needed nothing written.
pub mod admin_steps;
pub mod answers;
pub mod browser;
pub mod buttons;
pub mod commentary_pages;
pub mod competitions;
pub mod control;
pub mod database_access;
pub mod dialog_fields;
pub mod evaluate_with;
pub mod fake_world_rankings;
pub mod features;
pub mod google_offer;
pub mod google_stand_in;
pub mod headers;
pub mod headings;
pub mod help_folders;
pub mod help_of_every_language;
pub mod hooks;
pub mod http;
pub mod icons;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod ids;
pub mod kept;
pub mod language;
pub mod languages;
pub mod layout_pieces;
pub mod links;
pub mod locale_bars;
pub mod looking;
pub mod marks;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod matching;
pub mod menu_link;
pub mod modal_dialog;
pub mod network;
pub mod new_marks;
pub mod ordinals;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod page_reads;
pub mod pages;
pub mod people;
pub mod placed;
pub mod plain_requests;
pub mod press_outside;
pub mod public_pages;
pub mod readers;
pub mod recaptcha;
pub mod request_ids;
pub mod route_hits;
pub mod server_error;
pub mod sessions;
pub mod site;
pub mod struck_through;
pub mod terms_box;
pub mod time;
pub mod tournament_lists;
pub mod tournament_page;
pub mod tournament_pages;
pub mod tournaments;
pub mod words;
pub mod world;
pub mod world_ranking_players;
pub mod years;
