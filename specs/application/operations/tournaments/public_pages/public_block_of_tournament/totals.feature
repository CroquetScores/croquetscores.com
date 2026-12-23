@postgres
Feature: A player's matches, games and hoops in a block

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_block.feature`, beside it.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And the block is to be the best of 3
    And the competition is to allow drawn results
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: A player's matches are the matches they have won

    Scenario: Two games won of a best of 3 is a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match won two games to one is a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match lost is not a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 matches won

    Scenario: A match not yet decided is won by neither player
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A match shared one each in a best of 2 is won by neither player
      Given the block is to be the best of 2
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A single game won in a best of 1 is a match won
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: Two players meeting in two rounds of a best of 1 play two matches
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: A match lost in each of two rounds of a best of 1 is two matches lost
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 2 matches lost

    Scenario: A match won with an archived game is not won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

  Rule: A player's matches lost are the matches their opponents have won

    Scenario: A match lost is a match lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 1 match lost

    Scenario: A match won is not a match lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches lost

    Scenario: A match not yet decided is lost by neither player
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 matches lost

  Rule: Two players of a block played in rounds play a match in each

    Scenario: The rounds the block is played in are answered
      Given the block is to be played in 2 rounds
      And "organiser@example.com" has added the block "Block B"
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is played in 2 rounds

    Scenario: A block played once is answered as played in one round
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is played in 1 round

    Scenario: A match won in each round is two matches won
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: A match lost in one round and won in the other is a match each
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 7 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won
      And the player of the block "Sam Someone" is answered with 1 match lost

    Scenario: The games a player won in matches they lost win them no match
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 9 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 11 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A match of the second round not yet decided is won by neither player
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 5 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match won two games to one in the second round is a match won
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 9 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

  Rule: A player's games are the games they have won

    Scenario: A game won is a game
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 game won

    Scenario: A game lost is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 games won

    Scenario: Each game won against the same opponent is counted
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 games won

    Scenario: A drawn game is won by neither player
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: An archived game is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

  Rule: A player's net games are the games they have won less the games they have lost

    Scenario: A game won adds one
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 1

    Scenario: A game lost takes one away
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net games of -1

    Scenario: Every game a player played is counted in net games
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 1

    Scenario: A drawn game counts for nothing in net games
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 0

    Scenario: A drawn game takes nothing from either player's net games
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net games of 0

  Rule: A player's net hoops are the points they scored less the points scored against them

    Scenario: A game won adds its margin
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

    Scenario: A game lost takes its margin away
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of -9

    Scenario: Every game a player played is counted
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 3

    Scenario: A score's points are the number it starts with
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

    Scenario: A player with no games has net hoops of 0
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0

    Scenario: An archived game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0
