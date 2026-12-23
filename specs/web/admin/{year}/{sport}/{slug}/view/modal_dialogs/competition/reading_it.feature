@browser @postgres
Feature: The competition dialog speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the competitions of "Spring Open" are open

  Rule: Every word the dialog says is in the reader's language

    The test locale shows it (`language.feature`). What the reader typed is in
    the fields rather than among the dialog's words, and the name of the
    competition said to be added is the manager's, so neither is read for
    marks. The numbers of places offered are no words of any language.

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the competitions of "Spring Open" are open
      When the way to add a competition is pressed
      Then every word in the competition dialog is in the test locale

    Scenario: The dialog asking for Advantage Golf Croquet is in the reader's language
      Given a browser that asks for "en-XA"
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When the way to add a competition is pressed
      Then every word in the competition dialog is in the test locale

    Scenario: The dialog for a knockout is in the reader's language
      Given a browser that asks for "en-XA"
      And the competitions of "Spring Open" are open
      And the way to add a competition is pressed
      When the kind of competition is chosen to be a knockout
      Then every word in the competition dialog is in the test locale

    Scenario: A refused dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the competitions of "Spring Open" are open
      And the way to add a competition is pressed
      When the competition dialog is sent as it is
      Then the competition dialog says what it refused
      And every word in the competition dialog is in the test locale

    Scenario: A refused change of kind is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And the way to edit the competition "Block A" is pressed
      And the kind of competition is chosen to be a knockout
      When the competition dialog is sent as it is
      Then the competition dialog says what it refused
      And every word in the competition dialog is in the test locale

    Scenario: What the dialog says once a competition is added is in the reader's language
      Given a browser that asks for "en-XA"
      And the competitions of "Spring Open" are open
      And the way to add a competition is pressed
      And "Block A" is typed into the competition's name
      When the competition dialog is sent as it is
      Then every word in the competition dialog but the competition's name is in the test locale

  Rule: The dialog is laid out for a phone first

    Scenario: The dialog is no wider than the window
      When "Add Competition" is pressed
      Then the competition dialog is no wider than the window

    Scenario: The dialog for the largest knockout is no wider than the window
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      When 128 places are chosen
      Then the competition dialog is no wider than the window

    Scenario Outline: Each button can be pressed with a thumb
      When "Add Competition" is pressed
      Then the button "<button>" is at least 44 pixels tall

      Examples:
        | button |
        | Add    |
        | Cancel |

    Scenario Outline: Each kind can be chosen with a thumb
      When "Add Competition" is pressed
      Then the kind "<kind>" is at least 44 pixels tall

      Examples:
        | kind     |
        | Block    |
        | Knockout |
        | Swiss    |

    Scenario: The buttons are stacked, the one that adds first
      When "Add Competition" is pressed
      Then "Add" is above "Cancel"

  Rule: A help icon leads to the help for adding or changing a competition

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The dialog to add a competition leads to the section on adding a competition
      When "Add Competition" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/competitions#adding-a-competition"

    Scenario: The dialog to change a competition leads to the section on changing a competition
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/competitions#changing-a-competition"
