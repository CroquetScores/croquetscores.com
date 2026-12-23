@browser @postgres
Feature: A test is changed in the modal dialog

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

  Rule: Edit opens the dialog on the test, to change it

    Scenario: The dialog to change a test is titled for what it does
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then the test dialog is titled "Edit Test"

    Scenario: The dialog to change a test saves with Save
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then the test dialog's first button is "Save"

    Scenario Outline: The dialog begins with the test's teams chosen
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then the "<field>" chosen is "<team>"

      Examples:
        | field  | team      |
        | Team A | Australia |
        | Team B | England   |

    Scenario Outline: The dialog begins with the test's days and how it is played
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-05"
      And the test is to be expected to have 21 matches
      And each match of the test is to be the best of 3
      And the test is to be in the group "Group A"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then "<field>" says "<value>"

      Examples:
        | field            | value      |
        | Starts           | 2026-10-04 |
        | Finishes         | 2026-10-05 |
        | Expected Matches | 21         |
        | Best Of          | 3          |
        | Group            | Group A    |

  Rule: Save keeps the change and closes the dialog

    Scenario: A test given another team is kept between its new teams
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      When "Save" is pressed
      Then "Spring Tests" has the test "AUS v SCO"

    Scenario: A test given another best-of keeps it
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "3" is typed as the "Best Of"
      When "Save" is pressed
      Then each match of the test "AUS v ENG" of "Spring Tests" is the best of 3

    Scenario: Saving closes the dialog
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "Group A" is typed as the "Group"
      When "Save" is pressed
      Then the test dialog is not open

    Scenario: The reader is back on the test's Edit once it is saved
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      When "Save" is pressed
      Then "Edit" on the test "AUS v SCO" has the focus

    Scenario: Cancelling keeps the test as it was
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      When "Cancel" is pressed
      Then "Spring Tests" has the test "AUS v ENG"

  Rule: A test with games keeps its teams, and the rest can be changed

    Scenario Outline: The teams of a test with a game cannot be changed
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then "<field>" cannot be changed

      Examples:
        | field  |
        | Team A |
        | Team B |

    Scenario: The teams of a test with a game are shown as they are
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then the test dialog shows "England" as "Team B"

    Scenario: The reader begins on Starts in a test with a game
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      When "Edit" is pressed on the test "AUS v ENG"
      Then "Starts" has the focus

    Scenario: The teams of a test whose only game is archived can be changed
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Chris Third" in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      When "Save" is pressed
      Then "Spring Tests" has the test "AUS v SCO"

    Scenario: A test with a game is given a group
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "Group A" is typed as the "Group"
      When "Save" is pressed
      Then the test "AUS v ENG" of "Spring Tests" is in the group "Group A"

    Scenario: Expected matches fewer than the matches started are refused beside them
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Alex Another" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And the test is to be expected to have 21 matches
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And "Alex Another" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "1" is typed as the "Expected Matches"
      When "Save" is pressed
      Then "Expected Matches" is refused with "Tournament.ExpectedMatchesBelowStarted"

    Scenario: A best-of fewer than the most games played is refused beside it
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And each match of the test is to be the best of 3
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And "Chris Third" has beaten "Sam Someone" 26 to 17 in "AUS v ENG" of "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "1" is typed as the "Best Of"
      When "Save" is pressed
      Then "Best Of" is refused with "Tournament.BestOfBelowGamesPlayed"

  Rule: What Save refuses is said, and nothing is kept

    Scenario: A test given a game while the dialog is open is refused above the fields
      Given "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Chris Third" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "AUS v ENG" of "Spring Tests"
      When "Save" is pressed
      Then the test dialog is refused above its fields with "Tournament.TestHasGames"

    Scenario: A refused change is not kept
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And the team "Scotland" is chosen as "Team B"
      And "0" is typed as the "Best Of"
      When "Save" is pressed
      Then "Spring Tests" has the test "AUS v ENG"

    Scenario: A refused dialog stays open
      Given "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tests of "Spring Tests" are open
      And "Edit" is pressed on the test "AUS v ENG"
      And "0" is typed as the "Best Of"
      When "Save" is pressed
      Then the test dialog is open
