@postgres
Feature: What a player carries forward into a block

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

  Rule: What a player carries forward is counted with what they played

    Scenario: Match wins carried forward are matches won
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: Game wins carried forward are games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 3 games won

    Scenario: Game wins carried forward add to net games
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 3

    Scenario: Game losses carried forward take away from net games
      Given "Sam Someone" has been given a carry forward of game losses of 3
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of -2

    Scenario: Match losses carried forward are matches lost
      Given "Sam Someone" has been given a carry forward of match losses of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches lost

    Scenario: Hoops for carried forward add to net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 49

    Scenario: Hoops against carried forward take away from net hoops
      Given "Sam Someone" has been given a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of -21

    Scenario: Net SF% carried forward counts for nothing in a block not played as Advantage
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

  Rule: What a withdrawn player carries forward counts for nothing

    Scenario: Match wins carried forward by a withdrawn player are not matches won
      Given "Sam Someone" has been given a carry forward of match wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: Match losses carried forward by a withdrawn player are not matches lost
      Given "Sam Someone" has been given a carry forward of match losses of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches lost

    Scenario: Game wins carried forward by a withdrawn player are not games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: Game losses carried forward by a withdrawn player are not in net games
      Given "Sam Someone" has been given a carry forward of game losses of 3
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 0

    Scenario: Hoops carried forward by a withdrawn player are not in net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0

    Scenario: What is carried forward counts again once the withdrawal is reversed
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 games won

  Rule: Each player is answered with what they carry forward, as it was given

    Scenario: A player is answered with the match wins they carry forward
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 2 match wins

    Scenario: A count carried as 0 is answered as 0
      Given "Sam Someone" has been given a carry forward of match wins of 0
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 0 match wins

    Scenario: A count not carried is answered as nothing
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward no game wins

    Scenario: A player who carries nothing forward is answered as carrying nothing
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward no match wins

    Scenario: A withdrawn player is answered with what they carry forward
      Given "Sam Someone" has been given a carry forward of match wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 2 match wins
