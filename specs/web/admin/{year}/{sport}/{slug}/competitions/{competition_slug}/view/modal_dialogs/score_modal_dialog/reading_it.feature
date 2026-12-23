@browser @postgres
Feature: The score dialog speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"

  Rule: Every word the dialog says is in the reader's language

    The test locale shows it (`language.feature`). The players' names are
    what the manager typed, and nobody's language, and a score is a number.

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      When the way to add a score is pressed
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: A refused dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      When the score dialog is sent as it is
      Then the score dialog says what it refused

    Scenario: What a refused dialog says is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      When the score dialog is sent as it is
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: What the dialog says once a game is added is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      And "Sam Someone" is chosen as the winner in the score dialog
      And "26" is typed as the winner's score in the score dialog
      And "Alex Another" is chosen as the loser in the score dialog
      And "17" is typed as the loser's score in the score dialog
      When the score dialog is sent as it is
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: The dialog to correct a score is in the reader's language
      Given a browser that asks for "en-XA"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When the way to correct the score of "Sam Someone" beating "Alex Another" is pressed
      Then every word in the score dialog but the players' names is in the test locale

  Rule: The dialog is laid out for a phone first

    Scenario: The dialog is no wider than the window
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is no wider than the window

    Scenario Outline: Each field can be pressed with a thumb
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "<field>" is at least 44 pixels tall

      Examples:
        | field          |
        | Winner         |
        | Winner's score |
        | Loser          |
        | Loser's score  |

    Scenario Outline: Each button can be pressed with a thumb
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the button "<button>" is at least 44 pixels tall

      Examples:
        | button   |
        | Add Game |
        | Cancel   |

    Scenario: A long name does not push the score off the window
      Given "organiser@example.com" has added the player "Maximilian Alexander Fitzwilliam-Worthington" to "Spring Open"
      And "organiser@example.com" has entered the player "Maximilian Alexander Fitzwilliam-Worthington" in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When "Maximilian Alexander Fitzwilliam-Worthington" is chosen as the "Winner"
      Then the score dialog is no wider than the window

  Rule: A help icon leads to the help for entering or correcting a score

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The dialog to add a score leads to the section on entering a score
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/scores#entering-a-score"

    Scenario: The dialog to correct a score leads to the section on correcting a score
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/scores#correcting-a-score"
