@browser @postgres
Feature: A player is moved to another place on the players tab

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

  Rule: Up and Down move a player a place

    Scenario: Up moves a player before the one above them
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Up" is pressed on the player "Alex Another"
      Then the first player listed is "Alex Another"

    Scenario: Down moves a player after the one below them
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Down" is pressed on the player "Sam Someone"
      Then the first player listed is "Alex Another"

    Scenario: Up passes over a withdrawn player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Up" is pressed on the player "Chris Third"
      Then the first player listed is "Chris Third"

    Scenario: A player moved is kept in their new place
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Up" is pressed on the player "Alex Another"
      When the players of "Block A" in "Spring Open" are opened
      Then the first player listed is "Alex Another"

    Scenario: Moving does not ask first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When "Up" is pressed on the player "Alex Another"
      Then no modal dialog is open

  Rule: A player dragged is put in the place they are let go in

    Scenario: A player dragged up comes where they were let go
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Chris Third" is dragged into the place of the first player listed
      Then the first player listed is "Chris Third"

    Scenario: A player dragged down comes where they were let go
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Sam Someone" is dragged into the place of the third player listed
      Then the third player listed is "Sam Someone"

    Scenario: The players passed over keep their order
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Chris Third" is dragged into the place of the first player listed
      Then the second player listed is "Sam Someone"

    Scenario: A player dragged with a finger comes where they were let go
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When a finger drags the player "Chris Third" into the place of the first player listed
      Then the first player listed is "Chris Third"

    Scenario: A player dragged is kept in their new place
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And the player "Chris Third" is dragged into the place of the first player listed
      When the players of "Block A" in "Spring Open" are opened
      Then the first player listed is "Chris Third"

    Scenario: A player let go where they began stays there
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Sam Someone" is dragged into the place of the first player listed
      Then the first player listed is "Sam Someone"

    Scenario: A drag given up with Escape moves nobody
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And the player "Alex Another" is held in the place of the first player listed
      When Escape is pressed
      And the player is let go
      Then the first player listed is "Sam Someone"

    Scenario: A player dragged past the last of those playing is put last of them
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Sam Someone" is dragged onto the withdrawn players
      Then the second player listed is "Sam Someone"

    Scenario: Dragging does not ask first
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      When the player "Alex Another" is dragged into the place of the first player listed
      Then no modal dialog is open

  Rule: The place a drag puts a player in counts every entry in the competition

    The tab lists the withdrawn players apart from those playing, but a
    withdrawn player keeps their place in a knockout's draw, and the place a
    player is put in counts every entry in the competition's order, byes and
    withdrawn players included, as an app counts it
    (`competition_player_actions.feature`). So a player let go on a row is put
    in the place the player on that row has in the competition, rather than in
    the place that row has among those listed, and comes just before them where
    dragged up and just after them where dragged down, whoever has withdrawn
    before them. Counted among those listed, the place would name somebody
    else, and the player would be put beside them instead.

    The knockout's draw is four places. Sam Someone, Alex Another, Chris Third
    and a bye are entered in that order.

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"

    Scenario: A player dragged down past a withdrawn player comes after the player let go on
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      When the player "Sam Someone" is dragged into the place of the second player listed
      Then the second player listed is "Sam Someone"

    Scenario: A bye dragged up comes before the player let go on, though a withdrawn player comes before them
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      When the third player listed is dragged into the place of the second player listed
      Then the second player listed is "Bye"

  Rule: Only a player who can be moved can be dragged

    Scenario Outline: The first and the last of those playing can be dragged
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "<player>" can be dragged

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |

    Scenario: A withdrawn player cannot be dragged
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Alex Another" cannot be dragged

    Scenario: A lone player cannot be dragged
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" cannot be dragged

  Rule: Dragging is for a pointer, and Up and Down are for the keyboard

    Dragging is a quicker way to do what Up and Down already do. They stay as
    they are, for a reader who cannot drag, and they are the way of doing it
    without dragging that WCAG 2.2 asks of anything dragged (2.5.7, Dragging
    Movements). So the handle is not read out, nor reached from the keyboard:
    a stop that did nothing from the keyboard would lead nowhere, and one that
    moved the player from it would be Up and Down a second time. It says what
    it does to a reader who points at it, in the reader's language.

    Scenario: The handle is not read out
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the handle to drag the player "Sam Someone" is hidden from a reader who cannot see it

    Scenario: The handle is not reached from the keyboard
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the handle to drag the player "Sam Someone" cannot be reached from the keyboard

    Scenario: The handle says what it does to a reader who points at it
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the handle to drag the player "Sam Someone" says "Drag to put this player in another place" when pointed at

  Rule: Nothing more is done to a player until the list says what was done

    A press is passed over while the one before it is being done, as it is for
    a competition (`competitions_tab.feature`), so that a button pressed twice
    by mistake asks once.

    Background:
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open

    Scenario: Up pressed twice moves a player one place
      When "Up" is pressed twice at once on the player "Chris Third"
      Then the second player listed is "Chris Third"
      And the site was asked for one change

    Scenario: A button works again once the list says what was done
      Given "Up" is pressed on the player "Chris Third"
      When "Up" is pressed on the player "Chris Third"
      Then the first player listed is "Chris Third"
