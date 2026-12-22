Feature: Running the scenarios of the feature files a branch has changed

  `npm run test:changed` runs the scenarios in the feature files a branch has
  touched, and none of the others. A run of nothing must never read as passing,
  since a green run that ran nothing says something is covered when it is not.

  Every feature file under specs/ but those of the repository's own tooling is
  the site's, which cargo carries out and Cucumber for JavaScript has no
  steps for. This is what is done about them. Where there are feature files
  for Cucumber to run it is started, which is not specified here.

  Rule: A feature of the site's is left to cargo, and said so

    Scenario: A branch that changed only a feature of the site's runs nothing and fails
      Given a repository with a main branch
      And the branch has a feature file "specs/domain/events.feature"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "Every feature file that changed is one of the site's, so nothing was run here."
      And test:changed says "specs/domain/events.feature"
      And test:changed says "cargo test --locked --test"
      And test:changed does not say "Running"

    Scenario: A feature of the site's named with a leading dot is left to cargo as well
      Given a repository with a main branch
      And the branch has a feature file "specs/domain/events.feature"
      When the changed scenarios are asked for by naming "./specs/domain/events.feature"
      Then test:changed fails
      And test:changed says "Every feature file that changed is one of the site's, so nothing was run here."
      And test:changed does not say "Running"

    Scenario: A feature of the site's beside the tooling's is left to cargo as well
      Given a repository with a main branch
      And the branch has a feature file "specs/infrastructure/migrate.feature"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "Every feature file that changed is one of the site's, so nothing was run here."
      And test:changed does not say "Running"

  Rule: What is said of a branch with nothing to run does not deny a feature of the site's changed

    Scenario: A feature of the site's and a source file changed
      Given a repository with a main branch
      And the branch has a feature file "specs/domain/events.feature"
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
      And the branch has a source file "src/crates/web/src/home.rs"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "No feature file has changed"
      And test:changed says "src/crates/web/src/home.rs"

    Scenario: A file the site reads changed and no feature file did
      Given a repository with a main branch
      And the branch has a source file "data/world-rankings/ac-world-ranking-events.csv"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "No feature file has changed"
      And test:changed says "data/world-rankings/ac-world-ranking-events.csv"

  Rule: Code that changed is pointed at the runner that covers it

    What is under src/ is the site's, the admin's and the help's, and what is
    under data/ is what the site reads, which only the site's features cover, and cargo
    carries those out, so naming one here would run nothing. A steps file in TypeScript is the tooling's, whose feature is run
    here.

    Scenario: A file of the site changed, and cargo is named
      Given a repository with a main branch
      And the branch has a source file "src/crates/web/src/home.rs"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "cargo test --locked --test"
      And test:changed does not say "npm run test:changed --"

    Scenario: A file the site reads changed, and cargo is named
      Given a repository with a main branch
      And the branch has a source file "data/world-rankings/ac-world-ranking-events.csv"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "cargo test --locked --test"
      And test:changed does not say "npm run test:changed --"

    Scenario: A page of the help changed, and cargo is named
      Given a repository with a main branch
      And the branch has a source file "src/help/english/index.md"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "cargo test --locked --test"
      And test:changed does not say "npm run test:changed --"

    Scenario: A file of the tooling's steps changed, and test:changed is named
      Given a repository with a main branch
      And the branch has a source file "specs/tooling/scripts/thing.steps.ts"
      When the changed scenarios are asked for
      Then test:changed fails
      And test:changed says "npm run test:changed --"
      And test:changed does not say "cargo test"
