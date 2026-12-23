@postgres
Feature: The players of a block are ranked and placed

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

  Rule: The players are ranked by the share of their matches they have won, then by net hoops where the block goes by net games then net hoops then who beat who

    Scenario: A player with a greater share of their matches won is ranked higher
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Alex Another"

    Scenario: A share is ranked rather than a count
      Given the block is to be the best of 1
      And "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Player" is entered in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Pat Player" 26 to 17 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Chris Third"

    Scenario: A withdrawn player is ranked after everybody who has not withdrawn
      Given "Sam Someone" has beaten "Chris Third" 26 to 10 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 10 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the second player of the block ranked is "Chris Third"
      And the third player of the block ranked is "Alex Another"

    Scenario: Players with the same share are ranked by their net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Players alike in both are ranked in the block's order
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Alex Another"
      And the third player of the block ranked is "Chris Third"

    Scenario: A player who has decided no match is ranked below one who has won a match
      Given "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Alex Another"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Matches carried forward count towards the share
      Given "Chris Third" has been given a carry forward of match wins of 1
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Chris Third"

  Rule: The players are placed as the block's tie break places them

    Scenario: A block is answered with the tie break it goes by
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the block "Block B"
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with the tie break "who-beat-who"

    Scenario: A block that was told no tie break is answered with net games then net hoops then who beat who
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with the tie break "net-games-net-hoops-who-beat-who"

    Scenario: A player with the greatest share of their matches won is placed first
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with the place 1
      And the player of the block "Alex Another" is answered with a place that is not shared

    Scenario: Players who cannot be told apart share a place
      Given the block is to go by the tie break "other"
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with the place 1
      And the player of the block "Sam Someone" is answered with the place 2
      And the player of the block "Chris Third" is answered with the place 2
      And the player of the block "Chris Third" is answered with a place that is shared

    Scenario: A block going by who beat who does not tell players apart by their net hoops
      Given "organiser@example.com" has added the player "Pat Player"
      And the block is to go by the tie break "who-beat-who"
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Player" is entered in the competition
      And "Sam Someone" has beaten "Pat Player" 26 to 25 in the competition
      And "Sam Someone" has beaten "Pat Player" 26 to 25 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Alex Another"
      And the player of the block "Alex Another" is answered with the place 1

    Scenario: A player who has withdrawn is answered with no place
      Given "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with no place

    Scenario: Players level on matches won are answered as level
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with players level on matches won

    Scenario: Nobody is answered as level, or placed, before anything is played
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with no players level on matches won
      And the player of the block "Sam Someone" is answered with no place

    Scenario: A block is answered with what tells its players apart
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first thing that tells the block's players apart is answered as "net games"
      And the second thing that tells the block's players apart is answered as "net hoops"
      And the third thing that tells the block's players apart is answered as "who beat who"

    Scenario: Players with different shares are answered as not level
      Given "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with no players level on matches won
