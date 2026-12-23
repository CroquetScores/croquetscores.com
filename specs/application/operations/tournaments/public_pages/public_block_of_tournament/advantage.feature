@postgres
Feature: A block played as Advantage Golf Croquet is answered in percentage points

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

  Rule: A block played as Advantage Golf Croquet is answered as such, its players totalled in percentage points

    A game in an Advantage block is kept as the scoring fractions its sides
    made (`add_game.feature`), so its points are percentages, and a player's net
    hoops are the percentage points they have made less those made against
    them: their net SF%, which is what Croquet England asks a block of this
    kind to be ordered by, since net hoops would always favour the player with
    the larger target. It is the same sum, so the players are ranked by it as
    they are by net hoops, and nothing in how a block is placed changes.

    So the block is answered with whether it is Advantage, for a page to head
    the sum as the sum it is (`block.feature`).

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the block is to be the best of 1
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And the competition looked at is "Block G"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition

    Scenario: A block played as Advantage is answered as such
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the block answered is played as Advantage

    Scenario: A block not played as Advantage is answered as not
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is not played as Advantage

    Scenario: The winner's net hoops are the percentage points they made less those made against them
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    Scenario: The loser's net hoops are the same less
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of -20

    # Sam made 9 more hoops than were made against them, and Chris only 3 more,
    # but Sam's were against a target of 13 and 20, and Chris's against 3 and 3,
    # so Chris made the greater share of the points and is ranked above.
    Scenario: Players level on matches won are ranked by net SF% and not by hoops
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 12 of 13 to 3 of 20 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

  Rule: Net SF% carried forward into an Advantage block counts, and hoops carried forward count for nothing

    An Advantage block's players are totalled in percentage points, so what
    they bring into it is their net SF% (`carry_forward.feature`), which is
    added to the net SF% of the games they play in it, and so counts in how
    they are ranked, as hoops carried forward do in any other block.

    Hoops carried forward cannot be added to percentage points: how many
    points a hoop is worth turns on a target the carry forward does not say.
    Adding them as they are would put a player ahead by hoops in a block
    ranked so that hoops do not decide it. So hoops carried forward are left
    out of a player's net SF% and so out of how they are ranked. What else a
    player carries forward counts as it does in any block. Everything carried
    forward is still answered as it was given, since it is kept, and the
    block would count the hoops again, and not the net SF%, were it no longer
    Advantage.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the block is to be the best of 1
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And the competition looked at is "Block G"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition

    Scenario: Net SF% carried forward adds to net SF%
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 50

    Scenario: Net SF% carried forward below 0 takes away from net SF%
      Given "Sam Someone" has been given a carry forward of net SF% of -30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of -10

    # Sam made 20 percentage points more than were made against them and Chris
    # 100, but Sam brings 100 more, so Sam is ranked above.
    Scenario: Net SF% carried forward ranks a player
      Given "Sam Someone" has been given a carry forward of net SF% of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Chris Third"

    Scenario: Net SF% carried forward is answered as it was given
      Given "Sam Someone" has been given a carry forward of net SF% of -30
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward -30 net SF%

    Scenario: Hoops for carried forward do not add to net SF%
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    Scenario: Hoops against carried forward do not take away from net SF%
      Given "Sam Someone" has been given a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    # Sam made 20 percentage points more than were made against them and Chris
    # 100, so Chris is ranked above, whatever hoops Sam carries forward.
    Scenario: Hoops carried forward do not rank a player
      Given "Sam Someone" has been given a carry forward of hoops for of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Game wins carried forward still count in an Advantage block
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with 3 games won

    Scenario: Hoops carried forward into an Advantage block are answered as they were given
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 40 hoops for
