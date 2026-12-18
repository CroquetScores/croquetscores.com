Feature: Saying which scenarios failed, where it can be read after the run

  `specs/web/web.rs` runs the features of specs/web, one scenario at a time, and
  a run of all of them takes long enough that what it printed of a failure has
  scrolled out of the terminal by the end, or was never kept: its summary said
  how many failed and not which. Finding them meant running every one again.

  So a run that fails ends by naming each scenario that failed, with the
  feature file and the line it is on, and says how to run each again on its
  own. It writes the same names to `web-failed.txt` among the reports, in the
  folder `CUCUMBER_REPORTS_FOLDER` names or in `reports` where it names none,
  so that they can be read once the terminal is gone. Every run writes that
  file afresh, so the names in it are always those of the last run.

  Scenarios here run the runner over a feature of their own, written to a
  folder of the scenario's and not under specs/web, so that a run of specs/web
  does not run it. cucumber-rs reads a name to run as a regular expression,
  so the name said is escaped as one, and it is quoted for a shell. A scenario of it fails by having a step that no step
  definition matches, which the runner fails on.

  Rule: A run that fails names each scenario that failed

    Scenario: One scenario of two fails
      Given a feature named "Two scenarios"
      And in it a scenario "Passes" that passes
      And in it a scenario "Fails (as it's meant to)" that fails
      When the web runner is run over that feature
      Then the web runner fails
      And the web runner ends by naming "Fails (as it's meant to)" at the line it is on
      And the web runner does not end by naming "Passes"
      And the web runner says how to run "Fails (as it's meant to)" on its own, naming it so:
        """
        --name '^Fails \(as it'\''s meant to\)$'
        """

    Scenario: An example of a scenario outline fails
      Given a feature named "An outline"
      And in it a scenario outline "Fails" whose second example fails
      When the web runner is run over that feature
      Then the web runner fails
      And the web runner ends by naming "Fails" at the line of the second example

  Rule: The names are kept in web-failed.txt among the reports

    Scenario: A run that fails keeps the names
      Given a feature named "Two scenarios"
      And in it a scenario "Passes" that passes
      And in it a scenario "Fails" that fails
      When the web runner is run over that feature
      Then web-failed.txt names "Fails" at the line it is on
      And web-failed.txt does not name "Passes"

    Scenario: A run that passes leaves no names from the run before
      Given web-failed.txt names a scenario of an earlier run
      And a feature named "One scenario"
      And in it a scenario "Passes" that passes
      When the web runner is run over that feature
      Then the web runner passes
      And web-failed.txt names no scenario
