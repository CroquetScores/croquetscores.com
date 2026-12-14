Feature: Running the scenarios of the feature files a branch has changed

  `npm run test:changed` runs the scenarios in the feature files a branch has
  touched, and none of the others. A run of nothing must never read as passing,
  since a green run that ran nothing says something is covered when it is not.

  The Rust port is held to feature files of its own, under specs/rust, which
  cargo carries out (`npm run test:rust`) and Cucumber for JavaScript has no
  steps for. This is what is done about them. Where there are feature files
  for Cucumber to run it is started, which is not specified here.

  Rule: A Rust feature is left to cargo, and said so

    Scenario: A branch that changed only a Rust feature runs nothing and fails
      Given a repository with a main branch
      And the branch has a feature file "specs/rust/domain/events.feature"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "Every feature file that changed is a Rust one, so nothing was run here."
      And test:changed says "specs/rust/domain/events.feature"
      And test:changed says "npm run test:rust"
      And test:changed does not say "Running"

    Scenario: A Rust feature named with a leading dot is left to cargo as well
      Given a repository with a main branch
      And the branch has a feature file "specs/rust/domain/events.feature"
      When the changed scenarios are asked for by naming "./specs/rust/domain/events.feature"
      Then test:changed fails
      And test:changed says "Every feature file that changed is a Rust one, so nothing was run here."
      And test:changed does not say "Running"

  Rule: What is said of a branch with nothing to run does not deny a Rust feature changed

    Scenario: A Rust feature and a source file changed
      Given a repository with a main branch
      And the branch has a feature file "specs/rust/domain/events.feature"
      And the branch has a source file "src/thing.ts"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "No feature file that Cucumber for JavaScript runs has changed"
      And test:changed says "src/thing.ts"
      And test:changed does not say "No feature file has changed"

    Scenario: A source file changed and no feature file did
      Given a repository with a main branch
      And the branch has a source file "src/thing.ts"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "No feature file has changed"
      And test:changed says "src/thing.ts"

    Scenario: A file of the site changed and no feature file did
      Given a repository with a main branch
      And the branch has a source file "rust/crates/web/src/home.rs"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "No feature file has changed"
      And test:changed says "rust/crates/web/src/home.rs"
