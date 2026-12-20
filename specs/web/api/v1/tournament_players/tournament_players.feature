@postgres
Feature: A tournament's players are added and corrected through the API

  A manager of a tournament, or an app with their key, adds a player to it by
  sending `POST /api/v1/tournaments/{id}/players` with the player's name, and
  their handicap, what they represent, their flag, their world ranking name
  and the world ranking player it was chosen as, where they have them. The tournament is named by the part of its id after
  "tournament/". It is answered `201` with the player's id.

  What breaks a rule is refused as the API refuses anything, with the code of
  the rule and the field it is about (`errors.feature`). Only a manager may ask,
  as `writer.feature` says of every change.

  It was at `/api/site/tournaments/{id}/players`, which the website's pages
  called, and a player was corrected at `/api/site/tournaments/{id}/players/{player}`.
  Neither is there any longer, so that there is one address for each to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A player is added to a tournament

    Scenario: A manager adds a player
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" is added to "Spring Open"
      Then the API answers 201
      And the API says the id of the tournament player

    Scenario: A player added is listed
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" is added to "Spring Open"
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Ann Archer"

    Scenario: A player added with what they represent is listed as representing it
      Given the caller is signed in as "organiser@example.com"
      And the player is to represent "Canterbury Croquet Club"
      And the player "Ann Archer" is added to "Spring Open"
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Ann Archer" as representing "Canterbury Croquet Club"

    Scenario: A player added with a world ranking player is tied to them
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the player is to be tied to the world ranking player "Samuel Someone"
      When the player "Ann Archer" is added to "Spring Open"
      Then the player "Ann Archer" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A player with no name is refused with its code
      Given the caller is signed in as "organiser@example.com"
      When the player "" is added to "Spring Open"
      Then the API answers 422
      And the API's code is "PersonName.Missing"

    Scenario: A player with the name of one already there is refused with its code
      Given "organiser@example.com" has added the player "Ann Archer" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" is added to "Spring Open"
      Then the API answers 422
      And the API's code is "Tournament.PlayerNameTaken"

    Scenario: A key adds a player for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the player "Ann Archer" is added to "Spring Open"
      Then the API answers 201

    Scenario: A reader who is not signed in may not add one
      When the player "Ann Archer" is added to "Spring Open"
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not add one
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" is added to "Spring Open"
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" is added to "Spring Open" at the address it was at
      Then the API answers 404

  Rule: A manager corrects a player

    Everything they are is said again: their name, what they represent, their
    handicap, the flag they fly, and the world ranking player they are tied
    to, where they are tied to one, by sending
    `POST /api/v1/tournaments/{id}/players/{player}/correct`, with the player
    named by the part of their id after "tournament-player/". It is answered
    `204`.

    Background:
      Given "scorer@example.com" has an account, confirmed, called "Sue Scorer"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"

    Scenario: A player's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 204

    Scenario: The correction is what is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Samuel Someone"

    Scenario: What a player represents is corrected
      Given the caller is signed in as "organiser@example.com"
      And the player is to represent "Wales"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Sam Someone" as representing "Wales"

    Scenario: A player corrected with a world ranking player is tied to them
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the player is to be tied to the world ranking player "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the player "Sam Someone" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A name another player has is refused
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Alex Another"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 422
      And the API's code is "Tournament.PlayerNameTaken"

    Scenario: A player the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When a player who is not there is corrected in "Spring Open"
      Then the API answers 422
      And the API's code is "Tournament.NoSuchPlayer"

    Scenario: A refused correction leaves the player as they were
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Alex Another"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the tournament players of "Spring Open" are listed to the caller
      Then the site lists the tournament player "Sam Someone"

    Scenario: A scorer may not correct a player
      Given the caller is signed in as "scorer@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a player
      Given the caller is signed in as "stranger@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A player of an archived tournament may not be corrected
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 422
      And the API's code is "Tournament.Archived"

    Scenario: A reader who is not signed in may not correct a player
      Given the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key corrects a player for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 204

    Scenario: A key made only to read may not correct a player
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected at the address it was at
      Then the API answers 404
