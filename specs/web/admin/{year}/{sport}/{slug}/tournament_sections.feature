@browser @postgres
Feature: The section bar of a tournament and its competitions

  A tournament's page and each of its competitions' pages (`view.feature`
  beneath each) have a section bar, which is for moving between pages
  (`docs/LAYOUT.md`). It leads to the tournament's page, as Tournament, and to the
  page of each of its competitions, by the competition's name, so that a
  manager or a scorer moves from the tournament to a competition and between
  competitions without going back through the Competitions tab.

  Tournament comes first, since the competitions are the tournament's, and the
  competitions follow in the tournament's order, the order its Competitions
  tab lists them in (`competitions_tab.feature`). Only the competitions in use
  are there: an archived competition's page refuses to open
  (`Tournament.CompetitionArchived`), so leading to it would lead nowhere.

  The page being read is marked, as the section bar marks the section being
  read (`docs/LAYOUT.md`): Tournament on the tournament's page, and the competition
  on its own. The bar is the same for a scorer as for a manager, since a
  scorer opens the competitions' pages too.

  Tournament and the bar's own name are words of the reader's language. A
  competition's name is what the manager typed, and nobody's language. The
  bar wraps rather than widening the page, as every section bar does, since
  the competitions are the tournament's own and hiding any would hide them.

  A tournament played by teams has tests where a Standard one has
  competitions (`add_test.feature`), and a test is one of its competitions, so
  its bar is the same bar: Tournament, then each test in use, in the
  tournament's order, by its name, its teams' short names, as "AUS v ENG",
  which is what a short name is for (`team_short_name.feature`). Each leads to
  the test's page, under "tests" rather than "competitions" (`view.feature`
  beneath the test), and the test is marked there.

  A team's page has the bar too (`view.feature` beneath the team), and a
  manager on one is moving between the teams, entering each one's players, so
  there the bar is Tournament and then each team in use in place of the
  tests, in the tournament's order, by its short name, as "AUS", which keeps
  the bar short on a phone, and the team being read is marked. An archived
  team's page refuses to open, so it is not there. The teams are on a team's
  page alone: a scorer has no team's page to go to, and the tournament's and
  the tests' pages are for moving between the tests.

  The admin draws the pages itself, so every scenario here runs scripts, and
  they are read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"

  Rule: The tournament's page leads to the tournament and each of its competitions

    Scenario: The tournament's page has a section bar
      When the page of "Spring Open" is opened
      Then the page has a section bar

    Scenario: The section bar offers the tournament
      When the page of "Spring Open" is opened
      Then the section "Tournament" is offered

    Scenario: The section bar offers each competition
      When the page of "Spring Open" is opened
      Then the section "Block A" is offered
      And the section "Final Stage" is offered

    Scenario: Tournament comes first
      When the page of "Spring Open" is opened
      Then the first section is "Tournament"

    Scenario: The competitions follow in the tournament's order
      When the page of "Spring Open" is opened
      Then the second section is "Block A"

    Scenario: The competitions follow in the tournament's order once one is moved
      Given "organiser@example.com" has moved the competition "Final Stage" in "Spring Open" up
      When the page of "Spring Open" is opened
      Then the second section is "Final Stage"

    Scenario: Tournament leads to the tournament's page
      When the page of "Spring Open" is opened
      Then the section "Tournament" leads to "/admin/2026/ac/spring-open"

    Scenario: A competition leads to its page
      When the page of "Spring Open" is opened
      Then the section "Block A" leads to "/admin/2026/ac/spring-open/competitions/block-a"

    Scenario: Pressing a competition opens its page
      Given the page of "Spring Open" is open
      When the section "Block A" is pressed
      Then the address is "/admin/2026/ac/spring-open/competitions/block-a"

    Scenario: Tournament is marked on the tournament's page
      When the page of "Spring Open" is opened
      Then the section "Tournament" is marked as current

    Scenario: No competition is marked on the tournament's page
      When the page of "Spring Open" is opened
      Then the section "Block A" is not marked as current

  Rule: A competition's page has the same section bar, with the competition marked

    Scenario: A competition's page has a section bar
      When the page of the competition "Block A" in "Spring Open" is opened
      Then the page has a section bar

    Scenario: A competition's page offers the tournament
      When the page of the competition "Block A" in "Spring Open" is opened
      Then the section "Tournament" is offered

    Scenario: A competition's page offers the other competitions
      When the page of the competition "Block A" in "Spring Open" is opened
      Then the section "Final Stage" is offered

    Scenario: The competition is marked on its own page
      When the page of the competition "Block A" in "Spring Open" is opened
      Then the section "Block A" is marked as current

    Scenario: Tournament is not marked on a competition's page
      When the page of the competition "Block A" in "Spring Open" is opened
      Then the section "Tournament" is not marked as current

    Scenario: Pressing Tournament goes back to the tournament's page
      Given the page of the competition "Block A" in "Spring Open" is open
      When the section "Tournament" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: Pressing another competition opens its page
      Given the page of the competition "Block A" in "Spring Open" is open
      When the section "Final Stage" is pressed
      Then the address is "/admin/2026/ac/spring-open/competitions/final-stage"

  Rule: Only the competitions in use are offered

    Scenario: An archived competition is not offered
      Given "organiser@example.com" has archived the competition "Final Stage" in "Spring Open"
      When the page of "Spring Open" is opened
      Then the section "Final Stage (1)" is not offered

    Scenario: A tournament with no competitions offers Tournament alone
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And "organiser@example.com" has archived the competition "Final Stage" in "Spring Open"
      When the page of "Spring Open" is opened
      Then 1 section is offered

  Rule: The bar says what the competitions are now

    A manager adds, changes, moves and archives competitions in the
    Competitions tab, on the same page as the bar. The bar is the way to a
    competition, so it follows the tab at once, rather than waiting for the
    page to be opened again.

    Scenario: A competition added is offered
      Given the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Block B" is typed as the "Name"
      When "Add" is pressed
      Then the section "Block B" is offered

    Scenario: A competition changed is offered by its new name
      Given the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block Z" is typed as the "Name"
      When "Save" is pressed
      Then the section "Block Z" is offered

    Scenario: A competition changed is no longer offered by its old name
      Given the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block Z" is typed as the "Name"
      When "Save" is pressed
      Then the section "Block A" is not offered

    Scenario: A competition archived is no longer offered
      Given the competitions of "Spring Open" are open
      When "Archive" is pressed on the competition "Block A"
      Then the section "Block A" is not offered

    Scenario: A competition restored is offered
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the competitions of "Spring Open" are open
      When "Restore" is pressed on the competition "Block A (1)"
      Then the section "Block A (1)" is offered

    Scenario: A competition moved up is offered in its new place
      Given the competitions of "Spring Open" are open
      When "Up" is pressed on the competition "Final Stage"
      Then the second section is "Final Stage"

  Rule: A scorer is offered the same

    Scenario: A scorer is offered the tournament
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page of "Spring Open" is opened
      Then the section "Tournament" is offered

    Scenario: A scorer is offered each competition
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page of "Spring Open" is opened
      Then the section "Block A" is offered
      And the section "Final Stage" is offered

  Rule: Every word the bar says is in the reader's language

    Scenario: Tournament is in the reader's language
      Given a browser that asks for "en-XA"
      When the page of "Spring Open" is opened
      Then the first section is in the test locale

    Scenario: The section bar is named in the reader's language
      Given a browser that asks for "en-XA"
      When the page of "Spring Open" is opened
      Then the section bar is named in the test locale

  Rule: The bar is laid out for a phone first

    The bar is as tall as every section bar is, its words with a little
    above and below (`docs/LAYOUT.md`), which clears the 24 pixels WCAG 2.2 asks
    of anything pressed. A competition's tile is only as wide as its name,
    with no minimum width, so that a short name does not stand in a wide tile.

    Scenario: A section can be pressed
      When the page of "Spring Open" is opened
      Then the section "Block A" is at least 24 pixels tall

    Scenario: A short name is not given a wider tile than it needs
      When the page of "Spring Open" is opened
      Then the section "Block A" is at most 100 pixels wide

    Scenario: Many competitions wrap rather than widening the page
      Given "organiser@example.com" has added the block "The Very Long Named Championship Block" to "Spring Open"
      And "organiser@example.com" has added the block "The Other Long Named Plate Block" to "Spring Open"
      When the page of "Spring Open" is opened
      Then the page is no wider than the window

  Rule: A tournament played by teams leads to the tournament and each of its tests

    Scenario: The section bar offers each test by its teams' short names
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of "Spring Tests" is opened
      Then the section "AUS v ENG" is offered

    Scenario: Tournament comes first in a tournament played by teams
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of "Spring Tests" is opened
      Then the first section is "Tournament"

    Scenario: The tests follow in the tournament's order
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "England" and "Australia" to "Spring Tests"
      And "organiser@example.com" has moved the competition "ENG v AUS" in "Spring Tests" up
      When the page of "Spring Tests" is opened
      Then the second section is "ENG v AUS"

    Scenario: A test leads to its page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of "Spring Tests" is opened
      Then the section "AUS v ENG" leads to "/admin/2026/ac/spring-tests/tests/aus-v-eng"

    Scenario: A test is called by a team's new short name
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "organiser@example.com" has given the team "Australia" of "Spring Tests" the short name "Oz"
      When the page of "Spring Tests" is opened
      Then the section "Oz v ENG" is offered

    Scenario: An archived test is not offered
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "organiser@example.com" has archived the competition "AUS v ENG" in "Spring Tests"
      When the page of "Spring Tests" is opened
      Then the section "AUS v ENG (1)" is not offered

    Scenario: A team is not offered
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      When the page of "Spring Tests" is opened
      Then the section "Australia" is not offered

  Rule: A test's page marks the test

    Scenario: The test is marked on its own page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of the test "AUS v ENG" in "Spring Tests" is opened
      Then the section "AUS v ENG" is marked as current

  Rule: A team's page leads to each team in use as well, and marks its team

    Scenario: A team's page offers each team by its short name
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "ENG" is offered

    Scenario: The teams follow Tournament
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the second section is "AUS"

    Scenario: The tests are not offered on a team's page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "AUS v ENG" is not offered

    Scenario: The teams are in the tournament's order
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has moved the team "England" in "Spring Tests" up
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the second section is "ENG"

    Scenario: A team leads to its page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "ENG" leads to "/admin/2026/ac/spring-tests/teams/eng"

    Scenario: The team is marked on its own page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "AUS" is marked as current

    Scenario: Tournament is not marked on a team's page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "Tournament" is not marked as current

    Scenario: An archived team is not offered on a team's page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has archived the team "England" in "Spring Tests"
      When the page of the team "Australia" in "Spring Tests" is opened
      Then the section "ENG" is not offered

    Scenario: The teams are not offered on a test's page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the page of the test "AUS v ENG" in "Spring Tests" is opened
      Then the section "AUS" is not offered

    Scenario: Pressing another team opens its page
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament "Spring Tests" starts on "2026-10-03"
      And the tournament "Spring Tests" is for the sport "ac"
      And the tournament "Spring Tests" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And the page of the team "Australia" in "Spring Tests" is open
      When the section "ENG" is pressed
      Then the address is "/admin/2026/ac/spring-tests/teams/eng"

