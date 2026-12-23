//! The runner of the website's specs: every feature under `specs/web-units` but the tooling's,
//! each carried out by the world of the steps file beside it, one steps file after another
//! (`web_units.feature`, ../domain/support/runner.rs). One program for them all and not one to each
//! steps file: each of those was linked with the whole site and all it stands on, which made
//! building the specs the larger part of running them.
//!
//! Run with `cargo test --locked --test web_units` in `src/`. A feature, or several, is named by a
//! glob from the root of the repository, as `-- --input specs/web-units/page/theme.feature`, and a
//! scenario by its name, as `-- --name 'its name'`; told neither, every feature is carried out.
//! Told `-- --shard 2/8`, it carries out the second of eight shares of its steps files.

#[path = "../domain/support/runner.rs"]
#[allow(
    dead_code,
    reason = "shared by the runners of the domain, the application, the infrastructure and the \
              website, each of which uses only part"
)]
mod runner;

#[path = "../domain/support/defined_twice.rs"]
#[allow(
    dead_code,
    reason = "shared with the infrastructure's runner, which alone looks for worlds named twice"
)]
mod defined_twice;

// What the steps files share, loaded once for them all, under the names the steps files gave them
// when each included its own: a file loaded as a module by each steps file that uses it would be
// built once for each. Those of the web tier's own files are names nothing beneath says of its
// own, such as `scenario_reader` and not `reader`, since the check that nothing beneath names the
// web tier (layers.feature) counts them as the web tier's.
#[path = "support/application.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod application;
#[path = "support/autofocus.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod autofocus;
#[path = "support/browser.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod browser;
#[path = "support/catalogue.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod catalogue;
#[path = "support/dialog_fields.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod dialog_fields;
#[path = "support/drawn.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod drawn;
#[path = "support/example_failures.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod example_failures;
#[path = "support/example_form.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod example_form;
#[path = "../application/support/examples.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod example_requests;
#[path = "support/example_routes.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod example_routes;
#[path = "support/help_folders.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod help_folders;
#[path = "support/marks.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod marks;
#[path = "support/clock.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_clock;
#[path = "../infrastructure/support/database/database.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_database;
#[path = "support/scenario_folders.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_folders;
#[path = "support/languages.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_languages;
#[path = "../domain/support/lookup.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_lookup;
#[path = "support/reader.rs"]
#[allow(dead_code, reason = "each steps file that included it used only part")]
mod scenario_reader;

// The steps files, each of which says what it carries out.

