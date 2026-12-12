//! The Norwegian catalogue held to English's, by the steps every language's feature shares.
#![warn(clippy::pedantic)]
#[path = "../support/catalogue.rs"]
mod catalogue;

use croquetscores_web::languages::norwegian::NORWEGIAN;

fn main() {
    catalogue::run("Norwegian", &NORWEGIAN);
}
