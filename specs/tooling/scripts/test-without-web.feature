Feature: Running the site's features but those of specs/web in shards side by side

  `npm run test:without-web` runs `scripts/test/test-without-web.mjs`, which
  runs every feature of the site's but those of specs/web, and `npm test` runs
  it for them. Those of specs/domain, specs/infrastructure and specs/web-units
  are carried out by a test target each, and those of specs/application by two,
  and cargo runs them one after another, so the computer's other cores waited
  while it did. So they are shared out among shards that run side by side, as
  CI's are: the runners that carry out a share each to every shard, and the
  other targets, in the order of their names, to each shard in turn.

  The targets are built once, by cargo, before any is run, and then each shard
  runs its targets' programs itself, one after another, each in its crate's
  folder as cargo would, rather than asking cargo to, since every cargo but
  one would wait on the lock of the build.

  Each shard writes what its targets say to reports/without-web-shards, in a folder
  of its own, and is said as it finishes. Once all have, the targets that
  failed in any are named together, each with the command that runs it again
  on its own, and kept in reports/without-web-failed.txt.

  There are as many shards as `npm run test:web` has, for the same reason:
  half as many as the computer has cores, at least one and no more than four,
  since the features that are run against Postgres each hold connections to
  it, and it takes a hundred. `--shards` says another number.

  Scenarios here give the script the targets in place of building them: a
  list of the scenario's own, each a stand-in that records what it was run as
  and passes or fails as the scenario says.

  Rule: Every target is run once, in shards side by side

    Background:
      Given the targets "alpha", "bravo", "charlie" and "delta" of the crate "croquetscores-domain"

    Scenario: Four targets in two shards
      When test-without-web is run with "--shards 2"
      Then "alpha" was run once
      And "bravo" was run once
      And "charlie" was run once
      And "delta" was run once
      And "alpha" and "bravo" were run side by side
      And "alpha" was run before "charlie"

    Scenario: A target is run in its crate's folder
      When test-without-web is run with "--shards 2"
      Then "alpha" was run in the folder of the crate "croquetscores-domain"

    Scenario: Each shard says what its targets said in a folder of its own
      When test-without-web is run with "--shards 2"
      Then "reports/without-web-shards/1/output.txt" holds what "alpha" said
      And "reports/without-web-shards/2/output.txt" holds what "bravo" said

  Rule: The targets that failed in any shard are named together

    Background:
      Given the targets "alpha", "bravo", "charlie" and "delta" of the crate "croquetscores-domain"

    Scenario: Two targets fail
      Given "bravo" fails
      And "charlie" fails
      When test-without-web is run with "--shards 2"
      Then test-without-web fails
      And test-without-web says "cargo test --locked -p croquetscores-domain --test bravo"
      And test-without-web says "cargo test --locked -p croquetscores-domain --test charlie"
      And reports/without-web-failed.txt names "cargo test --locked -p croquetscores-domain --test bravo"
      And reports/without-web-failed.txt names "cargo test --locked -p croquetscores-domain --test charlie"

    Scenario: No target fails
      When test-without-web is run with "--shards 2"
      Then test-without-web passes
      And reports/without-web-failed.txt names no target

  Rule: The largest runners are run in every shard, each told its share

    The runner of specs/application's features over Postgres,
    application_over_postgres, carries out a quarter of an hour of features,
    that of specs/infrastructure's, infrastructure, several minutes of them,
    and that of specs/web-units', web_units, the features of the whole web
    crate, so none is given to one shard whole, as the other targets are:
    every shard runs each first, told its share with --shard
    (application.feature, infrastructure.feature, web_units.feature), and the
    other targets are shared out among the shards as before. A share that
    fails is named with the command that runs that share again.

    Background:
      Given the targets "alpha", "bravo", "charlie" and "delta" of the crate "croquetscores-domain"
      And the target "application_over_postgres" of the crate "croquetscores-infrastructure"
      And the target "infrastructure" of the crate "croquetscores-infrastructure"
      And the target "web_units" of the crate "croquetscores-web"

    Scenario: Every shard runs its share of each of the largest runners
      When test-without-web is run with "--shards 2"
      Then "application_over_postgres" was run told "--shard 1/2"
      And "application_over_postgres" was run told "--shard 2/2"
      And "infrastructure" was run told "--shard 1/2"
      And "infrastructure" was run told "--shard 2/2"
      And "web_units" was run told "--shard 1/2"
      And "web_units" was run told "--shard 2/2"
      And "alpha" was run once
      And "bravo" was run once
      And "charlie" was run once
      And "delta" was run once
      And "alpha" was run before "charlie"

    Scenario: A share of a runner over Postgres that fails is named with its share
      Given "application_over_postgres" fails
      When test-without-web is run with "--shards 2"
      Then test-without-web fails
      And test-without-web says "cargo test --locked -p croquetscores-infrastructure --test application_over_postgres -- --shard 1/2"
      And test-without-web says "cargo test --locked -p croquetscores-infrastructure --test application_over_postgres -- --shard 2/2"

    Scenario: A share of the infrastructure's runner that fails is named with its share
      Given "infrastructure" fails
      When test-without-web is run with "--shards 2"
      Then test-without-web fails
      And test-without-web says "cargo test --locked -p croquetscores-infrastructure --test infrastructure -- --shard 1/2"
      And test-without-web says "cargo test --locked -p croquetscores-infrastructure --test infrastructure -- --shard 2/2"

    Scenario: A share of the website's runner that fails is named with its share
      Given "web_units" fails
      When test-without-web is run with "--shards 2"
      Then test-without-web fails
      And test-without-web says "cargo test --locked -p croquetscores-web --test web_units -- --shard 1/2"
      And test-without-web says "cargo test --locked -p croquetscores-web --test web_units -- --shard 2/2"

  Rule: There are half as many shards as cores, and no more than four, unless told otherwise

    Background:
      Given the targets "alpha", "bravo", "charlie" and "delta" of the crate "croquetscores-domain"

    Scenario: Told nothing
      When test-without-web is run
      Then there were as many shards as test-web would have

    Scenario Outline: --shards given what is not a number of shards
      When test-without-web is run with "--shards <shards>"
      Then test-without-web fails
      And test-without-web says "--shards is a whole number of at least 1, not <shards>"
      And no target was run

      Examples:
        | shards |
        | 0      |
        | two    |
