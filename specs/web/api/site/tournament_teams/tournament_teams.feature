@postgres
Feature: A tournament's teams, their players and their tests, through the website's own interface

  A manager of a tournament played by teams lists its teams and each team's
  players, corrects a team, one of its players, and a test between two of
  them; and a manager or a world ranking officer changes the name the world
  rankings know a team's player by. A tournament, a team, a player and a test
  are named in the address by the part of their ids after the slash.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so.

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
    test, since a team that does cannot be archived.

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
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of a tournament that is not there are listed
      Then the website refuses it with "TeamsOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the teams of the tournament "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the teams of the tournament "Spring Tests" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the teams of the tournament "Spring Tests" are asked for
      Then the website says the reader is not signed in

  Rule: A manager corrects a team

    Its name, its short name and its flag, said again together.

    Scenario: A team's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website accepts it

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
      Then the website refuses it with "Tournament.TeamNameTaken"

    Scenario: A short name another team has is refused
      Given the caller is signed in as "organiser@example.com"
      And the team is to be known for short as "ENG"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.TeamShortNameTaken"

    Scenario: A team the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When a team that is not there is corrected in "Spring Tests"
      Then the website refuses it with "Tournament.NoSuchTeam"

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
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a team
      Given the caller is signed in as "reader@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A team of an archived tournament may not be corrected
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.Archived"

    Scenario: A reader who is not signed in is told so
      Given the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the team is to be called "Australia A"
      When the team "Australia" of "Spring Tests" is corrected
      Then the website says the reader is not signed in

  Rule: A manager lists a team's players

    In the team's order, the archived among them, each with the name the world
    rankings know them by, the world ranking player they are tied to where
    they are tied to one, and whether they have played, since a player who has
    cannot be archived.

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
      Then the website refuses it with "Tournament.NoSuchTeam"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a team of a tournament that is not there are asked for
      Then the website refuses it with "PlayersOfTeam.NoSuchTournament"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the website says the reader is not signed in

  Rule: A manager corrects a team's player

    The name alone, and the name the world rankings know them by where it is
    said.

    Scenario: A player's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the website accepts it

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
      Then the website refuses it with "Team.PlayerNameTaken"

    Scenario: A player the team has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the team's player is to be called "Samuel Someone"
      When a team's player who is not there is corrected in "Australia" of "Spring Tests"
      Then the website refuses it with "Team.NoSuchPlayer"

    Scenario: A scorer may not correct a player
      Given the caller is signed in as "scorer@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a player
      Given the caller is signed in as "reader@example.com"
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader who is not signed in is told so
      Given the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the team's player is to be called "Samuel Someone"
      When the team's player "Sam Someone" of "Australia" in "Spring Tests" is corrected
      Then the website says the reader is not signed in

  Rule: A manager or a world ranking officer changes the name the world rankings know a team's player by

    That name alone is changed, and nothing else about the player, tied to
    the world ranking player sent with it, as a tournament's player's is
    (`tournament_players.feature`).

    Scenario: A manager changes it
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website accepts it

    Scenario: The world ranking name is tied to the world ranking player sent with it
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      And the world ranking player to tie it to is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the player "Sam Someone" of the team "Australia" of "Spring Tests" is tied to the world ranking player "Samuel Someone"

    Scenario: The new name is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      And the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's player "Sam Someone" listed is known to the world rankings as "Samuel Someone"

    Scenario: A world ranking officer with no part in the tournament changes it
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website accepts it

    Scenario: A name that is too short is refused
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "S"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website names the broken rule "WorldRankingName.TooShort"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A reader who is not signed in is told so
      Given the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website says the reader is not signed in

  Rule: A manager corrects a test

    Everything it is is said again: its two teams, its days, how many matches
    are expected, and what each match is the best of. Once it has games in use
    what they were played as is fixed.

    Scenario: A test's expected matches are corrected
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website accepts it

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
      Then the website refuses it with "Tournament.TestFinishesBeforeStarts"

    Scenario: A test between a team and itself is refused
      Given the caller is signed in as "organiser@example.com"
      And the test is to be between "Australia" and "Australia"
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.TestAgainstItself"

    Scenario: A test the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the test is to expect 3 matches
      When a test that is not there is corrected in "Spring Tests"
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A scorer may not correct a test
      Given the caller is signed in as "scorer@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a test
      Given the caller is signed in as "reader@example.com"
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader who is not signed in is told so
      Given the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the test is to expect 3 matches
      When the test "AUS v ENG" of "Spring Tests" is corrected
      Then the website says the reader is not signed in
