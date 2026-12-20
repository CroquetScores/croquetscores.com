@postgres
Feature: A tournament's teams and their players are listed and corrected, and a test corrected, through the API

  A manager of a tournament played by teams, or an app with their key, lists
  its teams and each team's players, and corrects a team, one of its players,
  and a test between two of them. A tournament, a team, a player and a test
  are named in the address by the part of their ids after the slash. A
  correction is answered `204`.

  What the tournament refuses is answered with its code, as the API answers
  any refusal (`errors.feature`). A correction is asked for as `writer.feature`
  says of every change. A list is answered for the key sent, which may be one
  made only to read, or, where none is sent, for the reader signed in, and to
  nobody else, so it is not to be kept.

  Each was at `/api/site`, where the website's pages called it and a key did
  not stand in for the session. It is no longer there, so that there is one
  address for it to be at. The name the world rankings know a team's player by
  is still changed there (`api/site/tournament_teams`), since a world ranking
  officer may change it, which is a role of the website's and not a part in the
  tournament that a key is judged by.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And the tournament is to be played in the format "Interstate Shield"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"
    And the team is to be known for short as "AUS"
    And "organiser@example.com" has added the team "Australia" to "Spring Tests"
    And the team is to be known for short as "ENG"
    And "organiser@example.com" has added the team "England" to "Spring Tests"
    And "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
    And "organiser@example.com" has added the player "Alex Another" to the team "Australia" of "Spring Tests"
    And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"

  Rule: A manager lists a tournament's teams

    In the tournament's order, the archived among them, each with its short
    name, the flag it flies, where its page is found, and whether it plays in a
    test, since a team that does cannot be archived, with
    `GET /api/v1/tournaments/{id}/teams`.

    Scenario: A team is listed
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia"

    Scenario: The teams are in the tournament's order
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia" before "England"

    Scenario: A team says its short name
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Australia" listed is known for short as "AUS"

    Scenario: A team says where its page is found
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Australia" listed is found at "aus"

    Scenario: A team says it plays in a test
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Australia" listed plays in a test

    Scenario: A team in no test says so
      Given the team is to be known for short as "WAL"
      And "organiser@example.com" has added the team "Wales" to "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Wales" listed plays in no test

    Scenario: A team says what flag it flies
      Given the team is to be known for short as "WAL"
      And the team is to fly the flag "au"
      And "organiser@example.com" has added the team "Wales" to "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Wales" listed flies a flag

    Scenario: An archived team is listed, and says so
      Given the team is to be known for short as "WAL"
      And "organiser@example.com" has added the team "Wales" to "Spring Tests"
      And "organiser@example.com" has archived the team "Wales" in "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Wales" listed is archived

    Scenario: A tournament of players has no teams
      Given the tournament is to be played in the format "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Open" are asked for
      Then no teams are listed

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of a tournament that is not there are listed
      Then the API answers 422
      And the API's code is "TeamsOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the teams of the tournament "Spring Tests" are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key lists them for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia"

    Scenario: A key made only to read lists them
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia"

    Scenario: The address they were at is gone
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for at the address they were at
      Then the API answers 404

  Rule: A manager corrects a team

    Its name, its short name and its flag, said again together, by sending
    `POST /api/v1/tournaments/{id}/teams/{team}/correct`.

    Scenario: A team's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 204

    Scenario: The correction is what is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      And the team "Australia" of "Spring Tests" is corrected
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia A"

    Scenario: A team's short name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the team is to be known for short as "AU2"
      And the team "Australia" of "Spring Tests" is corrected
      When the teams of the tournament "Spring Tests" are asked for
      Then the team "Australia" listed is known for short as "AU2"

    Scenario: A name another team has is refused
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "England"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.TeamNameTaken"

    Scenario: A short name another team has is refused
      Given the caller is signed in as "organiser@example.com"
      And the team is to be known for short as "ENG"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.TeamShortNameTaken"

    Scenario: A team the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When a team that is not there is corrected in "Spring Tests"
      Then the API answers 422
      And the API's code is "Tournament.NoSuchTeam"

    Scenario: A refused correction leaves the team as it was
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "England"
      And the team "Australia" of "Spring Tests" is corrected
      When the teams of the tournament "Spring Tests" are asked for
      Then the teams listed hold "Australia"

    Scenario: A scorer may not correct a team
      Given the caller is signed in as "scorer@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a team
      Given the caller is signed in as "reader@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A team of an archived tournament may not be corrected
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.Archived"

    Scenario: A reader who is not signed in is refused
      Given the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key corrects it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 204

    Scenario: A key made only to read may not correct it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected at the address it was at
      Then the API answers 404

  Rule: A manager lists a team's players

    In the team's order, the archived among them, each with the name the world
    rankings know them by, the world ranking player they are tied to where
    they are tied to one, and whether they have played, since a player who has
    cannot be archived, with `GET /api/v1/tournaments/{id}/teams/{team}/players`.

    Scenario: A player is listed
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's players listed hold "Sam Someone"

    Scenario: The players are in the team's order
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's players listed hold "Sam Someone" before "Alex Another"

    Scenario: A player says the world ranking player they are tied to
      Given the association croquet players include "Samuel Someone"
      And the player is to be tied to the world ranking player "Samuel Someone"
      And "organiser@example.com" has added the player "Pat Third" to the team "Australia" of "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's player "Pat Third" listed is tied to the world ranking player "Samuel Someone"

    Scenario: A player of another team is not listed
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "England" of "Spring Tests" are asked for
      Then the team's players listed do not hold "Sam Someone"

    Scenario: A player has not played
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's player "Sam Someone" listed has not played

    Scenario: A team the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a team that is not there are asked for
      Then the API answers 422
      And the API's code is "Tournament.NoSuchTeam"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a team of a tournament that is not there are asked for
      Then the API answers 422
      And the API's code is "PlayersOfTeam.NoSuchTournament"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key lists them for its account
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's players listed hold "Sam Someone"

    Scenario: The address they were at is gone
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for at the address they were at
      Then the API answers 404

  Rule: A manager corrects a team's player

    The name alone, and the name the world rankings know them by where it is
    said, by sending `POST .../teams/{team}/players/{player}/correct`.

    Scenario: A player's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 204

    Scenario: The correction is what is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      And the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's players listed hold "Samuel Someone"

    Scenario: A name another player of the team has is refused
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Alex Another"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Team.PlayerNameTaken"

    Scenario: A player the team has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      When a team's player who is not there is corrected in "Australia" of "Spring Tests"
      Then the API answers 422
      And the API's code is "Team.NoSuchPlayer"

    Scenario: A scorer may not correct a player
      Given the caller is signed in as "scorer@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a player
      Given the caller is signed in as "reader@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader who is not signed in is refused
      Given the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key corrects it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 204

    Scenario: A key made only to read may not correct it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected at the address it was at
      Then the API answers 404

  Rule: A manager corrects a test

    Everything it is is said again: its two teams, its days, how many matches
    are expected, and what each match is the best of. Once it has games in use
    what they were played as is fixed. It is sent to
    `POST /api/v1/tournaments/{id}/tests/{test}/correct`, with the test named
    by the part of its id after "competition/", as a test is a competition.

    Scenario: A test's expected matches are corrected
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 204

    Scenario: The correction is what is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      And the test "AUS v ENG" of "Spring Tests" is corrected
      When the competitions of "Spring Tests" are asked for
      Then the test between "Australia" and "England" listed expects 3 matches

    Scenario: A test that finishes before it starts is refused
      Given the caller is signed in as "organiser@example.com"
      And the test is to start on "2026-10-05" and finish on "2026-10-03"
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.TestFinishesBeforeStarts"

    Scenario: A test between a team and itself is refused
      Given the caller is signed in as "organiser@example.com"
      And the test is to be between "Australia" and "Australia"
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.TestAgainstItself"

    Scenario: A test the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      When a test that is not there is corrected in "Spring Tests"
      Then the API answers 422
      And the API's code is "Tournament.NoSuchCompetition"

    Scenario: A scorer may not correct a test
      Given the caller is signed in as "scorer@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a test
      Given the caller is signed in as "reader@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader who is not signed in is refused
      Given the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key corrects it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 204

    Scenario: A key made only to read may not correct it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected at the address it was at
      Then the API answers 404
