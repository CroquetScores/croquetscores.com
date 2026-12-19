Feature: Handing the feature files named to Cucumber, all but the site's

  `scripts/run-cucumber.mjs` runs Cucumber for JavaScript over the specs of the
  repository's own tooling, in specs/infrastructure/claude and
  specs/infrastructure/scripts, and `npm run test:tooling` and `npm run test:changed` go
  through it. Every other feature file under specs/ is the site's, carried
  out by cargo, and Cucumber for JavaScript has no steps
  for them, so they are left out and said so.

  A run that has left out everything it was asked to run has run nothing, and a
  run of nothing must not read as passing. That is refused where nothing else
  was named: a feature of the site's named beside others is left out and the others are
  run, which is not specified here since it starts Cucumber.

  A feature file may be named with the line of one of its scenarios, to run that
  scenario alone. Where Cucumber is started here it is only asked to try the
  scenarios, which reads each feature file and finds a step for every line of
  it without carrying any of them out, so a feature handed to Cucumber without
  the steps it is written in is undefined and fails.

  Rule: A run asked for nothing but the site's features fails

    Scenario Outline: Only a feature of the site's was named
      When the runner is asked for "<kind>" and "<named>"
      Then the runner fails
      And the runner says "Every feature file given is one of the site's, so nothing was run here."
      And the runner says "cargo test --locked --test"
      And the runner does not say "Total"

      Examples:
        | kind    | named                                           |
        | changed | specs/domain/events/events.feature              |
        | default | specs/domain/events/events.feature              |
        | changed | ./specs/domain/events/events.feature            |
        | changed | specs/domain/events/events.feature:12           |
        | changed | specs/domain/events/events.feature:12:30        |
        | changed | specs/infrastructure/migrate.feature            |
        | changed | specs/web/common/language/language.feature      |

  Rule: A changed run given no feature file fails

    A changed run runs the feature files it is given and no others, so given
    none it has nothing to run, and says so rather than reading as passing.

    Scenario: No feature file was named
      When the runner is asked for "changed"
      Then the runner fails
      And the runner says "No feature file was given, so nothing was run here."
      And the runner does not say "Total"

  Rule: A feature file named with a line runs the scenario on that line

    Scenario Outline: A feature file named with the line of a scenario
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the first scenario of "<feature>"
      Then the runner passes
      And the runner ran 1 scenario

      Examples:
        | feature                                            |
        | specs/infrastructure/scripts/stallWatch.feature    |
        | ./specs/infrastructure/scripts/stallWatch.feature  |
        | specs/infrastructure/claude/claude-guard.feature   |

    Scenario: A feature file named with the lines of two scenarios
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the first two scenarios of "specs/infrastructure/scripts/stallWatch.feature"
      Then the runner passes
      And the runner ran 2 scenarios

  Rule: A feature file named without a line runs every scenario in it

    Scenario: A feature file named whole
      Given the runner only tries the scenarios
      And a changed run
      When the runner is asked for the whole of "specs/infrastructure/scripts/stallWatch.feature"
      Then the runner passes
      And the runner ran more than 2 scenarios
