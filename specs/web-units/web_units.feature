Feature: Carrying out the website's features in one program

  The features of specs/web-units are carried out by one program,
  `specs/web-units/web_units.rs`, a test target of the web crate run by
  `cargo test --locked --test web_units`, and not by a program to each steps
  file, each of which was linked with the whole site and all it stands on. It
  is made of the same parts as the infrastructure's runner, and
  infrastructure.feature says what those parts do: which features they leave
  to Cucumber.js, how a step defined twice and a world named twice are found,
  and how a share of the steps files is carried out. Each steps file is a
  module of it and still carries out its own features with its own world, one
  steps file after another, those that need a runtime on one, so that the
  template the scenarios' databases are made from is made once for the run,
  and the browser is started once.

  Rule: Every feature of specs/web-units is the runner's

    Scenario: Every steps file of specs/web-units is carried out by the runner
      When the runner looks in specs/web-units for steps it does not carry out
      Then it names none

    Scenario: Every feature of specs/web-units is carried out by the runner
      When the runner looks in specs/web-units for features nobody carries out
      Then it names none

    Scenario: Every steps file the runner carries out has features to carry out
      When the runner looks in specs/web-units for steps whose features are not there
      Then it names none

  Rule: No step is defined twice for one world

    Every step the runner loads is matched against every feature it carries
    out, so two definitions for one world that match the same words make a
    step said in a feature ambiguous. The steps files of the features that
    open a page in a browser each define steps of their own for one world,
    `Browsing`, so that is where two would most likely meet.

    Scenario: No step the website's runner loads is defined twice for one world
      When what the website's runner loads is looked at for steps defined twice
      Then it names none

  Rule: No two worlds the runner loads have one name

    Steps are told apart by the name of the world each is for, so each world
    the runner loads has a name of its own, as infrastructure.feature says.

    Scenario: No two worlds the website's runner loads have one name
      When the worlds the website's runner loads are looked at for names given twice
      Then it names none

  Rule: A run carries out the features it is told

    Scenario: Only the feature named by --input is carried out
      Given the run is told --input "specs/web-units/requests/address_to_log.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "The address a request is logged with"
      And the run does not carry out the feature "Sending a reader back where they came from"
      And the run says it carried out the features of 1 steps file

  Rule: A run that fails says how to carry out its features again with the website's runner

    Scenario: A steps file whose features fail is carried out again by the website's runner
      Given steps "failing.steps.rs" for "specs/web-units/requests/address_to_log.feature"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test web_units -- --input 'specs/web-units/requests/address_to_log.feature'
        """
