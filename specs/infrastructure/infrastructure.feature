Feature: Carrying out the infrastructure's features in one program

  The features of specs/infrastructure are carried out by one program,
  `specs/infrastructure/infrastructure.rs`, a test target of the
  infrastructure's crate run by `cargo test --locked --test infrastructure`,
  and not by a program to each steps file, each of which was linked with all
  the infrastructure stands on and made a template database of its own. It is
  made of the same parts as the domain's runner: domain.feature says how one
  is told features and scenarios, what it refuses, and what it says of a run
  that fails, and application.feature how it is told a share of its steps
  files, which CI's shards and those of `npm run test:without-web` each carry
  out a share of. Each steps file is a module of it and still carries out its
  own features with its own world, one steps file after another, those that
  need a runtime on one, so that the template is made once for the run.

  The features of the repository's own tooling are in specs/tooling/, and
  are Cucumber.js's and not the runner's. A feature with steps of
  Cucumber.js's beside it, a `.steps.ts` file named as it is, is left out
  wherever it is, so that one put here is not taken for the runner's.

  Rule: Every feature of specs/infrastructure is the runner's but the tooling's

    Scenario: A feature beside steps of Cucumber.js's is not named
      Given a folder of steps files
      And in it the feature "tooling.feature"
      And in it the steps of Cucumber.js's "tooling.steps.ts"
      And in it the feature "forgotten.feature"
      When the runner looks in that folder for features nobody carries out
      Then it names "forgotten.feature"
      And it does not name "tooling.feature"

    Scenario: Every steps file of specs/infrastructure is carried out by the runner
      When the runner looks in specs/infrastructure for steps it does not carry out
      Then it names none

    Scenario: Every feature of specs/infrastructure is carried out by the runner or by Cucumber.js
      When the runner looks in specs/infrastructure for features nobody carries out
      Then it names none

    Scenario: Every steps file the runner carries out has features to carry out
      When the runner looks in specs/infrastructure for steps whose features are not there
      Then it names none

  Rule: No step is defined twice for one world

    Every step the runner loads is matched against every feature it carries
    out, so two definitions for one world that match the same words make a
    step said in a feature ambiguous, as application.feature says of the
    runner over Postgres. The steps files here define steps of their own as
    well as those of their support files, so they are looked at too: what the
    runner loads is what it declares, steps files and support alike, and what
    each of those declares in turn. application.feature says how two
    definitions are found to match the same words.

    Scenario: A step a steps file and a support file both define for one world is named
      Given a folder of support files
      And in it the support file "support.rs" holding
        """
        #[given(expr = "the moment {string}")]
        fn the_moment(world: &mut HeldTournaments, moment: String) {}
        """
      And in it the support file "added.steps.rs" holding
        """
        #[given(expr = "the moment {string}")]
        fn the_moment(world: &mut HeldTournaments, written: String) {}
        """
      And in it a runner that declares "support.rs"
      And the runner in it declares "added.steps.rs"
      When what the runner in it loads is looked at for steps defined twice
      Then it names "Given the moment {string}, for HeldTournaments, in added.steps.rs and support.rs"

    Scenario: No step the infrastructure's runner loads is defined twice for one world
      When what the infrastructure's runner loads is looked at for steps defined twice
      Then it names none

  Rule: No two worlds the runner loads have one name

    Steps are told apart by the name of the world each is for, as the files
    say it, so two worlds of one name would have their steps read as one
    world's, and a step each defined once would be named as defined twice,
    or two that clash would be missed. So each world the runner loads has a
    name of its own.

    Scenario: Two worlds of one name are named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[derive(Debug, Default, World)]
        struct Script {}
        """
      And in it the support file "two.rs" holding
        """
        #[derive(Debug, Default, cucumber::World)]
        #[world(init = Self::new)]
        pub struct Script {}
        """
      When the support files are looked at for worlds named twice
      Then it names "Script, in one.rs and two.rs"

    Scenario: Worlds of names of their own are not named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[derive(Debug, Default, World)]
        struct Script {}
        """
      And in it the support file "two.rs" holding
        """
        #[derive(Debug, Default, World)]
        struct Sending {}
        """
      When the support files are looked at for worlds named twice
      Then it names none

    Scenario: No two worlds the infrastructure's runner loads have one name
      When the worlds the infrastructure's runner loads are looked at for names given twice
      Then it names none

  Rule: A run carries out the features it is told

    Scenario: Only the feature named by --input is carried out
      Given the run is told --input "specs/infrastructure/keys/crypto_api_keys.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "The keys an app uses in place of a password"
      And the run does not carry out the feature "Checking a password against an imported SHA-1 hash"
      And the run says it carried out the features of 1 steps file

  Rule: A run that fails says how to carry out its features again with the infrastructure's runner

    Scenario: A steps file whose features fail is carried out again by the infrastructure's runner
      Given steps "failing.steps.rs" for "specs/infrastructure/keys/crypto_api_keys.feature"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test infrastructure -- --input 'specs/infrastructure/keys/crypto_api_keys.feature'
        """
