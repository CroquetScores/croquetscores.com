// The world and the steps of the password hasher's feature, the argon2 hasher's and the imported
// hasher's, each held to every scenario of the first and adding its own: so they are written in the
// same words, and each step is defined once, here. What stands behind "a password hasher" is the
// application's own, which takes the old site's hashes as well as today's, with the old site's
// hasher given the site-wide salt the scenarios' old hashes were made with. Included by the steps of
// all three features.
use std::sync::Arc;
use std::time::{Duration, Instant};

use argon2::password_hash::PasswordHasher as _;
use argon2::password_hash::phc::PasswordHash;
use argon2::{Algorithm, Argon2, Params, Version};
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::argon2_password_hasher::Argon2PasswordHasher;
use croquetscores_infrastructure::argon2id::Argon2id;
use croquetscores_infrastructure::imported_password_hasher::{IMPORTED, ImportedPasswordHasher};
use croquetscores_infrastructure::old_site_password_hasher::OldSitePasswordHasher;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

// An accented letter as one character, and as the letter followed by the accent: the two spellings
// a keyboard can give the same password.
fn as_one_character(password: &str) -> String {
    password.nfc().collect()
}

fn as_letter_then_accent(password: &str) -> String {
    password.nfd().collect()
}

/// The site-wide salt the scenarios' old hashes were made with: made up for them, so that the real
/// one stays out of the repository.
const SCENARIOS_SITE_SALT: &str = "{00000000-5CE4-4A10-8000-000000000001}";

// The hasher a scenario asked for: the application's, or today's alone.
#[derive(Debug)]
enum Hasher {
    Application(ImportedPasswordHasher),
    Today(Argon2PasswordHasher),
}

#[derive(Debug, Default, World)]
pub struct Hashing {
    hasher: Option<Hasher>,
    // What the application's hasher checks with, held so that a scenario can say how often each was
    // asked while a password was checked.
    argon2: Option<Arc<Argon2id>>,
    old_site: Option<Arc<OldSitePasswordHasher>>,
    asked_of_argon2: usize,
    asked_of_the_old_site: usize,
    // The old site's hash a scenario starts from, as the old site kept it; what importing it made;
    // a hash made again from its password; and how importing it was refused.
    old_hash: Option<String>,
    imported_hash: Option<String>,
    remade: Option<String>,
    refusal: Option<String>,
    password: Option<String>,
    hashes: Vec<String>,
    checked: Option<PasswordCheck>,
    against_the_hash: Option<Duration>,
    against_no_hash: Option<Duration>,
    against_a_given_hash: Option<Duration>,
    older_way: Option<OlderWay>,
}

impl Hashing {
    fn hasher(&self) -> &dyn PasswordHasher {
        match self.hasher.as_ref().expect("There is no password hasher.") {
            Hasher::Application(hasher) => hasher,
            Hasher::Today(hasher) => hasher,
        }
    }

    fn application(&self) -> &ImportedPasswordHasher {
        match self.hasher.as_ref() {
            Some(Hasher::Application(hasher)) => hasher,
            _ => panic!("There is no application's password hasher."),
        }
    }

    fn asked(&self) -> (usize, usize) {
        (
            self.argon2.as_ref().map_or(0, |argon2| argon2.asked()),
            self.old_site
                .as_ref()
                .map_or(0, |old_site| old_site.asked()),
        )
    }

    fn password(&self) -> String {
        self.password.clone().expect("No password has been given.")
    }

    fn hash(&self, which: usize) -> String {
        self.hashes
            .get(which)
            .cloned()
            .expect("The password has not been hashed.")
    }

    // Checks, keeping what it found and how long it took.
    // Counting what each hasher was asked while it did.
    async fn check(&mut self, password: &str, hash: Option<&str>) -> Duration {
        let before = self.asked();
        let started = Instant::now();
        let checked = self.hasher().check(password, hash).await.expect("checked");
        let took = started.elapsed();
        let after = self.asked();
        self.asked_of_argon2 = after.0 - before.0;
        self.asked_of_the_old_site = after.1 - before.1;
        self.checked = Some(checked);
        took
    }

    fn checked(&self) -> PasswordCheck {
        self.checked.expect("Nothing has been checked.")
    }
}

