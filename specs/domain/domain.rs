//! The runner of the domain's specs: every feature under `specs/domain`, each carried out by the
//! world of the steps file beside it, one steps file after another (`domain.feature`,
//! support/runner.rs). One program for them all and not one to each steps file, since each of
//! those was linked with all it stood on, and building and linking them was most of what a build
//! of the domain's specs did.
//!
//! Run with `cargo test --locked --test domain` in `src/`. A feature, or several, is named by a
//! glob from the root of the repository, as `-- --input 'specs/domain/text/*.feature'`, and a
//! scenario by its name, as `-- --name 'its name'`; told neither, every feature is carried out.

#[path = "support/runner.rs"]
mod runner;

/// What steps files share, loaded once for them all: a file loaded as a module by each steps file
/// that uses it would be built once for each.
mod support {
    #[path = "aggregate_features.rs"]
    pub mod aggregate_features;
    #[path = "aggregate_steps.rs"]
    pub mod aggregate_steps;
    #[path = "doc_string_as_written.rs"]
    pub mod doc_string_as_written;
    #[path = "id_steps.rs"]
    pub mod id_steps;
    #[path = "in_order.rs"]
    pub mod in_order;
    #[path = "lookup.rs"]
    pub mod lookup;
    #[path = "made_or_refused.rs"]
    pub mod made_or_refused;
    #[path = "offered_on_sites.rs"]
    pub mod offered_on_sites;
    #[path = "unescape.rs"]
    pub mod unescape;
    #[path = "value_objects_made.rs"]
    pub mod value_objects_made;
}

#[path = "accounts/account/account.steps.rs"]
mod account;
#[path = "accounts/account/id.steps.rs"]
mod account_id;
#[path = "aggregate_root.steps.rs"]
mod aggregate_root;
#[path = "anonymisings/anonymising/record/record.steps.rs"]
mod anonymising_record;
#[path = "accounts/account/api_key_id.steps.rs"]
mod api_key_id;
#[path = "accounts/value_objects/api_key_label.steps.rs"]
mod api_key_label;
#[path = "accounts/value_objects/api_key_limits.steps.rs"]
mod api_key_limits;
#[path = "accounts/value_objects/api_key_scope.steps.rs"]
mod api_key_scope;
#[path = "tournaments/value_objects/best_of.steps.rs"]
mod best_of;
#[path = "tournaments/competition/value_objects/carry_forward.steps.rs"]
mod carry_forward;
#[path = "text/characters_in.steps.rs"]
mod characters_in;
#[path = "tournaments/commentary/comment_id.steps.rs"]
mod comment_id;
#[path = "tournaments/value_objects/comment_text.steps.rs"]
mod comment_text;
#[path = "tournaments/commentary/commentary.steps.rs"]
mod commentary;
#[path = "tournaments/commentary/id.steps.rs"]
mod commentary_id;
#[path = "tournaments/value_objects/commentary_title.steps.rs"]
mod commentary_title;
#[path = "tournaments/competition/competition.steps.rs"]
mod competition;
#[path = "tournaments/competition/id.steps.rs"]
mod competition_id;
#[path = "tournaments/value_objects/competition_name.steps.rs"]
mod competition_name;
#[path = "tournaments/tournament/competition_reference.steps.rs"]
mod competition_reference;
#[path = "tournaments/value_objects/countries.steps.rs"]
mod countries;
#[path = "tournaments/value_objects/country.steps.rs"]
mod country;
#[path = "domain.steps.rs"]
mod domain_steps;
#[path = "accounts/value_objects/email_address.steps.rs"]
mod email_address;
#[path = "events/events.steps.rs"]
mod events;
#[path = "tournaments/value_objects/expected_matches.steps.rs"]
mod expected_matches;
#[path = "tournaments/value_objects/flag.steps.rs"]
mod flag;
#[path = "tournaments/value_objects/flags.steps.rs"]
mod flags;
#[path = "accounts/forgotten_account.steps.rs"]
mod forgotten_account;
#[path = "tournaments/free_slugs.steps.rs"]
mod free_slugs;
#[path = "id.steps.rs"]
mod id;
#[path = "tournaments/value_objects/knockout_draw.steps.rs"]
mod knockout_draw;
#[path = "tournaments/manager_note/manager_note.steps.rs"]
mod manager_note;
#[path = "tournaments/value_objects/manager_note_description.steps.rs"]
mod manager_note_description;
#[path = "tournaments/manager_note/id.steps.rs"]
mod manager_note_id;
#[path = "tournaments/value_objects/manager_note_title.steps.rs"]
mod manager_note_title;
#[path = "tournaments/orders.steps.rs"]
mod orders;
#[path = "tournaments/value_objects/pair_name.steps.rs"]
mod pair_name;
#[path = "tournaments/value_objects/pair_representing.steps.rs"]
mod pair_representing;
#[path = "accounts/value_objects/password.steps.rs"]
mod password;
#[path = "accounts/value_objects/person_name.steps.rs"]
mod person_name;
#[path = "read_only_date.steps.rs"]
mod read_only_date;
#[path = "refused.steps.rs"]
mod refused;
#[path = "tournaments/value_objects/region.steps.rs"]
mod region;
#[path = "accounts/value_objects/role.steps.rs"]
mod role;
#[path = "tournaments/value_objects/rounds.steps.rs"]
mod rounds;
#[path = "tournaments/competition/value_objects/score.steps.rs"]
mod score;
#[path = "tournaments/competition/value_objects/scoring_fraction.steps.rs"]
mod scoring_fraction;
#[path = "text/slug.steps.rs"]
mod slug;
#[path = "tournaments/value_objects/sport.steps.rs"]
mod sport;
#[path = "tournaments/value_objects/sports.steps.rs"]
mod sports;
#[path = "tournaments/team.steps.rs"]
mod team;
#[path = "tournaments/team/id.steps.rs"]
mod team_id;
#[path = "tournaments/value_objects/team_name.steps.rs"]
mod team_name;
#[path = "tournaments/team_player.steps.rs"]
mod team_player;
#[path = "tournaments/team_player/id.steps.rs"]
mod team_player_id;
#[path = "tournaments/value_objects/team_short_name.steps.rs"]
mod team_short_name;
#[path = "tournaments/value_objects/test_group.steps.rs"]
mod test_group;
#[path = "tournaments/value_objects/tie_break.steps.rs"]
mod tie_break;
#[path = "tournaments/tournament/tournament.steps.rs"]
mod tournament;
#[path = "tournaments/value_objects/tournament_address.steps.rs"]
mod tournament_address;
#[path = "tournaments/value_objects/tournament_filter.steps.rs"]
mod tournament_filter;
#[path = "tournaments/value_objects/tournament_format.steps.rs"]
mod tournament_format;
#[path = "tournaments/value_objects/tournament_formats.steps.rs"]
mod tournament_formats;
#[path = "tournaments/tournament/id.steps.rs"]
mod tournament_id;
#[path = "tournaments/value_objects/tournament_name.steps.rs"]
mod tournament_name;
#[path = "tournaments/tournament_player.steps.rs"]
mod tournament_player;
#[path = "tournaments/tournament_player/id.steps.rs"]
mod tournament_player_id;
#[path = "tournaments/value_objects/tournament_subtitle.steps.rs"]
mod tournament_subtitle;
#[path = "text/trim.steps.rs"]
mod trim;
#[path = "validation.steps.rs"]
mod validation;
#[path = "tournaments/value_objects/website.steps.rs"]
mod website;
#[path = "text/without_html.steps.rs"]
mod without_html;
#[path = "tournaments/value_objects/world_ranking_name.steps.rs"]
mod world_ranking_name;

