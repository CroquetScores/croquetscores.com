@postgres
Feature: Players are entered in a competition through the API

  A manager or a scorer of a tournament, or an app with their key, enters one
  of the tournament's players in one of its competitions by sending
  `POST /api/v1/tournaments/{id}/competitions/{competition}/players` with the
  player, named by the part of their id after "tournament-player/". The
  tournament and the competition are each named by the part of its id after
  its kind. It is answered `201` with the player's id in the competition.

  A bye is entered in a knockout by sending the id whose every digit is 0 as
  the player. A player or a bye may be given a `place` as well, a whole number
  from 1, and is put in that place in the competition's order, whoever was
  there and everyone after coming one place later; without it, a player goes
  to their order in the tournament and a bye goes last, as before, so an app
  that does not send it sees no change. The places are those the players of
  the competition are listed with (`competition/players.feature`), so an app
  that makes a draw of its own enters each player and bye with its place and
  gets that draw, whatever the tournament's order is.

  What the tournament refuses is answered with its code, as the API answers
  any refusal (`errors.feature`), and only somebody with a part in the
  tournament may ask, as `writer.feature` says of every change.

  Each was at `/api/site/tournaments/{id}/competitions/{competition}/players`,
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

  Rule: A player is put into a competition

    Scenario: A manager enters a player
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" is put into "Block A" of "Spring Open"
      Then the API answers 201
      And the API says the id of the player in the competition

    Scenario: A player entered is listed in the competition
      Given the caller is signed in as "organiser@example.com"
      And the player "Ann Archer" is put into "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are listed to the caller
      Then the first player the site lists is "Ann Archer"

    Scenario: A key enters a player for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the player "Ann Archer" is put into "Block A" of "Spring Open"
      Then the API answers 201

    Scenario: A reader who is not signed in may not enter one
      When the player "Ann Archer" is put into "Block A" of "Spring Open"
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A reader with no part in the tournament may not enter one
      Given the caller is signed in as "stranger@example.com"
      When the player "Ann Archer" is put into "Block A" of "Spring Open"
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      When the player "Ann Archer" is put into "Block A" of "Spring Open" at the address it was at
      Then the API answers 404

  Rule: Entering several players at once is not offered

    The Add Players dialog asks `/api/site` for it
    (`specs/web/api/site/competition_players/competition_players.feature`), and
    it is not for apps, who enter them one at a time.

    Scenario: Entering several players at once is not offered
      Given the caller is signed in as "organiser@example.com"
      When the players "Ann Archer" and "Bob Bowler" are put into "Block A" of "Spring Open" through the API
      Then the API answers 404

  Rule: A player or a bye is put into a place

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Ann Archer" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Bob Bowler" in "Final Stage" of "Spring Open"

    Scenario: A bye put into a place is answered with its id
      Given the caller is signed in as "organiser@example.com"
      When a bye is put into the second place of "Final Stage" of "Spring Open"
      Then the API answers 201

    Scenario: A bye put into a place is listed there
      Given the caller is signed in as "organiser@example.com"
      And a bye is put into the second place of "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are read with no key
      Then the second player the API lists is a bye

    Scenario: The player who was in the place comes after it
      Given the caller is signed in as "organiser@example.com"
      And a bye is put into the second place of "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are read with no key
      Then the third player the API lists is "Bob Bowler"

    Scenario: A place past the end is refused
      Given the caller is signed in as "organiser@example.com"
      When a bye is put into the fourth place of "Final Stage" of "Spring Open"
      Then the API answers 422
      And the API's code is "Competition.NoSuchPlace"

    Scenario Outline: A place that is not a whole number from 1 is refused
      Given the caller is signed in as "organiser@example.com"
      When a bye is put into the place "<place>" of "Final Stage" of "Spring Open"
      Then the API answers 422
      And the API's code is "Request.Invalid"
      And the API says the field at fault is "place"

      Examples:
        | place |
        | 0     |
        | 1.5   |
        | abc   |
