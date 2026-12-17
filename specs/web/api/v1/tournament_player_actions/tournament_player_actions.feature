@postgres
Feature: A tournament's players are moved, archived and restored through the API

  A manager of a tournament, or an app with their key, moves one of a tournament's players a place, or to a place, sets them aside or brings them back by sending
  `POST /api/v1/tournaments/{id}/players/{player}/{action}` with no body, with each part of the address named
  by the part of its id after its kind. What the tournament refuses is answered
  with its code, as the API answers any refusal (`errors.feature`), and only a
  manager may ask, as `writer.feature` says of every change.

  The action `move` puts a player straight into a place, named as `place` in
  the address, a whole number from 1 counted among the players in use in the
  tournament's order, the archived left out, since they are listed after
  those in use whatever their order. Whoever is there now, and those between,
  move one place to make room. It is the same move as up and down, refused
  for the same things, so a player dragged on the Players tab is put where
  they were let go in one request rather than one place at a time.

  Each was at `/api/site/tournaments/{id}/players/{player}/{action}`, which the website's pages called. It is
  no longer there, so that there is one address for it to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Ann Archer" to "Spring Open"
    And "organiser@example.com" has added the player "Bob Bowler" to "Spring Open"

  Rule: A tournament player is moved up a place

    Scenario: A manager moves a tournament player up
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Bob Bowler" of "Spring Open" is moved up
      Then the API answers 204

    Scenario: A tournament player moved up is listed before the one they passed
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Bob Bowler" of "Spring Open" is moved up
      When the tournament players of "Spring Open" are listed to the caller
      Then the first tournament player the site lists is "Bob Bowler"

    Scenario: A reader who is not signed in may not do it
      When the tournament player "Bob Bowler" of "Spring Open" is moved up
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the tournament player "Bob Bowler" of "Spring Open" is moved up
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Bob Bowler" of "Spring Open" is moved up at the address it was at
      Then the API answers 404

  Rule: A tournament player is moved down a place

    Scenario: A manager moves a tournament player down
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is moved down
      Then the API answers 204

    Scenario: A tournament player moved down is listed after the one they passed
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Ann Archer" of "Spring Open" is moved down
      When the tournament players of "Spring Open" are listed to the caller
      Then the first tournament player the site lists is "Bob Bowler"

    Scenario: A reader who is not signed in may not do it
      When the tournament player "Ann Archer" of "Spring Open" is moved down
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is moved down
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is moved down at the address it was at
      Then the API answers 404

  Rule: A tournament player is put in a place

    Background:
      Given "organiser@example.com" has added the player "Cat Croquet" to "Spring Open"

    Scenario: A manager puts a tournament player in a place
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Cat Croquet" of "Spring Open" is put in the first place
      Then the API answers 204

    Scenario: A tournament player put in a place is listed there
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Cat Croquet" of "Spring Open" is put in the first place
      When the tournament players of "Spring Open" are listed to the caller
      Then the first tournament player the site lists is "Cat Croquet"

    Scenario: An archived tournament player is not counted among the places
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Ann Archer" of "Spring Open" is archived
      When the tournament player "Bob Bowler" of "Spring Open" is put in the third place
      Then the API answers 422
      And the API's code is "Tournament.NoSuchPlace"

    Scenario: A reader who is not signed in may not do it
      When the tournament player "Cat Croquet" of "Spring Open" is put in the first place
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the tournament player "Cat Croquet" of "Spring Open" is put in the first place
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A place past the last is refused
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Cat Croquet" of "Spring Open" is put in the fourth place
      Then the API answers 422
      And the API's code is "Tournament.NoSuchPlace"

  Rule: A place is named by a whole number from 1

    A place is read as strictly as it is for a competition's player
    (`competition_player_actions.feature`), for the same reason: a word or a
    fraction taken for some other place would put the player where nobody
    asked, and a move with no place has nowhere to go. Places are counted
    from 1, so 0 is no place at all; a place past the last is a whole number
    from 1 that the tournament does not have, and is the tournament's to
    refuse.

    Scenario Outline: A place that is not a whole number from 1 is refused
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Bob Bowler" of "Spring Open" is put in the place "<place>"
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
      When the tournament player "Bob Bowler" of "Spring Open" is put in no place
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "place"

  Rule: A tournament player is archived

    Scenario: A manager archives a tournament player
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is archived
      Then the API answers 204

    Scenario: A tournament player archived is listed as archived
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Ann Archer" of "Spring Open" is archived
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Ann Archer" as archived

    Scenario: A reader who is not signed in may not do it
      When the tournament player "Ann Archer" of "Spring Open" is archived
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is archived
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is archived at the address it was at
      Then the API answers 404

  Rule: A tournament player is restored

    Scenario: A manager restores an archived tournament player
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Ann Archer" of "Spring Open" is archived
      When the tournament player "Ann Archer" of "Spring Open" is restored
      Then the API answers 204

    Scenario: A tournament player restored is no longer listed as archived
      Given the caller is signed in as "organiser@example.com"
      And the tournament player "Ann Archer" of "Spring Open" is archived
      And the tournament player "Ann Archer" of "Spring Open" is restored
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Ann Archer" as not archived

    Scenario: A reader who is not signed in may not do it
      When the tournament player "Ann Archer" of "Spring Open" is restored
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is restored
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the tournament player "Ann Archer" of "Spring Open" is restored at the address it was at
      Then the API answers 404