/// Lists every steps file, by its path from specs/domain, with what it carries out. The modules
/// are declared above as plain items and not by this, since rustfmt does not format a module a
/// macro declares. A steps file declared and not listed, or listed by a path that is not its own,
/// is one the runner does not carry out, which fails the run before anything is run.
macro_rules! every {
    ($($steps:literal => $module:ident,)*) => {
        /// Every steps file, from specs/domain, with what it carries out.
        fn every() -> Vec<(&'static str, runner::Carried)> {
            vec![$(($steps, $module::carried_out()),)*]
        }
    };
}

every! {
    "accounts/account/account.steps.rs" => account,
    "accounts/account/api_key_id.steps.rs" => api_key_id,
    "accounts/account/id.steps.rs" => account_id,
    "accounts/forgotten_account.steps.rs" => forgotten_account,
    "accounts/value_objects/api_key_label.steps.rs" => api_key_label,
    "accounts/value_objects/api_key_limits.steps.rs" => api_key_limits,
    "accounts/value_objects/api_key_scope.steps.rs" => api_key_scope,
    "accounts/value_objects/email_address.steps.rs" => email_address,
    "accounts/value_objects/password.steps.rs" => password,
    "accounts/value_objects/person_name.steps.rs" => person_name,
    "accounts/value_objects/role.steps.rs" => role,
    "aggregate_root.steps.rs" => aggregate_root,
    "anonymisings/anonymising/record/record.steps.rs" => anonymising_record,
    "events/events.steps.rs" => events,
    "id.steps.rs" => id,
    "read_only_date.steps.rs" => read_only_date,
    "refused.steps.rs" => refused,
    "text/characters_in.steps.rs" => characters_in,
    "text/slug.steps.rs" => slug,
    "text/trim.steps.rs" => trim,
    "text/without_html.steps.rs" => without_html,
    "tournaments/commentary/comment_id.steps.rs" => comment_id,
    "tournaments/commentary/commentary.steps.rs" => commentary,
    "tournaments/commentary/id.steps.rs" => commentary_id,
    "tournaments/competition/competition.steps.rs" => competition,
    "tournaments/competition/id.steps.rs" => competition_id,
    "tournaments/competition/value_objects/carry_forward.steps.rs" => carry_forward,
    "tournaments/competition/value_objects/score.steps.rs" => score,
    "tournaments/competition/value_objects/scoring_fraction.steps.rs" => scoring_fraction,
    "tournaments/free_slugs.steps.rs" => free_slugs,
    "tournaments/manager_note/id.steps.rs" => manager_note_id,
    "tournaments/manager_note/manager_note.steps.rs" => manager_note,
    "tournaments/orders.steps.rs" => orders,
    "tournaments/team.steps.rs" => team,
    "tournaments/team/id.steps.rs" => team_id,
    "tournaments/team_player.steps.rs" => team_player,
    "tournaments/team_player/id.steps.rs" => team_player_id,
    "tournaments/tournament/competition_reference.steps.rs" => competition_reference,
    "tournaments/tournament/id.steps.rs" => tournament_id,
    "tournaments/tournament/tournament.steps.rs" => tournament,
    "tournaments/tournament_player.steps.rs" => tournament_player,
    "tournaments/tournament_player/id.steps.rs" => tournament_player_id,
    "tournaments/value_objects/best_of.steps.rs" => best_of,
    "tournaments/value_objects/comment_text.steps.rs" => comment_text,
    "tournaments/value_objects/commentary_title.steps.rs" => commentary_title,
    "tournaments/value_objects/competition_name.steps.rs" => competition_name,
    "tournaments/value_objects/countries.steps.rs" => countries,
    "tournaments/value_objects/country.steps.rs" => country,
    "tournaments/value_objects/expected_matches.steps.rs" => expected_matches,
    "tournaments/value_objects/flag.steps.rs" => flag,
    "tournaments/value_objects/flags.steps.rs" => flags,
    "tournaments/value_objects/knockout_draw.steps.rs" => knockout_draw,
    "tournaments/value_objects/manager_note_description.steps.rs" => manager_note_description,
    "tournaments/value_objects/manager_note_title.steps.rs" => manager_note_title,
    "tournaments/value_objects/pair_name.steps.rs" => pair_name,
    "tournaments/value_objects/pair_representing.steps.rs" => pair_representing,
    "tournaments/value_objects/region.steps.rs" => region,
    "tournaments/value_objects/rounds.steps.rs" => rounds,
    "tournaments/value_objects/sport.steps.rs" => sport,
    "tournaments/value_objects/sports.steps.rs" => sports,
    "tournaments/value_objects/team_name.steps.rs" => team_name,
    "tournaments/value_objects/team_short_name.steps.rs" => team_short_name,
    "tournaments/value_objects/test_group.steps.rs" => test_group,
    "tournaments/value_objects/tie_break.steps.rs" => tie_break,
    "tournaments/value_objects/tournament_address.steps.rs" => tournament_address,
    "tournaments/value_objects/tournament_filter.steps.rs" => tournament_filter,
    "tournaments/value_objects/tournament_format.steps.rs" => tournament_format,
    "tournaments/value_objects/tournament_formats.steps.rs" => tournament_formats,
    "tournaments/value_objects/tournament_name.steps.rs" => tournament_name,
    "tournaments/value_objects/tournament_subtitle.steps.rs" => tournament_subtitle,
    "tournaments/value_objects/website.steps.rs" => website,
    "tournaments/value_objects/world_ranking_name.steps.rs" => world_ranking_name,
    "validation.steps.rs" => validation,
    "domain.steps.rs" => domain_steps,
}

