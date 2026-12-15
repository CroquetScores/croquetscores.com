@postgres
Feature: A competition's player is moved, withdrawn and removed through the API

  A manager or a scorer of a tournament, or an app with their key, moves one of
  a competition's players a place, withdraws them, takes the withdrawal back or
  removes them by sending
  `POST /api/v1/tournaments/{id}/competitions/{competition}/players/{player}/{action}`
  with no body, with the tournament, the competition and the player each named
  by the part of its id after its kind. A bye has the same id as every other,
  so it is named by its order as well, as `order` in the address.

  The action `move` puts a player or a bye straight into a place, named as
  `place` in the address, a whole number from 1 counted among every entry in
  the competition's order, byes and withdrawn players included, as the
  players of a competition are listed with their places
  (`competition/players.feature`). Whoever is there now, and those between,
  move one place to make room. It is the same move as up and down, refused
  for the same things, so an app that makes a draw of its own can put an
  entry where it means it in one request rather than one place at a time.

  What the tournament refuses is answered with its code, as the API answers any
  refusal (`errors.feature`), and only somebody with a part in the tournament
  may ask, as `writer.feature` says of every change.

  Each was at
  `/api/site/tournaments/{id}/competitions/{competition}/players/{player}/{action}`,
  which the website's pages called. It is no longer there, so that there is one
  address for it to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the player "Ann Archer" to "Spring Open"
    And "organiser@example.com" has added the player "Bob Bowler" to "Spring Open"
    And "organiser@example.com" has entered the player "Ann Archer" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Bob Bowler" in "Block A" of "Spring Open"

  Rule: A player is moved up a place

    Scenario: A manager moves a player up
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Block A" of "Spring Open" is moved up
      Then the API answers 204

    Scenario: A player moved up is listed before the one they passed
      Given the caller is signed in as "organiser@example.com"
      And the player "Bob Bowler" in "Block A" of "Spring Open" is moved up
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the first player the site lists is "Bob Bowler"

    Scenario: A reader who is not signed in may not move them
      When the player "Bob Bowler" in "Block A" of "Spring Open" is moved up
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not move them
      Given the caller is signed in as "stranger@example.com"
      When the player "Bob Bowler" in "Block A" of "Spring Open" is moved up
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Block A" of "Spring Open" is moved up at the address it was at
      Then the API answers 404

  Rule: A player is moved down a place

    Scenario: A manager moves a player down
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is moved down
      Then the API answers 204

    Scenario: A player moved down is listed after the one they passed
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" in "Block A" of "Spring Open" is moved down
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the first player the site lists is "Bob Bowler"

    Scenario: A reader who is not signed in may not do it
      When the player "Ann Archer" in "Block A" of "Spring Open" is moved down
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is moved down
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is moved down at the address it was at
      Then the API answers 404

  Rule: A player is withdrawn

    Scenario: A manager withdraws a player
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      Then the API answers 204

    Scenario: A player withdrawn is listed as withdrawn
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the site lists "Ann Archer" as withdrawn

    Scenario: A reader who is not signed in may not do it
      When the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn at the address it was at
      Then the API answers 404

  Rule: A player's withdrawal is taken back

    Scenario: A manager takes a withdrawal back
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      When the player "Ann Archer" in "Block A" of "Spring Open" is taken back into the competition
      Then the API answers 204

    Scenario: A player taken back is no longer listed as withdrawn
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" in "Block A" of "Spring Open" is withdrawn
      And the player "Ann Archer" in "Block A" of "Spring Open" is taken back into the competition
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the site lists "Ann Archer" as not withdrawn

    Scenario: A reader who is not signed in may not do it
      When the player "Ann Archer" in "Block A" of "Spring Open" is taken back into the competition
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is taken back into the competition
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is taken back into the competition at the address it was at
      Then the API answers 404

  Rule: A player is removed

    Scenario: A manager removes a player
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is removed
      Then the API answers 204

    Scenario: A player removed is no longer listed
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" in "Block A" of "Spring Open" is removed
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the site lists one player

    Scenario: A reader who is not signed in may not do it
      When the player "Ann Archer" in "Block A" of "Spring Open" is removed
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is removed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is removed at the address it was at
      Then the API answers 404

  Rule: A player or a bye is put in a place

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Ann Archer" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Bob Bowler" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"

    Scenario: A manager puts a player in a place
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in the first place
      Then the API answers 204

    Scenario: A player put in a place is listed there
      Given the caller is signed in as "organiser@example.com"
      And the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in the first place
      When the players of "Final Stage" in "Spring Open" are read with no key
      Then the first player the API lists is "Bob Bowler"

    Scenario: A bye put in a place is listed there
      Given the caller is signed in as "organiser@example.com"
      And the bye the API lists in "Final Stage" of "Spring Open" is put in the second place
      When the players of "Final Stage" in "Spring Open" are read with no key
      Then the second player the API lists is a bye

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in the first place
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A place past the last is refused
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in the fourth place
      Then the API answers 422
      And the API's code is "Competition.NoSuchPlace"

  Rule: A place is named by a whole number from 1

    A place is read as strictly as a bye's order is, for the same reason: a
    word or a fraction taken for some other place would put the player where
    nobody asked, and a move with no place has nowhere to go. Places are
    counted from 1, so 0 is no place at all and is refused as a word is, as
    it is when entering (`competition_players.feature`); a place past the
    last is a whole number from 1 that the competition does not have, and is
    the competition's to refuse.

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Ann Archer" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Bob Bowler" in "Final Stage" of "Spring Open"

    Scenario Outline: A place that is not a whole number from 1 is refused
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in the place "<place>"
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "place"

      Examples:
        | place |
        |       |
        | 0     |
        | abc   |
        | 1.5   |
        | -1    |

    Scenario: A move with no place is refused
      Given the caller is signed in as "organiser@example.com"
      When the player "Bob Bowler" in "Final Stage" of "Spring Open" is put in no place
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "place"

  Rule: A bye is named by a whole number

    The order of a bye is the only thing that tells it from the other byes, so
    a word, a fraction or nothing at all is refused where it is given, and is
    not taken as some other order. Without it, asking for a bye with no order
    would have removed the first one.

    Scenario Outline: An order that is not a whole number is refused
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is removed with the order "<order>"
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "order"
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the site lists 2 players

      Examples:
        | order |
        |       |
        | abc   |
        | 1.5   |
        | -1    |

    Scenario: An order that is not a whole number is refused for a move too
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" in "Block A" of "Spring Open" is moved up with the order "abc"
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "order"
