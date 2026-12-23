//! The imported hashes, as the scenarios make them: what the hashing features import, and what
//! signing in's accounts brought over by the import are kept with. Included by the steps of
//! both.
use base64::Engine as _;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_infrastructure::passwords::sha1_hasher::Sha1PasswordHasher;

/// The site-wide salt the scenarios' old hashes were made with: made up for them, so that the real
/// one stays out of the repository.
pub const SCENARIOS_SITE_SALT: &str = "{00000000-5CE4-4A10-8000-000000000001}";

/// An imported hash of a password, made as the sites the import came from made one: a salt
/// of its own, sixteen bytes taken from a fresh id's, and the two kept together in 52
/// characters.
///
/// # Panics
///
/// Never in practice: an id is a uuid, whose hex makes the sixteen bytes of a salt 24 characters
/// long, and the scenarios' site-wide salt is one the SHA-1 hasher takes.
pub fn old_hash_of(password: &str) -> String {
    let id = AccountId::mint();
    let bytes = hex::decode(id.uuid().replace('-', "")).expect("a uuid is hex");
    let salt = base64::engine::general_purpose::STANDARD.encode(bytes);
    let hasher = Sha1PasswordHasher::new(Some(SCENARIOS_SITE_SALT)).expect("a salt");
    let hash = hasher.hash_of(password, &salt);
    format!("{}{hash}{}", &salt[..4], &salt[4..])
}