fn main() {
    let chosen = match runner::Chosen::told(std::env::args().skip(1)) {
        Ok(chosen) => chosen,
        Err(said) => {
            eprintln!("{said}");
            std::process::exit(1);
        }
    };
    let every = every();
    let steps: Vec<&str> = every.iter().map(|(steps, _)| *steps).collect();
    let specs = runner::root().join("specs/domain");
    // Before anything is run, since a feature that nobody carries out would go unrun, and a run
    // that left it out would read as passing (domain.feature).
    let unrun = [
        (
            "These steps files of specs/domain are not carried out by specs/domain/domain.rs:",
            runner::not_carried_out(&specs, &steps),
        ),
        (
            "These features of specs/domain are carried out by no steps:",
            runner::features_not_carried_out(&specs, &every),
        ),
        (
            "These steps have no features of their own where they say their features are:",
            runner::without_features(&every)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        ),
    ];
    let mut any = false;
    for (said, named) in &unrun {
        if named.is_empty() {
            continue;
        }
        any = true;
        eprintln!("{said}");
        for one in named {
            eprintln!("  {one}");
        }
    }
    if any {
        std::process::exit(1);
    }
    let ran = runner::carry_out(&every, &chosen);
    println!("{}", ran.said());
    if !ran.passed() {
        std::process::exit(1);
    }
}
