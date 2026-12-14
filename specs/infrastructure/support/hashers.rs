//! What stands behind the password hasher's feature, the argon2 hasher's and the imported hasher's,
//! and the steps the last two add to it. "A password hasher" is the application's own, which takes
//! the old site's hashes as well as today's, with the old site's hasher given the site-wide salt
//! the scenarios' old hashes were made with. The world and the steps every hasher is held to are
//! the application's (`specs/rust/application/support/hashing.rs`). Included by the steps of all
//! three features.
use std::sync::{Arc, Mutex};

use argon2::password_hash::PasswordHasher as _;
use argon2::password_hash::phc::PasswordHash;
use argon2::{Algorithm, Argon2, Params, Version};
use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::argon2_password_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::imported_password_hasher::{IMPORTED, ImportedPasswordHasher};
use croquetscores_infrastructure::old_site_password_hasher::OldSitePasswordHasher;
use cucumber::{given, then, when};
use unicode_normalization::UnicodeNormalization;

use crate::hashing::{Hashing, as_letter_then_accent};
use crate::opaque::Opaque;

#[path = "old_site.rs"]
mod old_site;

use old_site::{SCENARIOS_SITE_SALT, old_hash_of};

/// What the infrastructure stood up behind the world: the application's hasher, where it was that
/// hasher a scenario asked for, and how often each of the hashers it checks with was asked during
/// the last check; and the old site's hashes a scenario imports, and the hashes made some older
/// way.
#[derive(Default)]
pub struct Hashers {
    application: Option<Arc<ImportedPasswordHasher>>,
    asked: Arc<Mutex<(usize, usize)>>,
    // The old site's hash a scenario starts from, as the old site kept it; what importing it made;
    // a hash made again from its password; and how importing it was refused.
    old_hash: Option<String>,
    imported_hash: Option<String>,
    remade: Option<String>,
    refusal: Option<String>,
    older_way: Option<OlderWay>,
}

/// The hashers stood up behind the world.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, as `Opaque::get_mut` says.
fn hashers(world: &mut Hashing) -> &mut Hashers {
    world.behind.get_mut::<Hashers>()
}

/// The application's hasher, counting what each hasher it checks with was asked while it checked,
/// so that a scenario can say: the counts go on rising between checks, as importing asks argon2id
/// too.
struct Counting {
    hasher: Arc<ImportedPasswordHasher>,
    argon2: Arc<Argon2id>,
    old_site: Arc<OldSitePasswordHasher>,
    asked: Arc<Mutex<(usize, usize)>>,
}

#[async_trait]
impl PasswordHasher for Counting {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.hasher.hash(password).await
    }

    /// Checks `password` against `hash`, counting what each hasher was asked while it checked.
    ///
    /// # Panics
    ///
    /// Where a lock on the counts has been poisoned by a panic while it was held.
    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        let before = (self.argon2.asked(), self.old_site.asked());
        let checked = self.hasher.check(password, hash).await;
        *self.asked.lock().expect("the counts") = (
            self.argon2.asked() - before.0,
            self.old_site.asked() - before.1,
        );
        checked
    }
}

