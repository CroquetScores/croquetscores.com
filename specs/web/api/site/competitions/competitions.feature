@postgres
Feature: A tournament's competitions, their players and their games, through the website's own interface

  The admin lists a tournament's competitions, lists a competition's players
  and its games, and lists the two teams of a test. A competition's names are
  suggested, a competition changed or made another kind, and what a player
  carries forward said, through the API (`api/v1/competition_changes`). A tournament and a
  competition are named in the address by the part of their ids after the
  slash.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so. Who else may ask
  differs by route, and is said in each Rule.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the block "Block B" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

  Rule: A manager or a scorer lists a tournament's competitions

    In the tournament's order. A manager is told of every one, archived ones
    among them, and a scorer of those in use alone, since an archived one has
    no scores to enter.

    Scenario: A manager is told of a competition
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: The competitions are in the tournament's order
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A" before "Block B"

    Scenario: A competition says where it is found
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is found at "block-a"

    Scenario: A competition says what kind it is
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "block"

    Scenario: A manager is told of an archived competition, and that it is archived
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block B (1)" listed is archived

    Scenario: An archived competition gives up its name, so that another may have it
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed do not hold "Block B"

    Scenario: A scorer is told of a competition in use
      Given the caller is signed in as "scorer@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A scorer is not told of an archived competition
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed do not hold "Block B (1)"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the competitions of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the competitions of a tournament that is not there are asked for
      Then the website refuses it with "CompetitionsOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the competitions of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the competitions of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists a competition's players

    In the competition's order, the withdrawn among them, each as the
    tournament calls them now.

    Scenario: A player is listed
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: The players are in the competition's order
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone" before "Alex Another"

    Scenario: A player of the tournament who is not entered is not listed
      Given "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed do not hold "Pat Third"

    Scenario: A player is not withdrawn
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed is not withdrawn

    Scenario: A withdrawn player is listed, and is withdrawn
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed is withdrawn

    Scenario: A player with no game in use has none
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed has no game in use

    Scenario: A player with a game in use has one
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed has a game in use

    Scenario: A player carries nothing forward until it is said
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a tournament that is not there are asked for
      Then the website refuses it with "PlayersOfCompetition.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the players of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the players of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists a competition's games

    In the order they were added, archived ones among them, each as the
    tournament calls its players now.

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"

    Scenario: A game says who won and who lost
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is lost by "Alex Another"

    Scenario: A game says what each side scored
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" was won with "26"
      And the game won by "Sam Someone" was lost with "17"

    Scenario: A game that is in use is not archived
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is not archived

    Scenario: An archived game is listed, and says so
      Given "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is archived

    Scenario: A withdrawn game is listed, and says so
      Given "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is withdrawn

    Scenario: A competition with no game lists none
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block B" of "Spring Open" are asked for
      Then the games listed are none

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is lost by "Alex Another"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the games of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the games of a tournament that is not there are asked for
      Then the website refuses it with "GamesOfCompetition.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the games of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the games of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists the two teams of a test

    So as to choose who won a game and who lost: the two teams, the first
    first, each with its players in use.

    Background:
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"

    Scenario: The first team is first
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is "Australia"
      And the second team is "England"

    Scenario: A team says its short name
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is known for short as "AUS"

    Scenario: A team lists its players
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team's players hold "Sam Someone"

    Scenario: A team with no players lists none
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the second team's players hold nobody

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is "Australia"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition that is not a test is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of the competition "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotATest"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website says the reader is not signed in
