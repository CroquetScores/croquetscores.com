// The steps of failed_sign_ins.feature, carried out against a stand-in kept in memory, since the
// port has no record of its own yet. The steps are in application/support/counting_sign_ins.rs,
// what stands behind them in application/support/failed_sign_ins_in_memory.rs, and this puts the
// two together. Not a harness of cargo's: cucumber reads the feature and calls them, and there are
// no tests besides (AI.md section 1).
#[path = "support/counting_sign_ins.rs"]
mod counting_sign_ins;
#[path = "support/failed_sign_ins_in_memory.rs"]
mod failed_sign_ins_in_memory;
#[path = "support/opaque.rs"]
#[allow(dead_code)]
mod opaque;

use counting_sign_ins::Counting;
use cucumber::World;

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Counting::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/application/failed_sign_ins.feature"
    )));
}