// Each prepared as the site prepares it, so that what a scenario times is the checking and not the
// making of what is checked against.
/// Stands up the application's own password hasher, which takes the old site's hashes as well as
/// today's, and counts what each hasher it checks with is asked.
///
/// # Panics
///
/// Never in practice: the scenarios' site-wide salt is one the old site's hasher takes, and
/// preparing the hasher only measures what a check costs.
#[given(expr = "a password hasher")]
async fn a_password_hasher(world: &mut Hashing) {
    let argon2 = Arc::new(Argon2id::default());
    let old_site = Arc::new(OldSitePasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt"));
    let hasher = Arc::new(ImportedPasswordHasher::new(
        Arc::clone(&argon2),
        Some(Arc::clone(&old_site)),
    ));
    hasher.prepare().await.expect("prepared");
    let stood_up = Hashers {
        application: Some(Arc::clone(&hasher)),
        ..Hashers::default()
    };
    world.hasher = Some(Opaque(Arc::new(Counting {
        hasher,
        argon2,
        old_site,
        asked: Arc::clone(&stood_up.asked),
    })));
    world.behind.put(stood_up);
}

/// Stands up the argon2 password hasher, prepared as the site prepares it.
///
/// # Panics
///
/// Never in practice: preparing the hasher only measures what a check costs.
#[given(expr = "the argon2 password hasher")]
async fn the_argon2_password_hasher(world: &mut Hashing) {
    let hasher = Argon2PasswordHasher::default();
    hasher.prepare().await.expect("prepared");
    world.hasher = Some(Opaque(Arc::new(hasher)));
    world.behind.put(Hashers::default());
}

// Twice, and not the same, for the reason the check against no hash is given half: two checks of
// the same cost differ on a busy machine, and what this is here to catch is a check that took far
// longer, as one made at the cost the hash asked for would.
/// Checks the last check against a given hash took no longer than twice a check against a hash made
/// today.
///
/// # Panics
///
/// Where it took longer; where nothing was checked against a given hash; where there is no password
/// hasher; or where the hasher fails to hash or to check.
#[then(expr = "checking it took no more than twice as long as checking against a hash made today")]
async fn took_no_more_than_twice_as_long(world: &mut Hashing) {
    let took = world
        .against_a_given_hash
        .expect("Nothing was checked against a given hash.");
    let today = world
        .hasher()
        .hash("correct horse battery staple")
        .await
        .expect("hashed");
    let today_took = world
        .check("wrong horse battery staple", Some(&today))
        .await;
    assert!(
        took <= today_took * 2,
        "It took {took:?}, and a hash made today {today_took:?}."
    );
}

// What choosing argon2id adds -----------------------------------------------

/// What the first hash made says of `cost`, as a number.
///
/// # Panics
///
/// Where the password has not been hashed, where the hash cannot be read as a PHC string, or
/// where it says nothing of `cost`.
fn the_hash_says(world: &Hashing, cost: &str) -> u32 {
    let hash = world.hash(0);
    let parsed = PasswordHash::new(&hash).expect("a hash that can be read");
    parsed
        .params
        .get_decimal(cost)
        .unwrap_or_else(|| panic!("The hash says nothing of {cost}."))
}

/// Checks the first hash made says it was made with `algorithm`.
///
/// # Panics
///
/// Where it says another algorithm, where the password has not been hashed, or where the hash
/// cannot be read as a PHC string.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the hash says it was made with {string}")]
fn made_with(world: &mut Hashing, algorithm: String) {
    let hash = world.hash(0);
    let parsed = PasswordHash::new(&hash).expect("a hash that can be read");
    assert_eq!(parsed.algorithm.as_str(), algorithm);
}

/// Checks the first hash made says it costs at least `memory` KiB of memory.
///
/// # Panics
///
/// Where it says less, or as `the_hash_says` does: where the password has not been hashed, or where
/// the hash cannot be read or says nothing of its memory.
#[then(expr = "the hash says it costs at least {int} KiB of memory")]
fn costs_memory(world: &mut Hashing, memory: u32) {
    assert!(the_hash_says(world, "m") >= memory);
}

/// Checks the first hash made says it costs at least `passes` passes.
///
/// # Panics
///
/// Where it says fewer, or as `the_hash_says` does: where the password has not been hashed, or
/// where the hash cannot be read or says nothing of its passes.
#[then(expr = "the hash says it costs at least {int} passes")]
fn costs_passes(world: &mut Hashing, passes: u32) {
    assert!(the_hash_says(world, "t") >= passes);
}

/// A hash made some older way, by argon2 itself rather than the hasher, which makes only today's:
/// today's way to begin with, changed a setting at a time by the steps after, and made when it is
/// checked against.
#[derive(Debug, Clone, Copy)]
struct OlderWay {
    memory: u32,
    passes: u32,
    lanes: u32,
    version: Version,
}

impl Default for OlderWay {
    fn default() -> Self {
        Self {
            memory: 19_456,
            passes: 2,
            lanes: 1,
            version: Version::V0x13,
        }
    }
}

impl Hashers {
    /// The older way a hash is to be made, as the steps so far have changed it.
    ///
    /// # Panics
    ///
    /// Where no hash has been made some older way.
    fn older_way(&mut self) -> &mut OlderWay {
        self.older_way
            .as_mut()
            .expect("No hash has been made some older way.")
    }
}

impl Hashing {
    /// The hash of the password made the older way, by argon2 itself.
    ///
    /// # Panics
    ///
    /// Where no hash has been made some older way, where no password has been given, where the
    /// steps have changed a cost to one argon2 does not take, or where argon2 does not hash it.
    fn that_hash(&mut self) -> String {
        let way = hashers(self)
            .older_way
            .expect("No hash has been made some older way.");
        let params =
            Params::new(way.memory, way.passes, way.lanes, None).expect("a cost argon2 takes");
        let argon2 = Argon2::new(Algorithm::Argon2id, way.version, params);
        let password: String = self.password().nfc().collect();
        argon2
            .hash_password(password.as_bytes())
            .expect("hashed")
            .to_string()
    }
}

/// Starts a hash made some older way from today's way of making one.
///
/// # Panics
///
/// Where no hashers were stood up behind the world.
#[given(expr = "a hash of it made some older way")]
fn a_hash_made_some_older_way(world: &mut Hashing) {
    hashers(world).older_way = Some(OlderWay::default());
}

/// Has the older way use `memory` KiB of memory.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, or no hash has been made some older way.
#[given(expr = "that way used {int} KiB of memory")]
fn that_way_used_memory(world: &mut Hashing, memory: u32) {
    hashers(world).older_way().memory = memory;
}

/// Has the older way make `passes` passes.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, or no hash has been made some older way.
#[given(expr = "that way made {int} pass(es)")]
fn that_way_made_passes(world: &mut Hashing, passes: u32) {
    hashers(world).older_way().passes = passes;
}

/// Has the older way use `lanes` lanes.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, or no hash has been made some older way.
#[given(expr = "that way used {int} lanes")]
fn that_way_used_lanes(world: &mut Hashing, lanes: u32) {
    hashers(world).older_way().lanes = lanes;
}

/// Starts a hash made some older way, with version `version` of argon2.
///
/// # Panics
///
/// Where `version` is not a version of argon2, or where no hashers were stood up behind the world.
#[given(expr = "a hash of it made with version {int} of argon2")]
fn a_hash_made_with_version(world: &mut Hashing, version: u32) {
    let version = Version::try_from(version).expect("a version of argon2");
    hashers(world).older_way = Some(OlderWay {
        version,
        ..OlderWay::default()
    });
}

/// Checks `password` against the hash made the older way.
///
/// # Panics
///
/// As `Hashing::that_hash` does: where no hash has been made some older way, where no password has
/// been given, or where argon2 does not take or make the hash; or where there is no password
/// hasher, or it fails to check.
#[when(expr = "{string} is checked against that hash")]
async fn checked_against_that_hash(world: &mut Hashing, password: String) {
    let hash = world.that_hash();
    world.check(&password, Some(&hash)).await;
}

/// Checks the last check says the hash should be made again.
///
/// # Panics
///
/// Where it says the hash need not be made again, or where nothing has been checked.
#[then(expr = "the hash should be made again")]
fn should_be_made_again(world: &mut Hashing) {
    assert!(
        world.checked().remake,
        "It says the hash need not be made again."
    );
}

// The old site's hashes, imported ---------------------------------------------

/// Makes the old site's hash of `password` the old hash a scenario starts from.
///
/// # Panics
///
/// Where no hashers were stood up behind the world.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the old site's hash of {string}")]
fn the_old_hash_of(world: &mut Hashing, password: String) {
    hashers(world).old_hash = Some(old_hash_of(&password));
}

/// Makes the old site's hash of `password`, with its accent typed after the letter, the old hash a
/// scenario starts from.
///
/// # Panics
///
/// Where no hashers were stood up behind the world.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the old site's hash of {string} with its accent typed after the letter")]
fn the_old_hash_as_letter_then_accent(world: &mut Hashing, password: String) {
    hashers(world).old_hash = Some(old_hash_of(&as_letter_then_accent(&password)));
}

/// Makes `kept` the old hash a scenario starts from.
///
/// # Panics
///
/// Where no hashers were stood up behind the world.
#[given(expr = "an old hash {string}")]
fn an_old_hash(world: &mut Hashing, kept: String) {
    hashers(world).old_hash = Some(kept);
}

/// Imports the old hash with the application's hasher, and keeps the hash made or the code it was
/// refused with.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, where there is no old hash or no application's
/// password hasher, or where importing fails other than by refusing.
#[when(expr = "the old hash is imported")]
async fn the_old_hash_is_imported(world: &mut Hashing) {
    let old = hashers(world)
        .old_hash
        .clone()
        .expect("There is no old hash.");
    let application = Arc::clone(
        hashers(world)
            .application
            .as_ref()
            .expect("There is no application's password hasher."),
    );
    match application.import(&old).await {
        Ok(imported) => hashers(world).imported_hash = Some(imported),
        Err(failure) => {
            let code = failure.downcast_ref::<Refused>().map(Refused::code);
            hashers(world).refusal = Some(
                code.unwrap_or_else(|| panic!("It failed: {failure}"))
                    .to_owned(),
            );
        }
    }
}

impl Hashers {
    /// The hash that was imported.
    ///
    /// # Panics
    ///
    /// Where nothing has been imported.
    fn imported(&self) -> String {
        self.imported_hash
            .clone()
            .expect("Nothing has been imported.")
    }

    /// What the imported hash holds after its mark and the account's salt, the argon2id hash of
    /// the old hash, says of `cost`, as a number.
    ///
    /// # Panics
    ///
    /// Where nothing has been imported, where the imported hash is shorter than its mark and a
    /// salt, where what follows them cannot be read as a PHC string, or where it says nothing of
    /// `cost`.
    fn imported_says(&self, cost: &str) -> u32 {
        let imported = self.imported();
        let wrapped = &imported[IMPORTED.len() + 24..];
        let parsed = PasswordHash::new(wrapped).expect("an imported hash that can be read");
        parsed
            .params
            .get_decimal(cost)
            .unwrap_or_else(|| panic!("It says nothing of {cost}."))
    }
}

/// Checks the imported hash says it was imported.
///
/// # Panics
///
/// Where it does not, where no hashers were stood up behind the world, or where nothing has been
/// imported.
#[then(expr = "the imported hash says it was imported")]
fn says_it_was_imported(world: &mut Hashing) {
    assert!(hashers(world).imported().starts_with(IMPORTED));
}

/// Checks the imported hash does not hold the old hash's own hash.
///
/// # Panics
///
/// Where it holds it, where no hashers were stood up behind the world, where there is no old hash
/// or it is shorter than 32 characters, or where nothing has been imported.
#[then(expr = "the imported hash does not contain the old hash")]
fn does_not_contain_the_old_hash(world: &mut Hashing) {
    let old = hashers(world)
        .old_hash
        .clone()
        .expect("There is no old hash.");
    let hash = &old[4..32];
    assert!(
        !hashers(world).imported().contains(hash),
        "The imported hash holds the old one."
    );
}

/// Checks importing was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with another code, or where no hashers were stood up
/// behind the world.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Hashing, code: String) {
    assert_eq!(
        hashers(world).refusal.as_deref(),
        Some(code.as_str()),
        "It was not refused."
    );
}

