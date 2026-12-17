@postgres
Feature: A competition is moved, archived and restored through the API

  A manager of a tournament, or an app with their key, moves one of its
  competitions a place, or to a place, sets it aside or brings it back by
  sending
  `POST /api/v1/tournaments/{id}/competitions/{competition}/{action}` with no
  body, with the tournament and the competition each named by the part of its
  id after its kind. What the tournament refuses is answered with its code, as
  the API answers any refusal (`errors.feature`), and only a manager may ask,
  as `writer.feature` says of every change.

  The action `move` puts a competition straight into a place, named as
  `place` in the address, a whole number from 1 counted among the
  competitions in use in the tournament's order, the archived left out, as a
  tournament's player is put in a place (`tournament_player_actions.feature`).
  The one there now, and those between, move one place to make room.

  Each was at `/api/site/tournaments/{id}/competitions/{competition}/{action}`,
  which the website's pages called. It is no longer there, so that there is one
  address for it to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "reader@example.com" has made a key that may only read
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the block "Block B" to "Spring Open"

  Rule: A competition is moved up a place

    Scenario: A manager moves a competition up
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block B" of "Spring Open" is moved up
      Then the API answers 204

    Scenario: A competition moved up is listed before the one it passed
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block B" of "Spring Open" is moved up
      When the tournament "Spring Open" is read with that key
      Then the first competition read is "Block B"
      And the second competition read is "Block A"

    Scenario: A reader who is not signed in may not move it
      When the competition "Block B" of "Spring Open" is moved up
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not move it
      Given the caller is signed in as "stranger@example.com"
      When the competition "Block B" of "Spring Open" is moved up
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block B" of "Spring Open" is moved up at the address it was at
      Then the API answers 404

  Rule: A competition is moved down a place

    Scenario: A manager moves a competition down
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block A" of "Spring Open" is moved down
      Then the API answers 204

    Scenario: A competition moved down is listed after the one it passed
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block A" of "Spring Open" is moved down
      When the tournament "Spring Open" is read with that key
      Then the first competition read is "Block B"
      And the second competition read is "Block A"

    Scenario: A reader who is not signed in may not move it down
      When the competition "Block A" of "Spring Open" is moved down
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not move it down
      Given the caller is signed in as "stranger@example.com"
      When the competition "Block A" of "Spring Open" is moved down
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block A" of "Spring Open" is moved down at the address it was at
      Then the API answers 404

  Rule: A competition is put in a place

    Background:
      Given "organiser@example.com" has added the block "Block C" to "Spring Open"

    Scenario: A manager puts a competition in a place
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block C" of "Spring Open" is put in the first place
      Then the API answers 204

    Scenario: A competition put in a place is listed there
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block C" of "Spring Open" is put in the first place
      When the tournament "Spring Open" is read with that key
      Then the first competition read is "Block C"

    Scenario: A reader who is not signed in may not do it
      When the competition "Block C" of "Spring Open" is put in the first place
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not do it
      Given the caller is signed in as "stranger@example.com"
      When the competition "Block C" of "Spring Open" is put in the first place
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A place past the last is refused
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block C" of "Spring Open" is put in the fourth place
      Then the API answers 422
      And the API's code is "Tournament.NoSuchPlace"

  Rule: A competition's place is named by a whole number from 1

    Scenario Outline: A place that is not a whole number from 1 is refused
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block B" of "Spring Open" is put in the place "<place>"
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
      When the competition "Block B" of "Spring Open" is put in no place
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "place"

  Rule: A competition is archived

    Scenario: A manager archives a competition
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block A" of "Spring Open" is archived
      Then the API answers 204

    Scenario: A competition archived is no longer listed
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block A" of "Spring Open" is archived
      When the tournament "Spring Open" is read with that key
      Then the first competition read is "Block B"
      And the tournament read lists one competition

    Scenario: A reader who is not signed in may not archive it
      When the competition "Block A" of "Spring Open" is archived
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not archive it
      Given the caller is signed in as "stranger@example.com"
      When the competition "Block A" of "Spring Open" is archived
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block A" of "Spring Open" is archived at the address it was at
      Then the API answers 404

  Rule: A competition is restored

    Scenario: A manager restores an archived competition
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block A" of "Spring Open" is archived
      When the competition "Block A" of "Spring Open" is restored
      Then the API answers 204

    Scenario: A competition restored is listed again
      Given the caller is signed in as "organiser@example.com"
      And the competition "Block A" of "Spring Open" is archived
      And the competition "Block A" of "Spring Open" is restored
      When the tournament "Spring Open" is read with that key
      Then the tournament read lists two competitions

    Scenario: A reader who is not signed in may not restore it
      When the competition "Block A" of "Spring Open" is restored
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not restore it
      Given the caller is signed in as "stranger@example.com"
      When the competition "Block A" of "Spring Open" is restored
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the competition "Block A" of "Spring Open" is restored at the address it was at
      Then the API answers 404
