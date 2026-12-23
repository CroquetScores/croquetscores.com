@browser @postgres
Feature: The player dialog speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding_and_changing.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every word the dialog says is in the reader's language

    The test locale shows it (`language.feature`). What the reader typed is in
    the fields rather than among the dialog's words, and the name of the
    player said to be added is theirs, so neither is read for marks.

    Scenario: The dialog to add a player is in the reader's language
      Given a browser that asks for "en-XA"
      And the page of "Spring Open" is open
      When the way to add a player is pressed
      Then every word in the player dialog is in the test locale

    Scenario: The dialog to change a player is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      When the name of the player "Sam Someone" is pressed
      Then every word in the player dialog is in the test locale

    Scenario: A refused dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the page of "Spring Open" is open
      And the way to add a player is pressed
      When the player dialog is sent as it is
      Then the player dialog says what it refused
      And every word in the player dialog is in the test locale

    Scenario: What the dialog says once a player is added is in the reader's language
      Given a browser that asks for "en-XA"
      And the page of "Spring Open" is open
      And the way to add a player is pressed
      And "Sam Someone" is typed into the player's name
      When the player dialog is sent as it is
      Then every word in the player dialog but the player's name is in the test locale

  Rule: The dialog is laid out for a phone first

    Scenario: The dialog is no wider than the window
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the player dialog is no wider than the window

    Scenario Outline: Each button can be pressed with a thumb
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the button "<button>" is at least 44 pixels tall

      Examples:
        | button |
        | Add    |
        | Cancel |

    Scenario: The buttons are stacked, the one that adds first
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then "Add" is above "Cancel"

  Rule: A help icon leads to the help for adding or changing a player, and for byes

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The dialog to add a player leads to the section on adding a player
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/players#add-a-player"

    Scenario: The dialog to change a player leads to the section on correcting a player
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      When the name of the player "Sam Someone" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/players#correcting-a-player"

    Scenario: The dialog about byes leads to the section on byes in a knockout
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Bye" is typed as the "Name"
      When "Add" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/entering-players-in-a-competition#byes-in-a-knockout"
