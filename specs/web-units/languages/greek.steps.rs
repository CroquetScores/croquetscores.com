//! The Greek catalogue held to English's, by the steps every language's feature shares.
use crate::catalogue;

use croquetscores_web::languages::greek::GREEK;

/// What the runner carries out of these steps: `greek.feature`, by the steps every language's
/// feature shares.
pub fn carried_out() -> crate::runner::Carried {
    catalogue::carried("Greek", &GREEK)
}