/// Checks the imported hash says it costs at least `memory` KiB of memory.
///
/// # Panics
///
/// Where it says less, or as `Hashers::imported_says` does: where nothing has been imported, or the
/// hash cannot be read or says nothing of its memory; or where no hashers were stood up behind the
/// world.
#[then(expr = "the imported hash says it costs at least {int} KiB of memory")]
fn imported_costs_memory(world: &mut Hashing, memory: u32) {
    assert!(hashers(world).imported_says("m") >= memory);
}

/// Checks the imported hash says it costs at least `passes` passes.
///
/// # Panics
///
/// Where it says fewer, or as `Hashers::imported_says` does: where nothing has been imported, or
/// the hash cannot be read or says nothing of its passes; or where no hashers were stood up behind
/// the world.
#[then(expr = "the imported hash says it costs at least {int} passes")]
fn imported_costs_passes(world: &mut Hashing, passes: u32) {
    assert!(hashers(world).imported_says("t") >= passes);
}

/// Checks `password` against the imported hash.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, where nothing has been imported, or where there
/// is no password hasher or it fails to check.
#[when(expr = "{string} is checked against the imported hash")]
async fn checked_against_the_imported_hash(world: &mut Hashing, password: String) {
    let imported = hashers(world).imported();
    world.check(&password, Some(&imported)).await;
}