// Each prepared as the site prepares it, so that what a scenario times is the checking and not the
// making of what is checked against.
#[given(expr = "a password hasher")]
async fn a_password_hasher(world: &mut Hashing) {
    let argon2 = Arc::new(Argon2id::default());
    let old_site = Arc::new(OldSitePasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt"));
    let hasher = ImportedPasswordHasher::new(Arc::clone(&argon2), Some(Arc::clone(&old_site)));
    hasher.prepare().await.expect("prepared");
    world.argon2 = Some(argon2);
    world.old_site = Some(old_site);
    world.hasher = Some(Hasher::Application(hasher));
}

#[given(expr = "the argon2 password hasher")]
async fn the_argon2_password_hasher(world: &mut Hashing) {
    let hasher = Argon2PasswordHasher::default();
    hasher.prepare().await.expect("prepared");
    world.hasher = Some(Hasher::Today(hasher));
}

#[given(expr = "the password {string}")]
fn the_password(world: &mut Hashing, password: String) {
    world.password = Some(password);
}

#[given(expr = "a password of {int} characters ending in {string}")]
fn a_long_password(world: &mut Hashing, length: usize, last: String) {
    world.password = Some(format!(
        "{}{last}",
        "x".repeat(length - last.chars().count())
    ));
}

#[given(expr = "the password {string} with its accent typed as part of the letter")]
fn the_password_as_one_character(world: &mut Hashing, password: String) {
    world.password = Some(as_one_character(&password));
}

#[when(expr = "the password is hashed")]
#[when(expr = "the password is hashed again")]
async fn the_password_is_hashed(world: &mut Hashing) {
    let hash = world
        .hasher()
        .hash(&world.password())
        .await
        .expect("hashed");
    world.hashes.push(hash);
}

#[when(expr = "{string} is checked against the hash")]
async fn checked_against_the_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    let took = world.check(&password, Some(&hash)).await;
    world.against_the_hash = Some(took);
}

#[when(expr = "{string} is checked against the second hash")]
async fn checked_against_the_second_hash(world: &mut Hashing, password: String) {
    let hash = world.hash(1);
    world.check(&password, Some(&hash)).await;
}

#[when(expr = "the same password ending in {string} is checked against the hash")]
async fn the_same_password_ending_in(world: &mut Hashing, last: String) {
    let password = world.password();
    let mut changed: Vec<char> = password.chars().collect();
    changed.pop();
    let changed: String = changed.into_iter().chain(last.chars()).collect();
    let hash = world.hash(0);
    world.check(&changed, Some(&hash)).await;
}

#[when(expr = "{string} with its accent typed after the letter is checked against the hash")]
async fn checked_as_letter_then_accent(world: &mut Hashing, password: String) {
    let hash = world.hash(0);
    world
        .check(&as_letter_then_accent(&password), Some(&hash))
        .await;
}

#[when(expr = "{string} is checked against no hash")]
async fn checked_against_no_hash(world: &mut Hashing, password: String) {
    let took = world.check(&password, None).await;
    world.against_no_hash = Some(took);
}

#[when(expr = "{string} is checked against the hash {string}")]
async fn checked_against_a_given_hash(world: &mut Hashing, password: String, hash: String) {
    let took = world.check(&password, Some(&hash)).await;
    world.against_a_given_hash = Some(took);
}

// Twice, and not the same, for the reason the check against no hash is given half: two checks of
// the same cost differ on a busy machine, and what this is here to catch is a check that took far
// longer, as one made at the cost the hash asked for would.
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

#[then(expr = "it matches")]
fn it_matches(world: &mut Hashing) {
    assert!(world.checked().matches, "It did not match.");
}

#[then(expr = "it does not match")]
fn it_does_not_match(world: &mut Hashing) {
    assert!(!world.checked().matches, "It matched.");
}

#[then(expr = "the hash need not be made again")]
fn need_not_be_made_again(world: &mut Hashing) {
    assert!(
        !world.checked().remake,
        "It says the hash should be made again."
    );
}

#[then(expr = "the hash does not contain {string}")]
fn the_hash_does_not_contain(world: &mut Hashing, password: String) {
    assert!(
        !world.hash(0).contains(&password),
        "The hash holds the password."
    );
}

#[then(expr = "the two hashes differ")]
fn the_two_hashes_differ(world: &mut Hashing) {
    assert_ne!(world.hash(0), world.hash(1));
}

