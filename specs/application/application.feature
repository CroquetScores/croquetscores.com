Feature: Carrying out the application's own features in one program

  The features of specs/application that are carried out against nothing but
  the application are carried out by one program,
  `specs/application/application.rs`, a test target of the application's
  crate, and not by a program to each steps file, as the domain's are
  (domain.feature). The runner is made of the same parts as the domain's, and
  domain.feature says how it is told features and scenarios, what it refuses,
  and what it says of a run that fails.

  The rest of the folder's features are carried out against Postgres, which
  only the infrastructure may name, so each is a test target of the
  infrastructure's crate, a program of its own that carries out the feature
  beside it. They are not yet carried out by one runner too, since what their
  steps say is not yet unambiguous when every one of them is loaded together.
  The runner reads which they are from the infrastructure's crate's manifest,
  so that a steps file is the runner's to carry out unless it is a test target
  there, and a feature is the runner's unless the steps beside it are.

  Rule: A steps file is the runner's unless it is a test target of the infrastructure's crate

    Scenario: A steps file that is another crate's test target is not named
      Given a folder of steps files
      And in it the steps file "carried.steps.rs"
      And in it the steps file "elsewhere.steps.rs"
      And in it the steps file "forgotten.steps.rs"
      And the runner carries out "carried.steps.rs"
      And "elsewhere.steps.rs" is a test target of another crate
      When the runner looks in that folder for steps it does not carry out
      Then it names "forgotten.steps.rs"
      And it does not name "elsewhere.steps.rs"
      And it does not name "carried.steps.rs"

    Scenario: A feature beside another crate's test target is not named
      Given a folder of steps files
      And in it the feature "elsewhere.feature"
      And in it the feature "forgotten.feature"
      And "elsewhere.steps.rs" is a test target of another crate
      When the runner looks in that folder for features nobody carries out
      Then it names "forgotten.feature"
      And it does not name "elsewhere.feature"

    Scenario: Every steps file of specs/application is carried out by the runner or the infrastructure's crate
      When the runner looks in specs/application for steps it does not carry out
      Then it names none

    Scenario: Every feature of specs/application is carried out by the runner or the infrastructure's crate
      When the runner looks in specs/application for features nobody carries out
      Then it names none

    Scenario: Every steps file the runner carries out has features to carry out
      When the runner looks in specs/application for steps whose features are not there
      Then it names none

  Rule: A run carries out the features it is told

    Scenario: Only the feature named by --input is carried out
      Given the run is told --input "specs/application/command.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "What every command says about itself"
      And the run does not carry out the feature "Handing a request to the one thing that deals with it"
      And the run says it carried out the features of 1 steps file

  Rule: A run that fails says how to carry out its features again with this runner

    Scenario: A steps file whose features fail is carried out again by the application's runner
      Given steps "failing.steps.rs" for "specs/application/command.feature"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test application -- --input 'specs/application/command.feature'
        """
