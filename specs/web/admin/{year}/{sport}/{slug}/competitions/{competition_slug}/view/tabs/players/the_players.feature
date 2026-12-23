@browser @postgres
Feature: The players tab lists the players playing, and what can be done to each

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

  Rule: The players playing are listed in the competition's order

    Scenario: The players are in the tournament's order, whatever order they were entered in
      Given "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the first player listed is "Sam Someone"

    Scenario: The players are in the competition's order after one is moved
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has moved the player "Alex Another" in "Block A" of "Spring Open" up
      When the players of "Block A" in "Spring Open" are opened
      Then the first player listed is "Alex Another"

  Rule: Each player says what they represent and the flag they fly

    Scenario: A player says what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Pat Fourth" is shown representing "Canterbury Croquet Club"

    Scenario: A player representing nothing says nothing of it
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is shown representing nothing

    Scenario: A player shows the flag they fly
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Pat Fourth" is shown flying the flag "nz"

    Scenario: A flag is named by its country, for a reader who cannot see it
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the flag of the player "Pat Fourth" is named "New Zealand"

    Scenario: A player flying no flag shows none
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is shown flying no flag

    Scenario: A player changed on the tournament's tab is shown as they are now
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has renamed the player "Sam Someone" in "Spring Open" to "Samantha Someone"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Samantha Someone" is listed among those playing

  Rule: What a player offers is what can be done to them

    Scenario Outline: A player playing offers what can be done to them
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Alex Another" offers "<option>"

      Examples:
        | option        |
        | Carry Forward |
        | Up            |
        | Down          |
        | Remove        |
        | Withdraw      |

    Scenario: A player playing does not offer Unwithdraw
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Unwithdraw"

    Scenario: The first player does not offer Up
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Up"

    Scenario: The last player does not offer Down
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Alex Another" does not offer "Down"

    Scenario: The last playing does not offer Down though a withdrawn one comes after them
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Down"

    Scenario: Remove is drawn as a trash can
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then Remove for the player "Sam Someone" is a trash can

    Scenario: A player who has played is not offered Remove
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Remove"

    Scenario: A player who has played is still offered Withdraw
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Withdraw"

    Scenario: A player whose only game is archived is offered Remove
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Remove"

    Scenario: A player with a game in use as well as one archived is not offered Remove
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 10 in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Remove"

    Scenario: A player who has not played is offered Remove
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Remove"

    Scenario: A withdrawn player offers Unwithdraw
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Unwithdraw"

    Scenario Outline: A withdrawn player offers nothing else
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Alex Another" does not offer "<option>"

      Examples:
        | option        |
        | Carry Forward |
        | Up            |
        | Down          |
        | Remove        |
        | Withdraw      |

  Rule: Carry Forward comes first, and is offered where standings can begin from it

    Scenario: Carry Forward comes before Remove
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then "Carry Forward" on the player "Sam Someone" comes before "Remove"

    Scenario: Carry Forward is the first thing a player offers
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the first thing the player "Sam Someone" offers is "Carry Forward"

    Scenario: A player who has played is still offered Carry Forward
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Carry Forward"

    Scenario: Carry Forward is first though Remove is not offered
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the first thing the player "Sam Someone" offers is "Carry Forward"

    Scenario: A player in a Swiss is offered Carry Forward
      Given "organiser@example.com" has added the Swiss "Swiss A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Swiss A" of "Spring Open"
      When the players of "Swiss A" in "Spring Open" are opened
      Then the player "Sam Someone" offers "Carry Forward"

    Scenario: A player in a knockout is not offered Carry Forward
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Sam Someone" does not offer "Carry Forward"

    Scenario: A bye is not offered Carry Forward
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the first player listed does not offer "Carry Forward"

    Scenario: Carry Forward opens the carry forward dialog
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Carry Forward" is pressed on the player "Sam Someone"
      Then the carry forward dialog is open

    Scenario: Carry Forward does not ask first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Carry Forward" is pressed on the player "Sam Someone"
      Then no modal dialog asks to confirm
