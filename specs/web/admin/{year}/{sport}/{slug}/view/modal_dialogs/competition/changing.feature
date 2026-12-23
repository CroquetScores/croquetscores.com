@browser @postgres
Feature: A competition is changed in the modal dialog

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

  Rule: Edit opens the dialog on the competition, to change it

    Scenario: Edit opens the competition dialog
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog is open

    Scenario: The dialog is titled for changing a competition
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog is titled "Edit Competition"

    Scenario: The dialog changes with Save
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog's first button is "Save"

    Scenario: The name begins as the competition's
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Name" says "Block A"

    Scenario: A block's best-of begins as the block's
      Given the block is to be the best of 3
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Best of" says "3"

    Scenario: A knockout's places begin as the knockout's
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Main Event"
      Then the places chosen are 4

    Scenario: A knockout's rounds begin as the knockout's
      Given the knockout's second round is to be the best of 3
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Main Event"
      Then "Final" says "3"

    Scenario: The kind begins as the competition's
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Main Event"
      Then the kind chosen is "Knockout"

    Scenario Outline: The kind is offered on Edit
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the kind "<kind>" is offered

      Examples:
        | kind     |
        | Block    |
        | Knockout |
        | Swiss    |

    Scenario: The kind of a losers knockout is not offered
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the losers knockout "Plate" to "Spring Open" for the losers of the first round of "Main Event"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Plate"
      Then the competition dialog does not ask for "Knockout"

  Rule: Save keeps the change and closes the dialog

    Scenario: A name changed is kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block One" is typed as the "Name"
      When "Save" is pressed
      Then "Spring Open" has the competition "Block One"

    Scenario: A block's best-of changed is kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "3" is typed as the "Best of"
      When "Save" is pressed
      Then each match of the competition "Block A" of "Spring Open" is the best of 3

    Scenario: A knockout's places changed are kept
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Main Event"
      And 8 places are chosen
      When "Save" is pressed
      Then the knockout "Main Event" of "Spring Open" has 8 places

    Scenario: A knockout's round changed is kept
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Main Event"
      And "3" is typed as the "Final"
      When "Save" is pressed
      Then the second round of the knockout "Main Event" of "Spring Open" is the best of 3

    Scenario Outline: A competition made another kind is kept so
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the kind "<kind>" is chosen
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" is a <kind kept>

      Examples:
        | kind     | kind kept |
        | Knockout | knockout  |
        | Swiss    | Swiss     |

    Scenario: A block made a knockout has the places chosen
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the kind "Knockout" is chosen
      And 16 places are chosen
      When "Save" is pressed
      Then the knockout "Block A" of "Spring Open" has 16 places

    Scenario: Save closes the dialog
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When "Save" is pressed
      Then the competition dialog is not open

    Scenario: The list says the change once the dialog is closed
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block One" is typed as the "Name"
      When "Save" is pressed
      Then the competition "Block One" is listed

    Scenario: The reader is back on Edit once the change is kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When "Save" is pressed
      Then "Edit" on the competition "Block A" has the focus

    Scenario: Cancelling keeps no change
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block One" is typed as the "Name"
      When "Cancel" is pressed
      Then "Spring Open" has the competition "Block A"

    Scenario: The reader is back on Edit once the dialog is cancelled
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When "Cancel" is pressed
      Then "Edit" on the competition "Block A" has the focus

  Rule: What Save refuses is said, and nothing is kept

    Scenario: A name another competition has is refused beside the name
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block B"
      And "BLOCK A" is typed as the "Name"
      When "Save" is pressed
      Then "Name" is refused with "Tournament.CompetitionNameTaken"

    Scenario: A change refused leaves the dialog open
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "" is typed as the "Name"
      When "Save" is pressed
      Then the competition dialog is open

    Scenario: A change refused is not kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "" is typed as the "Name"
      When "Save" is pressed
      Then "Spring Open" has the competition "Block A"

    Scenario: A change to the places of a knockout with a game is refused above the fields
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Main Event" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Main Event" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Main Event" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Main Event" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Main Event" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Main Event"
      And 8 places are chosen
      When "Save" is pressed
      Then the competition dialog says "Tournament.KnockoutPlayerHasGames" above the fields

    Scenario: A competition with a score is not switched to Advantage
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 7 to 3 in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader ticks "Advantage Golf Croquet"
      When "Save" is pressed
      Then the competition dialog says "Tournament.AdvantageHasGames" above the fields

    Scenario: A competition with a score is not switched from Advantage
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 7 of 7 to 3 of 7 in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader unticks "Advantage Golf Croquet"
      When "Save" is pressed
      Then the competition dialog says "Tournament.AdvantageHasGames" above the fields

    Scenario: A competition whose only score is archived is not switched either
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 7 to 3 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader ticks "Advantage Golf Croquet"
      When "Save" is pressed
      Then the competition dialog says "Tournament.AdvantageHasGames" above the fields

    Scenario: A competition with a score is not made another kind
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the kind "Knockout" is chosen
      When "Save" is pressed
      Then the competition dialog says "Tournament.CompetitionHasGames" above the fields

    Scenario: A competition with a score can still be renamed
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 7 to 3 in "Block A" of "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block One" is typed as the "Name"
      When "Save" is pressed
      Then "Spring Open" has the competition "Block One"
