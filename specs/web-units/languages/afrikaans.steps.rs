//! The Afrikaans catalogue held to English's, by the steps every language's feature shares.
use crate::catalogue;

use croquetscores_web::languages::afrikaans::AFRIKAANS;

/// What the runner carries out of these steps: `afrikaans.feature`, by the steps every language's
/// feature shares.
pub fn carried_out() -> crate::runner::Carried {
    catalogue::carried("Afrikaans", &AFRIKAANS)
}
