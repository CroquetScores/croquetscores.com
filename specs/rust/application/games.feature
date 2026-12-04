@postgres
Feature: Asking whether games have been played

  Some of what can be done to a tournament depends on whether games have been
  played. A player who has played any, in any of its competitions, cannot be
  archived, and a knockout's draw cannot be changed so as to move a player who
  has played in it. The tournament does not know about games: they are kept by
  its competitions. So the application asks its games, and this is what it
  wants of that asking.

  Each answer is yes or no, a count, the players who have played, or the
  rounds of a knockout played, and only that. The games are never told what to
  do about it: refusing is the tournament's, and is specified with it.

  A player in a team who has played any game in use in a test cannot be
  archived either, and a test's games are kept by the test as any
  competition's are. A test with any games in use keeps its teams, and how far
  it has been played bounds what its expected matches and its best-of can be
  changed to: so the games say how many of a test's matches have started, a
  match starting once its two players have a game in use, and the most games
  in use any two of its players have played. Whether a test may be switched
  to or from Advantage turns on whether it has any game kept at all, archived
  or not, so the games say that too.

  The games are the ones the tournament's competitions keep, archived
  competitions among them. An archived game counts for nothing, here as
  anywhere games are counted, so only the games in use are asked about. A
  player has played if they won or lost any game in use in any of them. A
  knockout's draw is fixed once it has a game in use, so a change to the
  places of a knockout that has one moves a player who has played, and a
  change to one that has none moves nobody. What its rounds are the best of
  is not where anybody is, so a change to only that moves nobody.

  What the scenarios say was done is done to the tournament and its
  competitions as they are kept, so that what is asked here does not wait on
  the operations that do it. Whatever was done last is what the next thing
  is done to: the tournament created last, the competition added last, and
  the team added last.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's games
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament has the player "Sam Someone"
    And the tournament has the player "Alex Another"
    And the tournament has the player "Chris Third"
    And the tournament has the block "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: A player has played if they won or lost a game in any of the tournament's competitions

    Scenario: A player who has played no games has not played
      When the games are asked whether "Sam Someone" has played
      Then they say no

    Scenario: A player who won a game has played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether "Sam Someone" has played
      Then they say yes

    Scenario: A player who lost a game has played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether "Alex Another" has played
      Then they say yes

    Scenario: A player who has not played while others have has not played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether "Chris Third" has played
      Then they say no

    Scenario: A player whose only game is archived has not played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked whether "Sam Someone" has played
      Then they say no

    Scenario: A player with a game in use as well as one archived has played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      And "Alex Another" has beaten "Sam Someone" in the competition
      When the games are asked whether "Sam Someone" has played
      Then they say yes

    Scenario: A player who has played only in an archived competition has played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the competition is archived
      When the games are asked whether "Sam Someone" has played
      Then they say yes

    Scenario: A player who has played in another tournament has not played in this one
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And the tournament has the block "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the tournament asked about is the one called "Spring Open"
      When the games are asked whether "Sam Someone" has played
      Then they say no

  Rule: The players who have played are named all at once

    A list of a tournament's players says of each whether they have played,
    so that it offers to archive only those who can be. The games name every
    player who has played at once, so that the list reads the tournament's
    competitions once rather than once for each player.

    Scenario: Where nobody has played they name nobody
      When the games are asked which players have played
      Then they name nobody

    Scenario: A player who won a game is named
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which players have played
      Then they name "Sam Someone"

    Scenario: A player who lost a game is named
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which players have played
      Then they name "Alex Another"

    Scenario: A player who has not played while others have is not named
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which players have played
      Then they do not name "Chris Third"

    Scenario: A player whose only game is archived is not named
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked which players have played
      Then they do not name "Sam Someone"

    Scenario: A player who has played only in an archived competition is named
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the competition is archived
      When the games are asked which players have played
      Then they name "Sam Someone"

  Rule: A change to the places of a knockout that has a game in use moves a player who has played

    Background:
      Given the tournament has the knockout "Final Stage"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition

    Scenario: A change to the places of a knockout with no games moves nobody who has played
      When the games are asked whether changing the competition to 8 places moves a player who has played
      Then they say no

    Scenario: A change to the places of a knockout with a game moves a player who has played
      Given a bye is entered in the competition
      And a bye is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether changing the competition to 8 places moves a player who has played
      Then they say yes

    Scenario: A change to the places of a knockout whose only game is archived moves nobody who has played
      Given a bye is entered in the competition
      And a bye is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked whether changing the competition to 8 places moves a player who has played
      Then they say no

    Scenario: A knockout said again with the places it has moves nobody who has played
      Given a bye is entered in the competition
      And a bye is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether changing the competition to 4 places moves a player who has played
      Then they say no

    Scenario: A game in another competition moves nobody in the knockout
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the competition looked at is "Final Stage"
      When the games are asked whether changing the competition to 8 places moves a player who has played
      Then they say no

    Scenario: A competition that is not a knockout moves nobody who has played
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether changing the competition to 8 places moves a player who has played
      Then they say no

  Rule: A change to what a round of a knockout is the best of moves nobody

    Scenario: A change to the best-of of the final of a knockout with a game moves nobody who has played
      Given the tournament has the knockout "Final Stage"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether making the final of the competition the best of 3 moves a player who has played
      Then they say no

  Rule: A knockout's rounds are played where a match is won by playing it, or has a game in use

    Whether a round has a match decided, or any game at all, is what a change
    to what the round is the best of turns on, and the tournament does not
    know it. A match is decided by playing it once one of its players has won
    more than half of what its round is the best of: a player through on a
    bye, or because the other player withdrew, has not played for it. Each
    round is named once, however many of its matches are played.

    Background:
      Given the tournament has the player "Dana Fourth"
      And the tournament has the knockout "Final Stage"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Dana Fourth" is entered in the competition

    Scenario: A knockout with no games has no round with a decided match
      When the games are asked which rounds of the competition have a decided match
      Then they name no round

    Scenario: A match won by playing it is a decided match of its round
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name the first round

    Scenario: A round with two decided matches is named once
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Dana Fourth" in the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name the first round alone

    Scenario: A match won in a later round is a decided match of that round
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Dana Fourth" in the competition
      And "Sam Someone" has beaten "Chris Third" in the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name the second round

    Scenario: A match not yet won is not decided, though it has a game
      Given the competition's first round is made the best of 3
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name no round

    Scenario: A player whose opponent withdrew has not decided a match by playing it
      Given "Alex Another" has withdrawn from the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name no round

    Scenario: A player through on a bye has not decided a match by playing it
      Given the tournament has the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And a bye is entered in the competition
      When the games are asked which rounds of the competition have a decided match
      Then they name no round

    Scenario: A knockout with no games has no round with a game
      When the games are asked which rounds of the competition have a game
      Then they name no round

    Scenario: A match not yet won has a game in its round
      Given the competition's first round is made the best of 3
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which rounds of the competition have a game
      Then they name the first round

    Scenario: A round with two matches with a game is named once
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Dana Fourth" in the competition
      When the games are asked which rounds of the competition have a game
      Then they name the first round alone

    Scenario: A game in a later round puts a game in that round
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "Chris Third" has beaten "Dana Fourth" in the competition
      And "Sam Someone" has beaten "Chris Third" in the competition
      When the games are asked which rounds of the competition have a game
      Then they name the second round

    Scenario: An archived game decides no match
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked which rounds of the competition have a decided match
      Then they name no round

    Scenario: An archived game puts no game in its round
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked which rounds of the competition have a game
      Then they name no round

    Scenario: A competition that is not a knockout has no round played
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked which rounds of the competition have a game
      Then they name no round

  Rule: A player in a team has played if they won or lost a game in any of the tournament's tests

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the team has the player "Jo Jones"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A player in a team who has not played says no
      Given the tournament has a test between its teams
      When the games are asked whether "Pat Player" of a team has played
      Then they say no

    Scenario: A player in a team who won a game says yes
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked whether "Pat Player" of a team has played
      Then they say yes

    Scenario: A player in a team who lost a game says yes
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked whether "Kim Keeper" of a team has played
      Then they say yes

    Scenario: A player in a team who has not played while others have says no
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked whether "Jo Jones" of a team has played
      Then they say no

    Scenario: A player in a team whose only game is archived says no
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the games are asked whether "Pat Player" of a team has played
      Then they say no

  Rule: The players in teams who have played are named all at once

    A list of a team's players says of each whether they have played, so
    that it offers to archive only those who can be. The games name every
    player in a team who has played at once, so that the list reads the
    tournament's tests once rather than once for each player.

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the team has the player "Jo Jones"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"
      And the tournament has a test between its teams

    Scenario: Where nobody has played they name nobody
      When the games are asked which players in teams have played
      Then they name nobody

    Scenario: A player in a team who won a game is named
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked which players in teams have played
      Then they name "Pat Player"

    Scenario: A player in a team who lost a game is named
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked which players in teams have played
      Then they name "Kim Keeper"

    Scenario: A player in a team who has not played while others have is not named
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked which players in teams have played
      Then they do not name "Jo Jones"

    Scenario: A player in a team whose only game is archived is not named
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the games are asked which players in teams have played
      Then they name nobody

  Rule: A test has games in use if it has any game in use

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A test with no games has no games in use
      Given the tournament has a test between its teams
      When the games are asked whether the competition has any games in use
      Then they say no

    Scenario: A test with a game has games in use
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked whether the competition has any games in use
      Then they say yes

    Scenario: A test whose only game is archived has no games in use
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the games are asked whether the competition has any games in use
      Then they say no

  Rule: A test has a game kept if it has any game, archived or not

    Whether a test may be switched to or from Advantage turns on this, since a
    game of one is kept as a scoring fraction and a game of the other as typed
    points, and an archived game can be restored.

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A test with no games has no game kept
      Given the tournament has a test between its teams
      When the games are asked whether the competition has any game kept
      Then they say no

    Scenario: A test with a game has a game kept
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the games are asked whether the competition has any game kept
      Then they say yes

    Scenario: A test whose only game is archived still has a game kept
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the games are asked whether the competition has any game kept
      Then they say yes

  Rule: Any competition has a game kept if it has any game, archived or not

    Whether a block, a knockout or a Swiss may be switched to or from
    Advantage turns on this, as a test's does, and is asked of the competition
    alone.

    Scenario: A competition with no games keeps none
      When the games are asked whether the competition keeps any game
      Then they say no

    Scenario: A competition with a game keeps one
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the games are asked whether the competition keeps any game
      Then they say yes

    Scenario: A competition whose only game is archived still keeps one
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the games are asked whether the competition keeps any game
      Then they say yes

    Scenario: A competition keeps none where only another competition has a game
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the tournament has the block "Block B"
      When the games are asked whether the competition keeps any game
      Then they say no

  Rule: A test's matches started are the pairs of players with a game in use

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the team has the player "Jo Jones"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A test with no games has no matches started
      Given the tournament has a test between its teams
      When the games are asked how many matches of the competition have started
      Then they say 0

    Scenario: Two games between the same players are one match started
      Given the test's matches are to be each the best of 3
      And the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And "Kim Keeper" has beaten "Pat Player" in the competition
      When the games are asked how many matches of the competition have started
      Then they say 1

    Scenario: Games between different pairs are a match started each
      Given the test is to be expected to have 21 matches
      And the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And "Jo Jones" has beaten "Kim Keeper" in the competition
      When the games are asked how many matches of the competition have started
      Then they say 2

    Scenario: A match whose only game is archived has not started
      Given the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the games are asked how many matches of the competition have started
      Then they say 0

  Rule: The most games two players have played in a test counts the games in use alone

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the team has the player "Jo Jones"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A test with no games has had no games between any two
      Given the tournament has a test between its teams
      When the games are asked the most games two players have played in the competition
      Then they say 0

    Scenario: The most games is the games of the pair who have played most
      Given the test is to be expected to have 21 matches
      And the test's matches are to be each the best of 3
      And the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And "Kim Keeper" has beaten "Pat Player" in the competition
      And "Jo Jones" has beaten "Kim Keeper" in the competition
      When the games are asked the most games two players have played in the competition
      Then they say 2

    Scenario: An archived game is not counted
      Given the test's matches are to be each the best of 3
      And the tournament has a test between its teams
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And "Kim Keeper" has beaten "Pat Player" in the competition
      And the last game is archived
      When the games are asked the most games two players have played in the competition
      Then they say 1
