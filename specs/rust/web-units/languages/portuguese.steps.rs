//! The Portuguese catalogue held to English's, by the steps every language's feature shares.
#![warn(clippy::pedantic)]
#[path = "../support/catalogue.rs"]
mod catalogue;

use croquetscores_web::languages::portuguese::PORTUGUESE;

fn main() {
    catalogue::run("Portuguese", &PORTUGUESE);
}
