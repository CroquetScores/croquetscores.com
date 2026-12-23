Feature: Carrying out the application's features in two programs

  The features of specs/application are carried out by two programs, and not
  by a program to each steps file, as the domain's are (domain.feature). Those
  carried out against nothing but the application are carried out by
  `specs/application/application.rs`, a test target of the application's
  crate, run by `cargo test --locked --test application`. The rest are carried
  out against Postgres, which only the infrastructure may name, so they are
  carried out by `specs/application/over_postgres.rs`, a test target of the
  infrastructure's crate, run by
  `cargo test --locked --test application_over_postgres`. Both are made of the
  same parts as the domain's runner, and domain.feature says how one is told
  features and scenarios, what it refuses, and what it says of a run that
  fails.

  Each runner reads which steps files the other carries out from the modules
  the other declares, so that a steps file is a runner's to carry out unless
  it is the other's, and a feature is a runner's unless the steps beside it
  are the other's. A feature long enough to be split along its rules is a
  folder of features, named as the feature was, with its steps in it named as
  the folder is, and every feature in that folder is the steps' to carry out.

  The steps of the features over Postgres are shared, in support files of
  specs/application/support/ and specs/infrastructure/support/, and the runner
  over Postgres loads every one it carries out with at once. A step said in a
  feature is matched against every step its world defines, so two definitions
  for one world that match the same words make it ambiguous, and the
  scenarios that say it fail. So no step is defined twice for one world, under
  the same keyword, among what the runner loads: a step two files share is
  defined in one, and two steps that mean different things are worded
  differently. Two definitions match the same words where they are written
  the same, or where words a cucumber expression matches are matched by the
  other too, which is looked for with words made from each expression: for
  each parameter, words that parameter matches and others do too, such as a
  number, "first" and a quoted word for {word}, and each way of reading its
  optional text and alternatives. Words two regular expressions both match
  are not looked for. A step is defined by cucumber's attribute, by its short
  name or its whole one. What the runner loads is what it
  declares, and what each of those declares in turn, steps files included,
  though only the support among it is looked at: each steps file here defines
  its steps in support files of its own.

  Rule: A steps file is a runner's unless the other runner carries it out

    Scenario: A steps file the other runner carries out is not named
      Given a folder of steps files
      And in it the steps file "carried.steps.rs"
      And in it the steps file "elsewhere.steps.rs"
      And in it the steps file "forgotten.steps.rs"
      And the runner carries out "carried.steps.rs"
      And the other runner carries out "elsewhere.steps.rs"
      When the runner looks in that folder for steps it does not carry out
      Then it names "forgotten.steps.rs"
      And it does not name "elsewhere.steps.rs"
      And it does not name "carried.steps.rs"

    Scenario: A feature beside a steps file the other runner carries out is not named
      Given a folder of steps files
      And in it the feature "elsewhere.feature"
      And in it the feature "forgotten.feature"
      And the other runner carries out "elsewhere.steps.rs"
      When the runner looks in that folder for features nobody carries out
      Then it names "forgotten.feature"
      And it does not name "elsewhere.feature"

    Scenario: A feature in the folder of a steps file the other runner carries out, named as it is, is not named
      Given a folder of steps files
      And in it the feature "split/one_part.feature"
      And in it the feature "split/another_part.feature"
      And in it the feature "forgotten/a_part.feature"
      And the other runner carries out "split/split.steps.rs"
      When the runner looks in that folder for features nobody carries out
      Then it names "forgotten/a_part.feature"
      And it does not name "split/one_part.feature"
      And it does not name "split/another_part.feature"

    Scenario: Every steps file of specs/application is carried out by one of the two runners
      When the runner looks in specs/application for steps it does not carry out
      Then it names none

    Scenario: Every feature of specs/application is carried out by one of the two runners
      When the runner looks in specs/application for features nobody carries out
      Then it names none

    Scenario: Every steps file the runner carries out has features to carry out
      When the runner looks in specs/application for steps whose features are not there
      Then it names none

  Rule: No step is defined twice for one world

    Scenario: A step two files define for one world is named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[given(expr = "the reader signs in as {string}")]
        async fn signs_in(world: &mut Accounts, name: String) {}
        """
      And in it the support file "two.rs" holding
        """
        #[given(expr = "the reader signs in as {string}")]
        async fn signs_in_too(world: &mut Accounts, name: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Given the reader signs in as {string}, for Accounts, in one.rs and two.rs"

    Scenario: A step defined twice by regex, written across lines, is named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(
            regex = r#"^the page says (\d+) words$"#
        )]
        fn says(
            world: &mut Accounts,
            said: String,
        ) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(regex = r"^the page says (\d+) words$")]
        fn says_too(world: &mut Accounts, said: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Then ^the page says (\d+) words$, for Accounts, in one.rs and two.rs"

    Scenario: A step whose words another file's step matches too is named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(expr = "the first player answered is {string}")]
        fn first(world: &mut Accounts, name: String) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(expr = "the {word} player answered is {string}")]
        fn in_place(world: &mut Accounts, which: String, name: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Then the first player answered is {string} and the {word} player answered is {string}, for Accounts, in one.rs and two.rs"

    Scenario: A cucumber expression's optional text and alternatives are each looked at
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(regex = r"^(\d+) tournaments are answered$")]
        fn so_many(world: &mut Accounts, count: usize) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(expr = "{int} tournament(s) is/are answered")]
        fn so_many_too(world: &mut Accounts, count: usize) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Then ^(\d+) tournaments are answered$ and {int} tournament(s) is/are answered, for Accounts, in one.rs and two.rs"

    Scenario: Steps whose parameters match each other's words are named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(expr = "the {word} player is {string}")]
        fn one(world: &mut Accounts, which: String, name: String) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(expr = "the {string} player is {word}")]
        fn two(world: &mut Accounts, name: String, which: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Then the {string} player is {word} and the {word} player is {string}, for Accounts, in two.rs and one.rs"

    Scenario: Alternatives with optional text in them are each read as an expression
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(expr = "{int} player(s)/team(s) answered")]
        fn one(world: &mut Accounts, count: usize) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(expr = "{int} players answered")]
        fn two(world: &mut Accounts, count: usize) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Then {int} player(s)/team(s) answered and {int} players answered, for Accounts, in one.rs and two.rs"

    Scenario: A step defined by cucumber's whole name is looked at
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[cucumber::given(expr = "the reader signs in as {string}")]
        async fn signs_in(world: &mut Accounts, name: String) {}
        """
      And in it the support file "two.rs" holding
        """
        #[ given(expr = "the reader signs in as {string}")]
        async fn signs_in_too(world: &mut Accounts, name: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names "Given the reader signs in as {string}, for Accounts, in one.rs and two.rs"

    Scenario: Steps whose words differ are not named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[then(expr = "the first player answered is {string}")]
        fn first(world: &mut Accounts, name: String) {}
        """
      And in it the support file "two.rs" holding
        """
        #[then(expr = "the {word} public player answered is {string}")]
        fn in_place(world: &mut Accounts, which: String, name: String) {}
        """
      When the support files are looked at for steps defined twice
      Then it names none

    Scenario: The same step for two worlds is not named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[when("the request is sent")]
        async fn sent(world: &mut Accounts) {}
        """
      And in it the support file "two.rs" holding
        """
        #[when("the request is sent")]
        async fn sent(world: &mut Stores) {}
        """
      When the support files are looked at for steps defined twice
      Then it names none

    Scenario: The same words under two keywords are not named
      Given a folder of support files
      And in it the support file "one.rs" holding
        """
        #[given("the request is sent")]
        async fn sent(world: &mut Accounts) {}
        """
      And in it the support file "two.rs" holding
        """
        #[when("the request is sent")]
        async fn sending(world: &mut Accounts) {}
        """
      When the support files are looked at for steps defined twice
      Then it names none

    Scenario: No step the runner over Postgres loads is defined twice for one world
      When the support the runner over Postgres loads is looked at for steps defined twice
      Then it names none

  Rule: A run carries out the features it is told

    Scenario: Only the feature named by --input is carried out
      Given the run is told --input "specs/application/mediator/command.feature"
      When the runner is run
      Then the run passes
      And the run carries out the feature "What every command says about itself"
      And the run does not carry out the feature "Handing a request to the one thing that deals with it"
      And the run says it carried out the features of 1 steps file

  Rule: A run told --shard carries out its share of the steps files

    The runner over Postgres carries out a quarter of an hour of features, so
    CI and `npm run test:without-web` give each of their shards a share of it,
    rather than one shard all of it. `--shard 2/8` is the second of eight
    shares: every eighth steps file the runner lists, starting with the second,
    so that shards side by side carry out each steps file once. A share with
    no steps file in it passes, since the others hold them, but a run told
    features or scenarios that no steps file of any share has fails, as a run
    told no share does.

    Scenario: A share is every steps file in its place
      Given the run is told --shard "2/2"
      And steps "first.steps.rs" for "specs/application/mediator/command.feature"
      And their features fail
      And steps "second.steps.rs" for "specs/application/mediator.feature"
      And their features pass
      And steps "third.steps.rs" for "specs/application/layers.feature"
      And their features fail
      When the runner carries them out
      Then the run passes
      And the run says it carried out the features of 1 steps file

    Scenario: The first share starts with the first steps file
      Given the run is told --shard "1/2"
      And steps "first.steps.rs" for "specs/application/mediator/command.feature"
      And their features pass
      And steps "second.steps.rs" for "specs/application/mediator.feature"
      And their features fail
      And steps "third.steps.rs" for "specs/application/layers.feature"
      And their features pass
      When the runner carries them out
      Then the run passes
      And the run says it carried out the features of 2 steps files

    Scenario: A share with no steps file in it passes
      Given the run is told --shard "3/3"
      And steps "first.steps.rs" for "specs/application/mediator/command.feature"
      And their features fail
      And steps "second.steps.rs" for "specs/application/mediator.feature"
      And their features fail
      When the runner carries them out
      Then the run passes
      And the run says it carried out the features of 0 steps files

    Scenario: A share told a feature that is not there fails
      Given the run is told --shard "1/2"
      And the run is told --input "specs/application/nothing.feature"
      When the runner is run
      Then the run fails
      And the run says "Nothing matched what the run was told: --input 'specs/application/nothing.feature'"

    Scenario: A share told a feature in another share passes
      Given the run is told --shard "2/2"
      And steps "first.steps.rs" for "specs/application/mediator/command.feature"
      And their features pass
      And steps "second.steps.rs" for "specs/application/mediator.feature"
      And their features pass
      And the run is told --input "specs/application/mediator/command.feature"
      When the runner carries them out
      Then the run passes
      And the run says it carried out the features of 0 steps files

    Scenario Outline: A share that is not one is refused
      Given the run is told --shard "<share>"
      When the runner is run
      Then the run fails
      And the run says "--shard <share> is not a share: it is written as the share and how many there are, as 2/8."

      Examples:
        | share |
        | 0/2   |
        | 3/2   |
        | 2     |
        | a/b   |

  Rule: A run that fails says how to carry out its features again with the runner that carries them out

    Scenario: A steps file whose features fail is carried out again by the application's runner
      Given steps "failing.steps.rs" for "specs/application/mediator/command.feature"
      And their features fail
      When the runner carries them out
      Then the run fails
      And the run says to run "failing.steps.rs" again with:
        """
        cargo test --locked --test application -- --input 'specs/application/mediator/command.feature'
        """