/// Checks `password`, with its accent typed after the letter, against the imported hash.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, where nothing has been imported, or where there
/// is no password hasher or it fails to check.
#[when(
    expr = "{string} with its accent typed after the letter is checked against the imported hash"
)]
async fn checked_against_the_imported_hash_as_letter_then_accent(
    world: &mut Hashing,
    password: String,
) {
    let imported = hashers(world).imported();
    world
        .check(&as_letter_then_accent(&password), Some(&imported))
        .await;
}

/// Checks the old hash, as a password, against the imported hash.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, where there is no old hash, where nothing has
/// been imported, or where there is no password hasher or it fails to check.
#[when(expr = "the old hash is checked, as a password, against the imported hash")]
async fn the_old_hash_as_a_password(world: &mut Hashing) {
    let old = hashers(world)
        .old_hash
        .clone()
        .expect("There is no old hash.");
    let imported = hashers(world).imported();
    world.check(&old, Some(&imported)).await;
}

/// Checks argon2id was asked once during the last check.
///
/// # Panics
///
/// Where it was asked another number of times, where no hashers were stood up behind the world, or
/// where a lock on the counts has been poisoned by a panic while it was held.
#[then(expr = "argon2id was asked once")]
fn argon2id_was_asked_once(world: &mut Hashing) {
    assert_eq!(hashers(world).asked.lock().expect("the counts").0, 1);
}

