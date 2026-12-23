@browser @postgres
Feature: The players tab speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `entering.feature`, beside it.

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
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"

  Rule: Every word the tab says is in the reader's language

    The test locale shows it (`language.feature`). A player's name and what
    they represent are what the manager typed, and nobody's language. A flag's
    name is a word of the reader's language, and is looked at.

    Scenario: The players playing are in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then every word in the tab but the players' own is in the test locale

    Scenario: The withdrawn players are in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then every word in the tab but the players' own is in the test locale

    Scenario: The question before removing is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the way to remove the player "Sam Someone" is pressed
      Then every word in the question but the player's name is in the test locale

    Scenario: The question before withdrawing is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the way to withdraw the player "Sam Someone" is pressed
      Then every word in the question but the player's name is in the test locale

    Scenario: What the handle to drag a player by says is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then what the handle to drag the player "Sam Someone" says when pointed at is in the test locale

    Scenario: A competition with every player in it says so in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then every word in the tab but the players' own is in the test locale

  Rule: The tab is laid out for a phone first

    Scenario: Add Player can be pressed with a thumb
      When the players of "Block A" in "Spring Open" are opened
      Then the button "Add Player" is at least 44 pixels tall

    Scenario: The drop-down can be pressed with a thumb
      When the players of "Block A" in "Spring Open" are opened
      Then the drop-down of players to add is at least 44 pixels tall

    Scenario Outline: What a player offers can be pressed with a thumb
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Chris Third" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then "<option>" on the player "<player>" is at least 44 pixels tall

      Examples:
        | player       | option        |
        | Sam Someone  | Carry Forward |
        | Sam Someone  | Down          |
        | Alex Another | Up            |
        | Sam Someone  | Remove        |
        | Sam Someone  | Withdraw      |
        | Chris Third  | Unwithdraw    |

    Scenario: The handle to drag a player by can be held with a thumb
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the handle to drag the player "Sam Someone" is at least 44 pixels tall

    Scenario: A long name wraps rather than widening the page
      Given the player is to represent "The Very Long Named Croquet And Lawn Bowls Club Of The Northern Districts"
      And "organiser@example.com" has added the player "Maximilian Alexander Fitzwilliam-Worthington" to "Spring Open"
      And "organiser@example.com" has entered the player "Maximilian Alexander Fitzwilliam-Worthington" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the page is no wider than the window

  Rule: A help icon leads to the help for carrying forward, removing and withdrawing a player

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The carry forward dialog leads to the section on carrying forward
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Carry Forward" is pressed on the player "Sam Someone"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/entering-players-in-a-competition#carry-forward"

    Scenario: The question asked before removing a player leads to the section on removing a player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Remove" is pressed on the player "Sam Someone"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/entering-players-in-a-competition#removing-a-player"

    Scenario: The question asked before withdrawing a player leads to the section on withdrawing a player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Withdraw" is pressed on the player "Sam Someone"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/entering-players-in-a-competition#withdrawing-a-player"
