//! The Welsh catalogue held to English's, by the steps every language's feature shares.
use crate::catalogue;

use croquetscores_web::languages::welsh::WELSH;

/// What the runner carries out of these steps: `welsh.feature`, by the steps every language's
/// feature shares.
pub fn carried_out() -> crate::runner::Carried {
    catalogue::carried("Welsh", &WELSH)
}