/// Checks the old site's hasher was not asked during the last check.
///
/// # Panics
///
/// Where it was asked, where no hashers were stood up behind the world, or where a lock on the
/// counts has been poisoned by a panic while it was held.
#[then(expr = "the old hasher was not asked")]
fn the_old_hasher_was_not_asked(world: &mut Hashing) {
    assert_eq!(hashers(world).asked.lock().expect("the counts").1, 0);
}

/// Makes the hash again from `password`, with the hasher, and keeps it.
///
/// # Panics
///
/// Where there is no password hasher, or it fails to hash, or where no hashers were stood up behind
/// the world.
#[when(expr = "the hash is made again from {string}")]
async fn made_again(world: &mut Hashing, password: String) {
    let remade = world.hasher().hash(&password).await.expect("hashed");
    hashers(world).remade = Some(remade);
}

/// Checks the hash made again does not say it was imported.
///
/// # Panics
///
/// Where it says it was, where no hashers were stood up behind the world, or where the hash has not
/// been made again.
#[then(expr = "the hash made again does not say it was imported")]
fn made_again_is_ordinary(world: &mut Hashing) {
    let remade = hashers(world)
        .remade
        .clone()
        .expect("The hash has not been made again.");
    assert!(!remade.starts_with(IMPORTED));
}

/// Checks `password` against the hash made again.
///
/// # Panics
///
/// Where no hashers were stood up behind the world, where the hash has not been made again, or
/// where there is no password hasher or it fails to check.
#[when(expr = "{string} is checked against the hash made again")]
async fn checked_against_the_hash_made_again(world: &mut Hashing, password: String) {
    let remade = hashers(world)
        .remade
        .clone()
        .expect("The hash has not been made again.");
    world.check(&password, Some(&remade)).await;
}
