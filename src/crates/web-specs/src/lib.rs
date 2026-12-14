//! What knows the Rust site only by its address. The specs of the website alone are the runner in
//! `specs/rust/web/web.rs`, this crate's one test target, which starts the site with [`site`] and
//! names nothing else of the crate but what its steps hold the help's pictures to. The program
//! `croquetscores-help-screenshots` is [`help_screenshots`], which starts the site the same way.
//! Nothing here depends on the repository's other crates, so that neither can reach for the
//! site's code.
pub mod help_screenshots;
pub mod site;
