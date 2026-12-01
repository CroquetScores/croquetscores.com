// The steps of breached_passwords.feature, carried out against the Have I Been Pwned check and a fake of the
// service. They are the steps of both the breached password check's feature and Have I Been Pwned's,
// so they are together in infrastructure/support/breach_checking.rs, where each is defined once. Not
// a harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
// (AI.md section 1).
#[path = "../infrastructure/support/breach_checking.rs"]
mod breach_checking;
#[path = "../infrastructure/support/fake_have_i_been_pwned.rs"]
mod fake_have_i_been_pwned;

use breach_checking::Checking;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    Checking::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/application/breached_passwords.feature"
        ))
        .await;
}
