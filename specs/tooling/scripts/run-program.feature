Feature: An npm script runs one of the site's programs on the server as well as on a developer's computer

  `scripts/run-program.mjs` runs one of the site's programs for an npm script,
  as `npm run db:access -- on` runs `croquetscores-database-access on`. On a
  developer's computer it builds the program with cargo first, so that a
  change to the code is built before it is run.

  The server has no cargo, on purpose (`docs/operations/deploying.md` §1), so
  there the build could not start, and the script said only that cargo could
  not be started. The npm name is the one remembered, and the one the
  documents use, so it is the one typed on the server, most often when the
  site is down for maintenance and `db:access` is the way to open it again.

  The programs the server runs are the ones a deploy brought into
  `src/target/release`, built by GitHub for that commit. The sign of them is
  the file `commit` beside them, which only a deploy brings: a developer's own
  `cargo build --release` makes the same folder with no such file, and an old
  program of theirs is not run in place of a build of the code in front of
  them. Where the deploy's programs are there, the script runs the one asked
  for and builds nothing. Where they were built from another commit than the
  one checked out, as after a checkout moved by hand, it refuses, since a
  program of another commit may not know the database the checkout's
  migrations made.

  Where there is neither cargo nor a deploy's programs, the script says so,
  and says what to run on the server instead.

  The scenarios run the script over a folder of their own, with a `commit`
  file where a deploy is said to have brought one, and stand in for cargo and
  git, so that nothing is built.

  Rule: Where a deploy brought the programs, the one asked for is run and nothing is built

    Scenario: The deploy's program is run
      Given a deploy brought the programs of commit "4c1d2e3f"
      And the checkout is at commit "4c1d2e3f"
      When the npm script runs "croquetscores-database-access" with "on"
      Then the deploy's "croquetscores-database-access" is run with "on"

    Scenario: Nothing is built where a deploy brought the programs
      Given a deploy brought the programs of commit "4c1d2e3f"
      And the checkout is at commit "4c1d2e3f"
      When the npm script runs "croquetscores-database-access" with "on"
      Then cargo is not run

    Scenario: The deploy's program ends the script as it ended
      Given a deploy brought the programs of commit "4c1d2e3f"
      And the checkout is at commit "4c1d2e3f"
      And the program ends with status 3
      When the npm script runs "croquetscores-database-access" with "on"
      Then the script ends with status 3

  Rule: Programs of another commit than the checkout's are refused

    Scenario: Programs of another commit are not run
      Given a deploy brought the programs of commit "4c1d2e3f"
      And the checkout is at commit "9a8b7c6d"
      When the npm script runs "croquetscores-database-access" with "on"
      Then no program is run

    Scenario: The refusal says why
      Given a deploy brought the programs of commit "4c1d2e3f"
      And the checkout is at commit "9a8b7c6d"
      When the npm script runs "croquetscores-database-access" with "on"
      Then the script fails
      And the script says "The programs in src/target/release were built from 4c1d2e3f, and the checkout is at 9a8b7c6d."

  Rule: With no deploy's programs, the program is built with cargo and then run

    Scenario: A release folder with no commit in it is not a deploy's
      Given a release build of the developer's own, with no commit
      When the npm script runs "croquetscores-database-access" with "on"
      Then cargo builds "croquetscores-database-access"

    Scenario: The program built is run
      Given no deploy brought the programs
      When the npm script runs "croquetscores-database-access" with "on"
      Then the debug build of "croquetscores-database-access" is run with "on"

  Rule: With neither cargo nor a deploy's programs, the script says what to run instead

    Scenario: No cargo and no deploy's programs fails
      Given no deploy brought the programs
      And cargo cannot be started
      When the npm script runs "croquetscores-database-access" with "on"
      Then the script fails

    Scenario: No cargo and no deploy's programs says there is no cargo
      Given no deploy brought the programs
      And cargo cannot be started
      When the npm script runs "croquetscores-database-access" with "on"
      Then the script says "This computer has no cargo to build croquetscores-database-access with, and no deploy has brought it."

    Scenario: No cargo and no deploy's programs says what to run on the server
      Given no deploy brought the programs
      And cargo cannot be started
      When the npm script runs "croquetscores-database-access" with "on"
      Then the script says "withsettings src/target/release/croquetscores-database-access on"
