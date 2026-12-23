@browser @postgres
Feature: The test dialog speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And the tournament "Spring Tests" starts on "2026-10-03"
    And the tournament "Spring Tests" finishes on "2026-10-05"
    And the tournament "Spring Tests" is for the sport "ac"
    And the tournament "Spring Tests" is played in the format "Teams"
    And "organiser@example.com" has added the team "Australia" to "Spring Tests"
    And "organiser@example.com" has added the team "England" to "Spring Tests"
    And "organiser@example.com" has added the team "Scotland" to "Spring Tests"

  Rule: Every word the dialog says is in the reader's language

    The test locale shows it (`language.feature`). The teams' names, and the
    name of the test said to be added, are what the manager typed, so they
    are not read for marks.

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the tests of "Spring Tests" are open
      When the way to add a test is pressed
      Then every word in the test dialog but the teams' names is in the test locale

    Scenario: A refused dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the tests of "Spring Tests" are open
      And the way to add a test is pressed
      When the test dialog is sent as it is
      Then the test dialog says what it refused
      And every word in the test dialog but the teams' names is in the test locale

  Rule: The dialog is laid out for a phone first

    Scenario: The dialog is no wider than the window
      Given the tests of "Spring Tests" are open
      When "Add Test" is pressed
      Then the test dialog is no wider than the window

    Scenario Outline: Each button can be pressed with a thumb
      Given the tests of "Spring Tests" are open
      When "Add Test" is pressed
      Then the button "<button>" is at least 44 pixels tall

      Examples:
        | button |
        | Add    |
        | Cancel |

    Scenario Outline: Each field can be pressed with a thumb
      Given the tests of "Spring Tests" are open
      When "Add Test" is pressed
      Then "<field>" is at least 44 pixels tall

      Examples:
        | field            |
        | Team A           |
        | Team B           |
        | Starts           |
        | Finishes         |
        | Expected Matches |
        | Best Of          |
        | Group            |

  Rule: A help icon leads to the help for adding or changing a test

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The dialog to add a test leads to the section on adding a test
      Given the tests of "Spring Tests" are open
      When "Add Test" is pressed
      Then the help icon leads to "/help/tournament-managers/teams-tournament/tests#adding-a-test"

    Scenario: The dialog to change a test leads to the section on changing a test
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then the help icon leads to "/help/tournament-managers/teams-tournament/tests#changing-a-test"