// Half, and not the same: two checks of the same cost on a busy machine differ by a good deal, and
// what this is here to catch is an answer that took next to no time, as one that checked nothing
// would.
#[then(expr = "checking against no hash took at least half as long as checking against the hash")]
fn took_at_least_half_as_long(world: &mut Hashing) {
    let against_hash = world
        .against_the_hash
        .expect("Nothing was checked against the hash.");
    let against_none = world
        .against_no_hash
        .expect("Nothing was checked against no hash.");
    assert!(
        against_none * 2 >= against_hash,
        "No hash took {against_none:?}, and a hash {against_hash:?}."
    );
}

// What choosing argon2id adds -----------------------------------------------

fn the_hash_says(world: &Hashing, cost: &str) -> u32 {
    let hash = world.hash(0);
    let parsed = PasswordHash::new(&hash).expect("a hash that can be read");
    parsed
        .params
        .get_decimal(cost)
        .unwrap_or_else(|| panic!("The hash says nothing of {cost}."))
}

#[then(expr = "the hash says it was made with {string}")]
fn made_with(world: &mut Hashing, algorithm: String) {
    let hash = world.hash(0);
    let parsed = PasswordHash::new(&hash).expect("a hash that can be read");
    assert_eq!(parsed.algorithm.as_str(), algorithm);
}

#[then(expr = "the hash says it costs at least {int} KiB of memory")]
fn costs_memory(world: &mut Hashing, memory: u32) {
    assert!(the_hash_says(world, "m") >= memory);
}

#[then(expr = "the hash says it costs at least {int} passes")]
fn costs_passes(world: &mut Hashing, passes: u32) {
    assert!(the_hash_says(world, "t") >= passes);
}

// A hash made some older way, by argon2 itself rather than the hasher, which makes only today's:
// today's way to begin with, changed a setting at a time by the steps after, and made when it is
// checked against.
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

impl Hashing {
    fn older_way(&mut self) -> &mut OlderWay {
        self.older_way
            .as_mut()
            .expect("No hash has been made some older way.")
    }

