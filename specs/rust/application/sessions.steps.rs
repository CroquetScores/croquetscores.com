// The steps of sessions.feature, carried out against a stand-in kept in memory, since the port
// keeps sessions nowhere else yet. The steps are the application's, in
// application/support/keeping_sessions.rs; the stand-in is in
// application/support/sessions_in_memory.rs; and this puts the two together. Not a harness of
// cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
// section 1).
#[path = "support/keeping_sessions.rs"]
mod keeping_sessions;
#[path = "support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "support/sessions_in_memory.rs"]
mod sessions_in_memory;

use cucumber::World;
use keeping_sessions::KeepingSessions;

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(KeepingSessions::cucumber().fail_on_skipped().run_and_exit(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/sessions.feature"
        ),
    ));
}
