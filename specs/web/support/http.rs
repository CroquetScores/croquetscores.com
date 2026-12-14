//! What the site is asked with when a scenario asks it without a browser: one client for the run,
//! which follows no redirect, so that what is read is what the site sent, and goes through no
//! proxy, since the site is on this machine and a proxy the machine is told of would not reach it.
//! Node's `fetch`, which the TypeScript harness asks with, goes through none either.
use std::sync::LazyLock;

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
        .expect("a client to ask the site with")
});

/// The run's client.
pub fn client() -> &'static reqwest::Client {
    &CLIENT
}
