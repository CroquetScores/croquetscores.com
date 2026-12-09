Feature: The TypeScript site's footer says its version as the number alone

  specs/web/common/layout/layout.feature holds both sites to the footer's
  version, and lets it be followed by "-rust", since it knows the site only by
  its address and the Rust site says so after the number while the two are run
  side by side. That leaves nothing there to say the TypeScript site does not,
  so it is said here, of the footer as layout.ts draws it.

  Scenario: The footer carries the number and nothing after it
    Given a site running version 1234
    When the footer is drawn
    Then the footer carries the version "v1234"
