@browser @postgres
Feature: A player is removed, withdrawn and put back on the players tab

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

  Rule: Remove asks first, since it cannot be undone, then takes the player out

    Scenario: Remove asks first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Remove" is pressed on the player "Sam Someone"
      Then a modal dialog asks to confirm

    Scenario: The question names the player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Remove" is pressed on the player "Sam Someone"
      Then the question names "Sam Someone"

    Scenario: A player removed is no longer listed
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Remove" is pressed on the player "Sam Someone"
      When the question is confirmed
      Then the player "Sam Someone" is not listed

    Scenario: A player removed is offered again to add
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Remove" is pressed on the player "Sam Someone"
      When the question is confirmed
      Then the player "Sam Someone" is offered to add

    Scenario: A player removed from the tab is kept removed
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Remove" is pressed on the player "Sam Someone"
      And the question is confirmed
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is not listed

    Scenario: A player removed whose only score was archived takes it from the Scores tab
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Remove" is pressed on the player "Sam Someone"
      And the question is confirmed
      When the scores of "Block A" in "Spring Open" are opened
      Then the tab says there are no scores

    Scenario: A removal not confirmed leaves the player listed
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Remove" is pressed on the player "Sam Someone"
      When the question is declined
      Then the player "Sam Someone" is listed among those playing

    Scenario: A player removed and added again comes back in the tournament's order
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has removed the player "Sam Someone" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the player "Sam Someone" is listed before "Alex Another"

  Rule: Withdraw asks first, since it changes the outcome, then lists the player among the withdrawn

    Scenario: Withdraw asks first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Withdraw" is pressed on the player "Sam Someone"
      Then a modal dialog asks to confirm

    Scenario: The question names the player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Withdraw" is pressed on the player "Sam Someone"
      Then the question names "Sam Someone"

    Scenario: A player withdrawn is listed among the withdrawn
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Withdraw" is pressed on the player "Sam Someone"
      When the question is confirmed
      Then the player "Sam Someone" is listed among the withdrawn

    Scenario: A player withdrawn is not listed among those playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Withdraw" is pressed on the player "Sam Someone"
      When the question is confirmed
      Then the player "Sam Someone" is not listed among those playing

    Scenario: A player withdrawn from the tab is kept withdrawn
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Withdraw" is pressed on the player "Sam Someone"
      And the question is confirmed
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is listed among the withdrawn

    Scenario: A withdrawal not confirmed leaves the player playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Withdraw" is pressed on the player "Sam Someone"
      When the question is declined
      Then the player "Sam Someone" is listed among those playing

  Rule: Nothing is asked while something else is being done

    A press is passed over until what was pressed before it is done
    (`moving.feature`), and so is one that would ask first. A bye is removed
    by its place in the order, which moving a player may be about to change.

    Scenario: Remove does not ask while a player is being moved
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And the answer to the next thing done to a player is held back
      And "Up" is pressed on the player "Alex Another"
      When "Remove" is pressed on the player "Sam Someone"
      Then no modal dialog is open

  Rule: The withdrawn players are listed after those playing

    Scenario: The withdrawn players come after those playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is listed after "Alex Another"

    Scenario: The withdrawn players are in the order they withdrew
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Alex Another" is listed before "Sam Someone"

    Scenario: The withdrawn players are under a heading of their own
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the withdrawn players are headed "Withdrawn players"

    Scenario: No heading for the withdrawn is shown where none has withdrawn
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then no heading for the withdrawn players is shown

    Scenario: A withdrawn player still shows what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Pat Fourth" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Pat Fourth" is shown representing "Canterbury Croquet Club"

    Scenario: A withdrawn player still shows the flag they fly
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Pat Fourth" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Pat Fourth" is shown flying the flag "nz"

  Rule: Unwithdraw puts a player back among those playing, without asking

    Scenario: A player unwithdrawn is listed among those playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Unwithdraw" is pressed on the player "Sam Someone"
      Then the player "Sam Someone" is listed among those playing

    Scenario: Unwithdrawing does not ask first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Unwithdraw" is pressed on the player "Sam Someone"
      Then no modal dialog is open

    Scenario: A player unwithdrawn comes after those who stayed playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Unwithdraw" is pressed on the player "Sam Someone"
      Then the first player listed is "Alex Another"

    Scenario: A player unwithdrawn from the tab is kept playing
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Unwithdraw" is pressed on the player "Sam Someone"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is listed among those playing

  Rule: Once a knockout has a game in use, its players are fixed

    The knockout's draw is four places, each round the best of 1, so Sam
    Someone plays Alex Another in the first round and Chris Third is drawn
    against a bye. Pat Fourth is a player of the tournament who is not in it.

    Scenario: A knockout with no games offers Add Player
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the tab offers "Add Player"

    Scenario: A knockout with a game does not offer Add Player
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the tab does not offer "Add Player"

    Scenario Outline: A player in a knockout with a game does not offer what would change the draw
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Chris Third" does not offer "<option>"

      Examples:
        | option |
        | Up     |
        | Remove |

    Scenario: A player in a knockout with a game does not offer Down
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Alex Another" does not offer "Down"

    Scenario: A player in a knockout with a game cannot be dragged
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Chris Third" cannot be dragged

    Scenario: A player in a knockout with a game still offers Withdraw
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Chris Third" offers "Withdraw"

    Scenario: A knockout whose only game is archived offers Add Player
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the tab offers "Add Player"

    Scenario Outline: Either player of a knockout of two whose only game is archived offers Remove
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Final" of "Spring Open"
      When the players of "Final" in "Spring Open" are opened
      Then the player "<player>" offers "Remove"

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |

    Scenario Outline: Either player of a knockout of two whose only game is archived is removed
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Final" of "Spring Open"
      And the players of "Final" in "Spring Open" are open
      And "Remove" is pressed on the player "<player>"
      When the question is confirmed
      Then the player "<player>" is not listed

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |
