@postgres
Feature: An app reads the players of a competition

  An app asks the API for a competition's players at
  `/api/v1/tournaments/{id}/competitions/{id}/players`, named as the games are
  (`games.feature`). They are listed in the competition's order, which in a
  knockout is its draw, each with the place they have, counted from 1. A bye
  is listed in its place as a player is. Every bye has the same id, so each
  says its order, which is what names it to the actions on a competition's
  players (`competition_player_actions.feature`).

  A place counts every entry, byes and withdrawn players included, since a
  withdrawn player keeps their place in a knockout's draw. It is the place an
  app names to enter a player or a bye in a place
  (`competition_players.feature`) or to put one already entered in another.

  The draw is already on the knockout's page, so the players are for anybody
  to read, as the games are. The conventions are those of the other reads
  (`standings.feature`).

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "reader@example.com" has made a key that may only read
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
    And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
    And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
    And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"

  Rule: The players are listed in the draw's order

    Scenario: The players are read
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the API answers 200

    Scenario: The first player listed is the first in the draw
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the first player the API lists is "Sam Someone"

    Scenario: A bye is listed in its place
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the fourth player the API lists is a bye

    Scenario: A player says their place
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the player "Alex Another" the API lists says the place 2

    Scenario: A bye says its order
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the bye the API lists says its order

    Scenario: A player moved is listed in the place they were moved to
      Given "organiser@example.com" has moved the player "Chris Third" in "Final Stage" of "Spring Open" up
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the second player the API lists is "Chris Third"

    Scenario: A withdrawn player keeps their place
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the player "Alex Another" the API lists says the place 2

  Rule: A caller is known as the other reads know one

    Scenario: The players are read with no key
      When the players of "Final Stage" in "Spring Open" are read with no key
      Then the API answers 200

    Scenario: A key that does not work is refused
      When the players of "Final Stage" in "Spring Open" are read with the key "cs_notakey"
      Then the API answers 401
      And the API's code is "ApiKey.Invalid"

    Scenario: A key made for another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "reader@example.com" has made a key limited to the tournament "Autumn Open"
      When the players of "Final Stage" in "Spring Open" are read with that key
      Then the API answers 403
      And the API's code is "ApiKey.LimitedToAnotherTournament"

  Rule: A tournament or a competition there is not is answered not found

    Scenario: A tournament there is not is answered not found
      When the players of a competition in a tournament there is not are read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A competition there is not is answered not found
      When the players of a competition there is not in "Spring Open" are read with that key
      Then the API answers 404
      And the API's code is "Competition.NotFound"

  Rule: An answer unchanged is answered not modified

    Scenario: The same question is answered not modified once its mark is sent
      Given the players of "Final Stage" in "Spring Open" are read with that key
      When the players of "Final Stage" in "Spring Open" are read again with that key and the mark it gave
      Then the API answers 304
      And the API says nothing more

    Scenario: A player moved is answered in full
      Given the players of "Final Stage" in "Spring Open" are read with that key
      And "organiser@example.com" has moved the player "Chris Third" in "Final Stage" of "Spring Open" up
      When the players of "Final Stage" in "Spring Open" are read again with that key and the mark it gave
      Then the API answers 200
      And the second player the API lists is "Chris Third"