#[path = "requests/address_to_log.steps.rs"]
mod address_to_log;
#[path = "serving/advantage_golf_croquet.steps.rs"]
mod advantage_golf_croquet;
#[path = "languages/afrikaans.steps.rs"]
mod afrikaans;
#[path = "serving/asset_names.steps.rs"]
mod asset_names;
#[path = "serving/assets.steps.rs"]
mod assets;
#[path = "programs/changing_the_site_key.steps.rs"]
mod changing_the_site_key;
#[path = "writing/country_order.steps.rs"]
mod country_order;
#[path = "requests/cross_site.steps.rs"]
mod cross_site;
#[path = "languages/czech.steps.rs"]
mod czech;
#[path = "alerts/database_outage.steps.rs"]
mod database_outage;
#[path = "serving/database_unavailable.steps.rs"]
mod database_unavailable;
#[path = "page/dialog.steps.rs"]
mod dialog;
#[path = "languages/egyptian.steps.rs"]
mod egyptian;
#[path = "email/email_queue_sending.steps.rs"]
mod email_queue_sending;
#[path = "email/email_writer.steps.rs"]
mod email_writer;
#[path = "alerts/error_report.steps.rs"]
mod error_report;
#[path = "serving/errors.steps.rs"]
mod errors;
#[path = "page/form.steps.rs"]
mod form;
#[path = "languages/german.steps.rs"]
mod german;
#[path = "languages/greek.steps.rs"]
mod greek;
#[path = "writing/handicap_shown.steps.rs"]
mod handicap_shown;
#[path = "help/build.steps.rs"]
mod help_build;
#[path = "help/library.steps.rs"]
mod help_library;
#[path = "help/pages.steps.rs"]
mod help_pages;
#[path = "help/pages_to_search.steps.rs"]
mod help_pages_to_search;
#[path = "help/search.steps.rs"]
mod help_search;
#[path = "help/search_configurations.steps.rs"]
mod help_search_configurations;
#[path = "help/synonyms.steps.rs"]
mod help_synonyms;
#[path = "languages/language.steps.rs"]
mod language;
#[path = "languages/language_and_theme.steps.rs"]
mod language_and_theme;
#[path = "languages/languages.steps.rs"]
mod languages;
#[path = "languages/latvian.steps.rs"]
mod latvian;
#[path = "page/layout.steps.rs"]
mod layout;
#[path = "serving/maintenance.steps.rs"]
mod maintenance;
#[path = "writing/markdown.steps.rs"]
mod markdown;
#[path = "languages/norwegian.steps.rs"]
mod norwegian;
#[path = "requests/page_rate_limit.steps.rs"]
mod page_rate_limit;
#[path = "languages/portuguese.steps.rs"]
mod portuguese;
#[path = "readers/reader.steps.rs"]
mod reader;
#[path = "programs/rebuilding_read_models.steps.rs"]
mod rebuilding_read_models;
#[path = "requests/log.steps.rs"]
mod request_log;
#[path = "requests/requested_at.steps.rs"]
mod requested_at;
#[path = "programs/route_check.steps.rs"]
mod route_check;
#[path = "discovery/search_engines.steps.rs"]
mod search_engines;
#[path = "requests/security_headers.steps.rs"]
mod security_headers;
#[path = "serving/server.steps.rs"]
mod server;
#[path = "serving/site.steps.rs"]
mod site;
#[path = "discovery/sitemap.steps.rs"]
mod sitemap;
#[path = "languages/spanish.steps.rs"]
mod spanish;
#[path = "languages/swedish.steps.rs"]
mod swedish;
#[path = "test_control/test_control.steps.rs"]
mod test_control;
#[path = "test_control/event_store.steps.rs"]
mod test_control_event_store;
#[path = "test_control/reader_check.steps.rs"]
mod test_control_reader_check;
#[path = "languages/test_locale.steps.rs"]
mod test_locale;
#[path = "page/theme.steps.rs"]
mod theme;
#[path = "requests/trusted_proxy.steps.rs"]
mod trusted_proxy;
#[path = "web_units.steps.rs"]
mod web_units_steps;
#[path = "languages/welsh.steps.rs"]
mod welsh;

/// The runtime the features are run on, one for the whole run, so that what is made once for a run,
/// the template the scenarios' databases are made from and the browser, is made once and not once
/// for each steps file. Four workers at least, whatever the machine has, so that a telling that
/// held up the thread it was called on would leave another to see that it had
/// (`database_outage.steps.rs`). A world that runs on a runtime of its own, or on none, is carried
/// out beside it, as it was before.
static RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(
            std::thread::available_parallelism()
                .map_or(4, std::num::NonZero::get)
                .max(4),
        )
        .enable_all()
        .build()
        .expect("the runtime")
});

/// Runs `run` on the run's runtime, and says whether its features passed.
fn on_tokio(run: impl Future<Output = bool>) -> bool {
    RUNTIME.block_on(run)
}

/// Lists every steps file, by its path from specs/web-units, with what it carries out. The modules
/// are declared above as plain items and not by this, since rustfmt does not format a module a
/// macro declares. A steps file declared and not listed, or listed by a path that is not its own,
/// is one the runner does not carry out, which fails the run before anything is run.
macro_rules! every {
    ($($steps:literal => $module:ident,)*) => {
        /// Every steps file, from specs/web-units, with what it carries out.
        fn every() -> Vec<(&'static str, runner::Carried)> {
            vec![$(($steps, $module::carried_out()),)*]
        }
    };
}

