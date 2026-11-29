Feature: Handing the feature files named to Cucumber, all but the Rust ones

  `scripts/run-cucumber.mjs` runs Cucumber for JavaScript over the in-process
  specs and `specs/web`, and every `npm run test:*` script goes through it. The
  Rust port's feature files, under specs/rust, are carried out by cargo
  (`npm run test:rust`) and Cucumber for JavaScript has no steps for them, so
  they are left out and said so.

  A run that has left out everything it was asked to run has run nothing, and a
  run of nothing must not read as passing. That is the one thing here that is
  refused, and only where nothing else was named: a Rust feature named beside
  others is left out and the others are run, which is not specified here since
  it starts Cucumber.

  Rule: A run asked for nothing but Rust features fails

    Scenario Outline: Only a Rust feature was named
      When the runner is asked for "<kind>" and "<named>"
      Then the runner fails
      And the runner says "Every feature file given is a Rust one, so nothing was run here."
      And the runner says "npm run test:rust"
      And the runner does not say "Total"

      Examples:
        | kind            | named                                          |
        | changed         | specs/rust/domain/events/events.feature        |
        | changed-browser | specs/rust/domain/events/events.feature        |
        | changed         | ./specs/rust/domain/events/events.feature      |
        | changed         | specs/rust/domain/events/events.feature:12     |
