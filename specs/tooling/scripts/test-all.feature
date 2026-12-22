Feature: Running every feature, and refusing to run part of them

  `npm test` runs `scripts/test/test-all.mjs`, which builds the admin and the
  help, which the scenarios of specs/web are run against, and then runs every
  feature of the tooling, every feature of the site's but those of specs/web in
  shards side by side (test-without-web.feature), and those of specs/web in
  shards side by side (test-web.feature), stopping at the first of them that
  fails. That run is not specified here, since a scenario that started it would
  run every other scenario, this one's own included.

  npm adds whatever follows `npm test` to the end of the script it runs. Where
  the script ended in `cargo test`, that reached cargo as a filter on the
  names of the tests, and a run of a few of them read as passing as if it had
  been a run of all of them. A run of all of them has nothing to be told, so
  anything it is given is refused before anything is built or run, and the
  runners that do take arguments are named.

  Rule: Given anything at all, it runs nothing and fails

    Scenario Outline: Arguments were given
      When test-all is given "<given>"
      Then test-all fails
      And test-all says "npm test takes no arguments, and was given: <given>"
      And test-all says "npm run test:tooling"
      And test-all says "npm run test:without-web"
      And test-all says "npm run test:web"
      And test-all ran nothing

      Examples:
        | given                                       |
        | --parallel=2                                |
        | 2                                           |
        | specs/web/common/language/language.feature  |
