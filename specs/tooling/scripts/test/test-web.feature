Feature: Running the features of specs/web in shards side by side

  `npm run test:web` runs `scripts/test/test-web.mjs`, which runs every feature
  of specs/web, and `npm test` runs it for them. The runner of specs/web runs
  one scenario at a time, since its scenarios share one site, and a run of all
  of them took the best part of an hour on one core while the others waited. So
  it is started several times side by side, each told one share of the
  features with `--shard`, as CI's shards are, and each with a site, a
  database and a browser of its own.

  Each shard writes to a folder of its own under reports/web-shards: what it
  said, and its reports, so that no shard writes over another's
  web-failed.txt. What the shards said is not printed as they say it, since
  several at once would be read as none; each is said as it finishes, and
  once all have, the scenarios that failed in any of them are named together
  and kept in reports/web-failed.txt, as one run would have kept them.

  There are half as many shards as the computer has cores, since each shard is
  a site, a database and a browser and not one process, and at least one. There
  are no more than four, since every shard's site holds connections to the one
  Postgres, which takes a hundred by default, and a shard holds a dozen or
  more. `--shards` says another number.

  What the sites of each shard were asked is kept in its own reports, and is
  gathered into reports/route-hits once all have finished, where
  `npm run test:routes` reads it.

  Scenarios here give the script a stand-in for the runner, a script of the
  scenario's own that is told what the runner would be told and says and
  keeps what the scenario says a shard of it did, so that no site, database
  or browser is started.

  Rule: Every share is run, side by side

    Scenario: Three shards
      When test-web is run with "--shards 3"
      Then the stand-in was run for "1/3"
      And the stand-in was run for "2/3"
      And the stand-in was run for "3/3"
      And every shard was started before any finished

    Scenario: Each shard has a reports folder of its own
      When test-web is run with "--shards 2"
      Then shard "1/2" was told the reports folder "reports/web-shards/1"
      And shard "2/2" was told the reports folder "reports/web-shards/2"

  Rule: The scenarios that failed in any shard are named together

    Scenario: Two shards each fail a scenario
      Given shard "1/3" fails "specs/web/a/a.feature:12  One"
      And shard "3/3" fails "specs/web/c/c.feature:40  Another"
      When test-web is run with "--shards 3"
      Then test-web fails
      And test-web says "specs/web/a/a.feature:12  One"
      And test-web says "specs/web/c/c.feature:40  Another"
      And reports/web-failed.txt names "specs/web/a/a.feature:12  One"
      And reports/web-failed.txt names "specs/web/c/c.feature:40  Another"

    Scenario: No shard fails
      When test-web is run with "--shards 3"
      Then test-web passes
      And reports/web-failed.txt names no scenario

    Scenario: A shard fails without naming a scenario
      Given shard "2/3" fails without naming a scenario
      When test-web is run with "--shards 3"
      Then test-web fails
      And test-web says "Shard 2/3 failed"
      And test-web says "reports/web-shards/2/output.txt"

  Rule: What each shard's sites were asked is gathered where the route check reads it

    Scenario: Two shards keep what their sites were asked
      When test-web is run with "--shards 2"
      Then reports/route-hits holds what shard "1/2" kept
      And reports/route-hits holds what shard "2/2" kept

  Rule: There are half as many shards as cores, and no more than four, unless told otherwise

    Scenario: Told nothing
      When test-web is run
      Then there was a shard for every two of the computer's cores, and no more than four

    Scenario Outline: --shards given what is not a number of shards
      When test-web is run with "--shards <shards>"
      Then test-web fails
      And test-web says "--shards is a whole number of at least 1, not <shards>"
      And the stand-in was not run

      Examples:
        | shards |
        | 0      |
        | -2     |
        | two    |
        | 1.5    |
