//! The Welsh catalogue held to English's, by the steps every language's feature shares.
#![warn(clippy::pedantic)]
#[path = "../support/catalogue.rs"]
mod catalogue;

use croquetscores_web::languages::welsh::WELSH;

fn main() {
    catalogue::run("Welsh", &WELSH);
}