every! {
    "requests/address_to_log.steps.rs" => address_to_log,
    "serving/advantage_golf_croquet.steps.rs" => advantage_golf_croquet,
    "serving/asset_names.steps.rs" => asset_names,
    "serving/assets.steps.rs" => assets,
    "programs/changing_the_site_key.steps.rs" => changing_the_site_key,
    "writing/country_order.steps.rs" => country_order,
    "requests/cross_site.steps.rs" => cross_site,
    "alerts/database_outage.steps.rs" => database_outage,
    "serving/database_unavailable.steps.rs" => database_unavailable,
    "page/dialog.steps.rs" => dialog,
    "email/email_queue_sending.steps.rs" => email_queue_sending,
    "email/email_writer.steps.rs" => email_writer,
    "alerts/error_report.steps.rs" => error_report,
    "serving/errors.steps.rs" => errors,
    "page/form.steps.rs" => form,
    "writing/handicap_shown.steps.rs" => handicap_shown,
    "help/build.steps.rs" => help_build,
    "help/library.steps.rs" => help_library,
    "help/pages.steps.rs" => help_pages,
    "help/pages_to_search.steps.rs" => help_pages_to_search,
    "help/search.steps.rs" => help_search,
    "help/search_configurations.steps.rs" => help_search_configurations,
    "help/synonyms.steps.rs" => help_synonyms,
    "languages/language.steps.rs" => language,
    "languages/language_and_theme.steps.rs" => language_and_theme,
    "languages/languages.steps.rs" => languages,
    "languages/afrikaans.steps.rs" => afrikaans,
    "languages/czech.steps.rs" => czech,
    "languages/egyptian.steps.rs" => egyptian,
    "languages/german.steps.rs" => german,
    "languages/greek.steps.rs" => greek,
    "languages/latvian.steps.rs" => latvian,
    "languages/norwegian.steps.rs" => norwegian,
    "languages/portuguese.steps.rs" => portuguese,
    "languages/spanish.steps.rs" => spanish,
    "languages/swedish.steps.rs" => swedish,
    "languages/welsh.steps.rs" => welsh,
    "page/layout.steps.rs" => layout,
    "serving/maintenance.steps.rs" => maintenance,
    "writing/markdown.steps.rs" => markdown,
    "requests/page_rate_limit.steps.rs" => page_rate_limit,
    "readers/reader.steps.rs" => reader,
    "programs/rebuilding_read_models.steps.rs" => rebuilding_read_models,
    "requests/log.steps.rs" => request_log,
    "requests/requested_at.steps.rs" => requested_at,
    "programs/route_check.steps.rs" => route_check,
    "discovery/search_engines.steps.rs" => search_engines,
    "requests/security_headers.steps.rs" => security_headers,
    "serving/server.steps.rs" => server,
    "serving/site.steps.rs" => site,
    "discovery/sitemap.steps.rs" => sitemap,
    "test_control/test_control.steps.rs" => test_control,
    "test_control/event_store.steps.rs" => test_control_event_store,
    "test_control/reader_check.steps.rs" => test_control_reader_check,
    "languages/test_locale.steps.rs" => test_locale,
    "page/theme.steps.rs" => theme,
    "requests/trusted_proxy.steps.rs" => trusted_proxy,
    "web_units.steps.rs" => web_units_steps,
}

fn main() {
    let passed = runner::run("web_units", "specs/web-units", &every(), &[]);
    // Once every steps file's features are over, and not after each: they all make their
    // scenarios' databases from the one template, and open their pages in the one browser, which
    // left open would keep the run from ending (browser.rs).
    RUNTIME.block_on(async {
        scenario_database::finish().await;
        browser::stop().await;
    });
    if !passed {
        std::process::exit(1);
    }
}