    fn that_hash(&self) -> String {
        let way = self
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

#[given(expr = "a hash of it made some older way")]
fn a_hash_made_some_older_way(world: &mut Hashing) {
    world.older_way = Some(OlderWay::default());
}

#[given(expr = "that way used {int} KiB of memory")]
fn that_way_used_memory(world: &mut Hashing, memory: u32) {
    world.older_way().memory = memory;
}

#[given(expr = "that way made {int} pass(es)")]
fn that_way_made_passes(world: &mut Hashing, passes: u32) {
    world.older_way().passes = passes;
}

#[given(expr = "that way used {int} lanes")]
fn that_way_used_lanes(world: &mut Hashing, lanes: u32) {
    world.older_way().lanes = lanes;
}

#[given(expr = "a hash of it made with version {int} of argon2")]
fn a_hash_made_with_version(world: &mut Hashing, version: u32) {
    let version = Version::try_from(version).expect("a version of argon2");
    world.older_way = Some(OlderWay {
        version,
        ..OlderWay::default()
    });
}

#[when(expr = "{string} is checked against that hash")]
async fn checked_against_that_hash(world: &mut Hashing, password: String) {
    let hash = world.that_hash();
    world.check(&password, Some(&hash)).await;
}

#[then(expr = "the hash should be made again")]
fn should_be_made_again(world: &mut Hashing) {
    assert!(
        world.checked().remake,
        "It says the hash need not be made again."
    );
}

// The old site's hashes, imported ---------------------------------------------

// The old site's hash of a password, made as the old site made one: a salt of its own, sixteen
// bytes taken from a fresh id's, and the two kept together in 52 characters.
fn old_hash_of(password: &str) -> String {
    use base64::Engine as _;
    let id = AccountId::mint();
    let bytes = hex::decode(id.uuid().replace('-', "")).expect("a uuid is hex");
    let salt = base64::engine::general_purpose::STANDARD.encode(bytes);
    let old_site = OldSitePasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt");
    let hash = old_site.hash_of(password, &salt);
    format!("{}{hash}{}", &salt[..4], &salt[4..])
}

#[given(expr = "the old site's hash of {string}")]
fn the_old_hash_of(world: &mut Hashing, password: String) {
    world.old_hash = Some(old_hash_of(&password));
}

#[given(expr = "the old site's hash of {string} with its accent typed after the letter")]
fn the_old_hash_as_letter_then_accent(world: &mut Hashing, password: String) {
    world.old_hash = Some(old_hash_of(&as_letter_then_accent(&password)));
}

#[given(expr = "an old hash {string}")]
fn an_old_hash(world: &mut Hashing, kept: String) {
    world.old_hash = Some(kept);
}

#[when(expr = "the old hash is imported")]
async fn the_old_hash_is_imported(world: &mut Hashing) {
    let old = world.old_hash.clone().expect("There is no old hash.");
    match world.application().import(&old).await {
        Ok(imported) => world.imported_hash = Some(imported),
        Err(failure) => {
            let code = failure.downcast_ref::<Refused>().map(Refused::code);
            world.refusal = Some(
                code.unwrap_or_else(|| panic!("It failed: {failure}"))
                    .to_owned(),
            );
        }
    }
}

impl Hashing {
    fn imported(&self) -> String {
        self.imported_hash
            .clone()
            .expect("Nothing has been imported.")
    }

    // What the imported hash holds after its mark and the account's salt: the argon2id hash of the
    // old hash.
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

#[then(expr = "the imported hash says it was imported")]
fn says_it_was_imported(world: &mut Hashing) {
    assert!(world.imported().starts_with(IMPORTED));
}

#[then(expr = "the imported hash does not contain the old hash")]
fn does_not_contain_the_old_hash(world: &mut Hashing) {
    let old = world.old_hash.clone().expect("There is no old hash.");
    let hash = &old[4..32];
    assert!(
        !world.imported().contains(hash),
        "The imported hash holds the old one."
    );
}

#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Hashing, code: String) {
    assert_eq!(
        world.refusal.as_deref(),
        Some(code.as_str()),
        "It was not refused."
    );
}

#[then(expr = "the imported hash says it costs at least {int} KiB of memory")]
fn imported_costs_memory(world: &mut Hashing, memory: u32) {
    assert!(world.imported_says("m") >= memory);
}

#[then(expr = "the imported hash says it costs at least {int} passes")]
fn imported_costs_passes(world: &mut Hashing, passes: u32) {
    assert!(world.imported_says("t") >= passes);
}

#[when(expr = "{string} is checked against the imported hash")]
async fn checked_against_the_imported_hash(world: &mut Hashing, password: String) {
    let imported = world.imported();
    world.check(&password, Some(&imported)).await;
}

#[when(
    expr = "{string} with its accent typed after the letter is checked against the imported hash"
)]
async fn checked_against_the_imported_hash_as_letter_then_accent(
    world: &mut Hashing,
    password: String,
) {
    let imported = world.imported();
    world
        .check(&as_letter_then_accent(&password), Some(&imported))
        .await;
}

#[when(expr = "the old hash is checked, as a password, against the imported hash")]
async fn the_old_hash_as_a_password(world: &mut Hashing) {
    let old = world.old_hash.clone().expect("There is no old hash.");
    let imported = world.imported();
    world.check(&old, Some(&imported)).await;
}

#[then(expr = "argon2id was asked once")]
fn argon2id_was_asked_once(world: &mut Hashing) {
    assert_eq!(world.asked_of_argon2, 1);
}

#[then(expr = "the old hasher was not asked")]
fn the_old_hasher_was_not_asked(world: &mut Hashing) {
    assert_eq!(world.asked_of_the_old_site, 0);
}

#[when(expr = "the hash is made again from {string}")]
async fn made_again(world: &mut Hashing, password: String) {
    let remade = world.hasher().hash(&password).await.expect("hashed");
    world.remade = Some(remade);
}

#[then(expr = "the hash made again does not say it was imported")]
fn made_again_is_ordinary(world: &mut Hashing) {
    let remade = world
        .remade
        .clone()
        .expect("The hash has not been made again.");
    assert!(!remade.starts_with(IMPORTED));
}

#[when(expr = "{string} is checked against the hash made again")]
async fn checked_against_the_hash_made_again(world: &mut Hashing, password: String) {
    let remade = world
        .remade
        .clone()
        .expect("The hash has not been made again.");
    world.check(&password, Some(&remade)).await;
}
