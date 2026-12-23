Feature: npm run dev says that building can take a while

  `npm run dev` builds three of the site's programs before the site is served: the
  build of the help and the build of the version, which `predev` runs, and
  the site itself, which `scripts/dev/dev.mjs` runs with cargo. The first time,
  and after a change to the code, each can take minutes, and cargo says
  nothing while it builds, so all that is on the screen is npm's line naming
  the script, and it looks as if it has stopped.

  So before anything is built, `scripts/dev/dev-warning.mjs` says what is about
  to be built and that it can take a while.

  Rule: The warning comes before anything is built

    Scenario: predev says it first
      When the scripts npm runs for npm run dev are read
      Then the first thing predev runs is the warning

  Rule: The warning says what can take a while

    Scenario Outline: The warning names <what>
      When the warning is shown
      Then the warning says "<what>"

      Examples:
        | what                   |
        | the help               |
        | the version            |
        | the site               |
        | can take a few minutes |
