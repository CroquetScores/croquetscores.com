Feature: The npm dependencies are checked for published security advisories

  `scripts/npm-audit.mjs` runs `npm audit` over `package-lock.json` and says
  whether a pull request, or main on its daily run, may go on. Dependabot moves
  the dependencies on and GitHub's alerts say when one has an advisory, but
  neither fails anything, so a dependency with a published problem was only
  seen by whoever read the alert.

  Every dependency in the lock file is checked, and not only those npm calls
  the site's: React is a dependency of development by npm's reckoning, and is
  built into the admin that is sent to an administrator's browser, and the
  tools that build the admin and the help run on main, where what they build
  is deployed. An advisory of high or critical severity fails the run; one of
  lower severity is reported and lets it pass, since npm's advisories, unlike
  RustSec's, always carry a severity, and the tools of the build bring in many
  findings of low reach that would otherwise fail every run until nobody read
  them.

  `npm audit` has no list of its own of what to leave out, so the script reads
  one, `npm-audit-ignore.json`, of advisories that do not reach the site, each
  with the reason it does not. An entry without a reason fails the run, so that
  an ignored advisory is a decision written down and not a habit; and so does
  an entry for an advisory no longer found, so that the list stays a list of
  what is true now.

  The scenarios give the script what `npm audit --json` would have said, rather
  than running npm, whose answer changes from one day to the next.

  Background:
    Given nothing is ignored

  Rule: An advisory of high or critical severity fails the run

    Scenario Outline: An advisory of <severity> severity
      Given npm audit reports the advisory "GHSA-aaaa-bbbb-cccc" of <severity> severity in "vite"
      When the audit is judged
      Then the audit fails
      And the audit says "GHSA-aaaa-bbbb-cccc"
      And the audit says "vite"

      Examples:
        | severity |
        | high     |
        | critical |

    Scenario Outline: An advisory of <severity> severity is reported and passes
      Given npm audit reports the advisory "GHSA-aaaa-bbbb-cccc" of <severity> severity in "semver"
      When the audit is judged
      Then the audit passes
      And the audit says "GHSA-aaaa-bbbb-cccc"
      And the audit says "semver"

      Examples:
        | severity |
        | moderate |
        | low      |
        | info     |

    Scenario: No advisory at all
      Given npm audit reports no advisories
      When the audit is judged
      Then the audit passes

    Scenario: npm audit could not be run
      Given npm audit failed, saying "request to https://registry.npmjs.org failed"
      When the audit is judged
      Then the audit fails
      And the audit says "request to https://registry.npmjs.org failed"

  Rule: An advisory written down as not reaching the site does not fail it

    Scenario: An ignored advisory is said to be ignored, and passes
      Given npm audit reports the advisory "GHSA-aaaa-bbbb-cccc" of high severity in "vite"
      And "GHSA-aaaa-bbbb-cccc" is ignored because "Only reaches the dev server, which is never deployed."
      When the audit is judged
      Then the audit passes
      And the audit says "GHSA-aaaa-bbbb-cccc"
      And the audit says "Only reaches the dev server, which is never deployed."

    Scenario: Ignoring one advisory does not ignore another
      Given npm audit reports the advisory "GHSA-aaaa-bbbb-cccc" of high severity in "vite"
      And npm audit reports the advisory "GHSA-dddd-eeee-ffff" of high severity in "vite"
      And "GHSA-aaaa-bbbb-cccc" is ignored because "Only reaches the dev server, which is never deployed."
      When the audit is judged
      Then the audit fails
      And the audit says "GHSA-dddd-eeee-ffff"

    Scenario: An advisory ignored without a reason fails
      Given npm audit reports the advisory "GHSA-aaaa-bbbb-cccc" of high severity in "vite"
      And "GHSA-aaaa-bbbb-cccc" is ignored because ""
      When the audit is judged
      Then the audit fails
      And the audit says "GHSA-aaaa-bbbb-cccc is ignored without a reason."

    Scenario: An ignored advisory that is no longer found fails
      Given npm audit reports no advisories
      And "GHSA-aaaa-bbbb-cccc" is ignored because "Only reaches the dev server, which is never deployed."
      When the audit is judged
      Then the audit fails
      And the audit says "GHSA-aaaa-bbbb-cccc is ignored, and npm audit no longer reports it."
