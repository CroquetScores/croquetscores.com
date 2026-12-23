//! The application the web crate's scenarios stand up, in `support/application.rs`: the settings an
//! application is stood up with.

use crate::scenario_database::ScenarioDatabase;
use croquetscores_web::serving::assets::{Assets, read_assets};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};

/// What the site is told, among everything the loader insists on before it will answer at all,
/// rather than what the `.env` of whoever runs the scenarios says: what a scenario finds should not
/// depend on whose computer it ran on.
/// A scenario's own settings are laid over these, for what a feature is about, such as whether
/// search engines are welcome.
///
/// The switch for database access is kept beside the scenario's database, in a file named for it,
/// rather than where the site keeps it, which is the root of the checkout the scenarios are run in:
/// a scenario that turns access off would otherwise turn it off for whoever runs the site there.
///
/// # Panics
///
/// Where the path of this machine's temporary folder is not in UTF-8, or where the database's
/// address cannot be told, as `ScenarioDatabase::url` says.
pub(super) fn the_settings(
    database: &ScenarioDatabase,
    own: &[(&str, &str)],
) -> HashMap<String, String> {
    let access = switch_of(database);
    let access = access.to_str().expect("a path in UTF-8");
    let mut settings: Vec<(&str, &str)> = vec![("DATABASE_ACCESS_FILE", access)];
    settings.extend_from_slice(own);
    the_settings_over(&database.url(), &settings)
}

/// Where the switch for database access of the site over `database` is kept.
pub(super) fn switch_of(database: &ScenarioDatabase) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("{}.database-access", database.name()))
}

/// Apart from `the_settings`, for a site started over a database the scenario did not make, which
/// is named and never made.
pub(super) fn the_settings_over(
    database_url: &str,
    own: &[(&str, &str)],
) -> HashMap<String, String> {
    [
        ("DATABASE_URL", database_url),
        ("SESSION_COOKIE_SECRET", "not a secret"),
        ("TOKEN_SIGNING_KEY", "not a key"),
        ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
        ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
        ("ADMINISTRATOR_EMAIL_ADDRESS", "administrator@example.com"),
        ("ADMINISTRATOR_EMAIL_FROM_NAME", "The administrator"),
    ]
    .into_iter()
    .chain(own.iter().copied())
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

/// The salt of the imported passwords, as a site given the test control's token is told it: the
/// scenarios' own, so that an account brought over can be made and checked whether or not whoever
/// runs them has the real one, which is a secret and is never needed.
pub(super) const IMPORTED_SALT_FOR_SCENARIOS: &str = "the imported passwords' site-wide salt";

/// The site's own files, read once for every scenario, since they are the same for each and are
/// only read.
pub(super) static ASSETS: LazyLock<Arc<Assets>> = LazyLock::new(|| {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    Arc::new(read_assets(&folder).expect("the site's files read"))
});
