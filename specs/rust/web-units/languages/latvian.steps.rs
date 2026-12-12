//! The Latvian catalogue held to English's, by the steps every language's feature shares.
#![warn(clippy::pedantic)]
#[path = "../support/catalogue.rs"]
mod catalogue;

use croquetscores_web::languages::latvian::LATVIAN;

fn main() {
    catalogue::run("Latvian", &LATVIAN);
}
