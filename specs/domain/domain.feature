Feature: Carrying out the domain's features in one program

  Every feature of specs/domain is carried out by one program,
  `specs/domain/domain.rs`, and not by a program to each steps file. Each of
  those programs was linked with all it stood on, and building and linking
  seventy of them was most of what a build of the domain's specs did. Each
  steps file is still a world of its own, which carries out its own features
  and no other's, so the runner runs them one after another.

  Cargo no longer lists the steps files, so it no longer says which of them
  are carried out, or fails where a steps file's features are not there. The
  runner says both instead, before anything else is run, and fails: a feature
  that nobody carries out would otherwise go unrun, and a run that left it out
  would read as passing.

  Rule: Every steps file under specs/domain is carried out

    Scenario: A steps file the runner does not carry out is named
      Given a folder of steps files
      And in it the steps file "carried.steps.rs"
      And in it the steps file "forgotten.steps.rs"
      And the runner carries out "carried.steps.rs"
      When the runner looks in that folder for steps it does not carry out
      Then it names "forgotten.steps.rs"
      And it does not name "carried.steps.rs"

    Scenario: A steps file in a folder within the folder is named
      Given a folder of steps files
      And in it the steps file "within/forgotten.steps.rs"
      When the runner looks in that folder for steps it does not carry out
      Then it names "within/forgotten.steps.rs"

    Scenario: The runner carries out every steps file of specs/domain
      When the runner looks in specs/domain for steps it does not carry out
      Then it names none

  Rule: Every feature under specs/domain is carried out by some steps

    Scenario: A feature that no steps carry out is named
      Given a folder of steps files
      And in it the feature "carried.feature"
      And in it the feature "forgotten.feature"
      And steps "carried.steps.rs" for "carried.feature" in that folder
      When the runner looks in that folder for features nobody carries out
      Then it names "forgotten.feature"
      And it does not name "carried.feature"

    Scenario: Every feature of specs/domain is carried out by some steps
      When the runner looks in specs/domain for features nobody carries out
      Then it names none

  Rule: Every steps file has features to carry out

    Scenario: Steps whose features are not there are named
      Given a folder of steps files
      And in it the feature "there.feature"
      And steps "found.steps.rs" for "there.feature" in that folder
      And steps "lost.steps.rs" for "gone.feature" in that folder
      When the runner looks for steps whose features are not there
      Then it names "lost.steps.rs"
      And it does not name "found.steps.rs"

    Scenario: Every steps file of specs/domain has features to carry out
      When the runner looks in specs/domain for steps whose features are not there
      Then it names none

  Rule: A run can be told which features and which scenarios

    As the runner of specs/web is told them: `--input` is a glob of feature
    files from the root of the repository, and `--name` a regular expression
    that a scenario's name is matched against. `--shard` is a share of the
    steps files, for a run split among shards side by side
    (application.feature). Anything else is refused,
    since a word the runner did not take would otherwise be dropped, and the
    run would quietly carry out more than was asked. A run told features or
    scenarios that match none fails, since a mistyped path or name would
    otherwise carry out nothing and read as passing.

    Scenario: Only the feature named by --input is carried out
      Given the run is told --input "specs/domain/id.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "Telling one thing from another"
      And the run does not carry out the feature "Refusing, by a code"

    Scenario: Only the scenario named by --name is carried out
      Given the run is told --input "specs/domain/id.feature"
      And the run is told --name "^Two new ids differ$"
      When the runner is run
      Then the run passes
      And the run carries out the scenario "Two new ids differ"
      And the run does not carry out the scenario "A new id begins with its kind"

    Scenario: A run told only --name carries out only the steps that have such a scenario
      Given the run is told --name "^Two new ids differ$"
      When the runner is run
      Then the run passes
      And the run says it carried out the features of 1 steps file

    Scenario: An example of an outline is chosen by the name it is carried out by
      Given the run is told --name "^Eire Cup has no groups$"
      When the runner is run
      Then the run passes
      And the run carries out the scenario "Eire Cup has no groups"
      And the run says it carried out the features of 1 steps file

    Scenario: A run told a feature that is not there fails
      Given the run is told --input "specs/domain/no_such.feature"
      When the runner is run
      Then the run fails
      And the run says nothing matched

    Scenario: A run told a name that no scenario has fails
      Given the run is told --name "^No scenario is called this$"
      When the runner is run
      Then the run fails
      And the run says nothing matched

    Scenario: A glob of --input carries out every feature it matches
      Given the run is told --input "specs/domain/{id,refused}.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "Telling one thing from another"
      And the run carries out the feature "Refusing, by a code"

    Scenario: Something else the runner is told is refused
      Given the run is told --tags "@wip"
      When the runner is run
      Then the run fails
      And the run says it does not take "--tags"

    Scenario: An option told twice is refused
      Given the run is told --input "specs/domain/id.feature"
      And the run is told --input "specs/domain/refused.feature"
      When the runner is run
      Then the run fails
      And the run says it is told "--input" once

  Rule: A run that fails names the steps whose features failed

    And says how to carry out their features again on their own, as a command
    to run in src/, since by the end of a run what was said of a failure as it
    happened has scrolled out of the terminal.

    Scenario: One steps file of two fails
      Given steps "passing.steps.rs" for "specs/domain/id.feature"
      And their features pass
      And steps "failing.steps.rs" for "specs/domain/refused.feature"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run names "failing.steps.rs" as failed
      And the run does not name "passing.steps.rs" as failed
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test domain -- --input 'specs/domain/refused.feature'
        """

    Scenario: The features of an aggregate are carried out again by their folder
      Given steps "failing.steps.rs" for the folder "specs/domain/accounts/account"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test domain -- --input 'specs/domain/accounts/account/**/*.feature'
        """

    Scenario: Steps none of whose features were chosen are not carried out
      Given the run is told --input "specs/domain/id.feature"
      And steps "passing.steps.rs" for "specs/domain/id.feature"
      And their features pass
      And steps "failing.steps.rs" for "specs/domain/refused.feature"
      And their features fail
      When the runner carries them out
      Then the run passes
      And the run says it carried out the features of 1 steps file

    Scenario: Every steps file that passes passes the run
      Given steps "passing.steps.rs" for "specs/domain/id.feature"
      And their features pass
      When the runner carries them out
      Then the run passes
