Feature: Handing the feature files named to Cucumber, all but the Rust ones

  `scripts/run-cucumber.mjs` runs Cucumber for JavaScript over the in-process
  specs and `specs/web`, and every `npm run test:*` script goes through it. The
  Rust port's feature files, under specs/rust, are carried out by cargo
  (`npm run test:rust`) and Cucumber for JavaScript has no steps for them, so
  they are left out and said so.

  A run that has left out everything it was asked to run has run nothing, and a
  run of nothing must not read as passing. That is refused where nothing else
  was named: a Rust feature named beside others is left out and the others are
  run, which is not specified here since it starts Cucumber.

  A feature file may be named with the line of one of its scenarios, to run that
  scenario alone. Where Cucumber is started here it is only asked to try the
  scenarios, which reads each feature file and finds a step for every line of
  it without carrying any of them out, so a feature handed to the family whose
  steps it does not have is undefined and fails.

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
        | changed         | specs/rust/domain/events/events.feature:12:30  |

  Rule: A changed run given no feature file fails

    A changed run runs the feature files it is given and no others, so given
    none it has nothing to run, and says so rather than reading as passing.

    Scenario Outline: No feature file was named
      When the runner is asked for "<kind>"
      Then the runner fails
      And the runner says "No feature file was given, so nothing was run here."
      And the runner does not say "Total"

      Examples:
        | kind            |
        | changed         |
        | changed-browser |

  Rule: A feature file named with a line runs the scenario on that line

    Scenario Outline: A feature file named with the line of a scenario
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the first scenario of "<feature>"
      Then the runner passes
      And the runner ran 1 scenario

      Examples:
        | feature                                         |
        | specs/web/common/language/language.feature      |
        | ./specs/web/common/language/language.feature    |
        | specs/infrastructure/scripts/stallWatch.feature |

    Scenario: A feature file named with the lines of two scenarios
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the first two scenarios of "specs/web/common/language/language.feature"
      Then the runner passes
      And the runner ran 2 scenarios

  Rule: A feature file named without a line runs every scenario in it

    Scenario: A feature file named whole
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the whole of "specs/web/common/language/language.feature"
      Then the runner passes
      And the runner ran more than 2 scenarios
