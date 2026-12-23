@browser @postgres
Feature: A block played as Advantage Golf Croquet is totalled in percentage points

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_grid.feature`, beside it.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-03T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And the block is to be the best of 3
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

  Rule: A block played as Advantage Golf Croquet says so, and totals the percentage points

    The two players of an Advantage game have different targets, so a game is
    kept as the scoring fractions its sides made (`add_game.feature`), and a
    cell shows each as a percentage with the hoops and the target beside it, as
    "83% (5/6)". Net hoops would always favour the player with the larger
    target, so an Advantage block is ordered by the percentage points a player
    made less those made against them, which Croquet England calls net SF%, and
    its total is headed "Net SF%" in place of "Net Hoops". Its values are the
    plain numbers, with no percent sign after them, since the heading already
    says what they are. The page says so
    beneath its results, and how many hoops it is played to is not said, since
    each game has its own targets.

    A block that is not Advantage is shown as it always was.

    Background:
      Given the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block G" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block G" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block G" of "Spring Open"

    Scenario: The page says it is played as Advantage Golf Croquet
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the competition says it is played as Advantage Golf Croquet

    Scenario: A block that is not Advantage says nothing of it
      When the page at "/2026/gc/spring-open/competitions/block-a" is opened
      Then the competition does not say it is played as Advantage Golf Croquet

    Scenario: A block played as Advantage does not say how many hoops it is played to
      Given the competition is said to have a maximum of 14 hoops
      And "organiser@example.com" has added the block "Short Golf" to "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/short-golf" is opened
      Then the competition does not say how many hoops it is played to

    Scenario: A score is shown as its percentage with its hoops and its target
      Given "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "83% (5/6)"
      And the first score where "Alex Another" meets "Sam Someone" is "63% (5/8)"

    Scenario: The totals are headed Matches, Net Games, Games and Net SF%
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the first total of the grid is headed "Matches"
      And the second total of the grid is headed "Net Games"
      And the third total of the grid is headed "Games"
      And the fourth total of the grid is headed "Net SF%"

    Scenario: A player's net SF% is shown
      Given "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the "Net SF%" of "Sam Someone" in the grid are "20"
      And the "Net SF%" of "Alex Another" in the grid are "-20"

    Scenario: A player with no net SF% has 0 shown
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the "Net SF%" of "Sam Someone" in the grid are "0"

    Scenario: Where each match is a single game the totals are Wins and Net SF%
      Given the block is to be the best of 1
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block Single" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block Single" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block Single" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-single" is opened
      Then the first total of the grid is headed "Wins"
      And the second total of the grid is headed "Net SF%"

    Scenario: A tie is said to be told apart by net SF%
      Given the block is to be the best of 1
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has added the block "Block Tie" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block Tie" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block Tie" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block Tie" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 5 of 6 to 5 of 8 in "Block Tie" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-tie" is opened
      Then the page says "Tie breaks are decided by net SF% then who beat who."

    Scenario: A block that is not Advantage is still headed Net Hoops
      When the page at "/2026/gc/spring-open/competitions/block-a" is opened
      Then the fourth total of the grid is headed "Net Hoops"

    Scenario: The page is in the reader's language
      Given a browser that asks for "en-XA"
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then every word in the page's content but the tournament's own is in the test locale

  Rule: An Advantage block shows the net SF% carried forward beneath Net SF%, and counts no hoops carried forward in it

    An Advantage block's last total is percentage points, so what a player
    carries forward into it is their net SF%, which is counted in that total
    (`public_block_of_tournament.feature`) and shown in the carried column
    beneath "Net SF%", as carried net hoops are beneath "Net Hoops" in any
    other block. Hoops cannot be added to percentage points: how many points a
    hoop is worth turns on a target the carry forward does not say. So hoops
    carried forward count for nothing in an Advantage block, and the grid does
    not show them. A player who carries forward only hoops carries forward
    nothing the grid can show, so where nobody carries anything else, the grid
    has no carry forward columns. It is the other way about in a block not
    played as Advantage: net SF% carried forward is neither counted nor shown.

    Background:
      Given the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block G" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block G" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block G" of "Spring Open"

    Scenario: An Advantage block has a carried column beneath Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the grid has 4 carry forward columns

    Scenario: An Advantage block's carry forward columns are headed Matches, Net Games, Games and Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the first carry forward column of the grid is headed "Matches"
      And the second carry forward column of the grid is headed "Net Games"
      And the third carry forward column of the grid is headed "Games"
      And the fourth carry forward column of the grid is headed "Net SF%"

    Scenario: The totals of an Advantage block are still four
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the grid has 4 totals

    Scenario: A player's carried net SF% is shown beneath Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of net SF% of -30
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the carried "Net SF%" of "Sam Someone" in the grid are "-30"

    Scenario: Net SF% carried forward is in a player's Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the "Net SF%" of "Sam Someone" in the grid are "50"

    Scenario: Net SF% alone carried forward shows the carry forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of net SF% of 30
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the grid has 4 carry forward columns

    Scenario: A player who carries forward no net SF% has nothing shown beneath Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the carried "Net SF%" of "Sam Someone" in the grid are ""

    Scenario: Where each match is a single game, an Advantage block's carry forward is Wins and Net SF%
      Given the block is to be the best of 1
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block Single" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block Single" of "Spring Open"
      And "organiser@example.com" has given the player "Sam Someone" in "Block Single" of "Spring Open" a carry forward of net SF% of 30
      When the page at "/2026/gc/spring-open/competitions/block-single" is opened
      Then the first carry forward column of the grid is headed "Wins"
      And the second carry forward column of the grid is headed "Net SF%"

    Scenario: Hoops for carried forward are not in a player's Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the "Net SF%" of "Sam Someone" in the grid are "20"

    Scenario: Hoops against carried forward are not in a player's Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the "Net SF%" of "Sam Someone" in the grid are "20"

    Scenario: Hoops carried forward are not shown beneath Net SF%
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of match wins of 2
      And "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of hoops for of 40
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the carried "Net SF%" of "Sam Someone" in the grid are ""

    Scenario: Hoops alone carried forward show no carry forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block G" of "Spring Open" a carry forward of hoops for of 40
      When the page at "/2026/gc/spring-open/competitions/block-g" is opened
      Then the grid has no carry forward columns

    Scenario: A block that is not Advantage still shows its carried net hoops
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of hoops for of 40
      When the page at "/2026/gc/spring-open/competitions/block-a" is opened
      Then the carried "Net Hoops" of "Sam Someone" in the grid are "40"

    Scenario: A block that is not Advantage does not show net SF% carried forward in its carried net hoops
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of hoops for of 40
      And "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of net SF% of 30
      When the page at "/2026/gc/spring-open/competitions/block-a" is opened
      Then the carried "Net Hoops" of "Sam Someone" in the grid are "40"

    Scenario: Net SF% alone carried forward shows no carry forward in a block that is not Advantage
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of net SF% of 30
      When the page at "/2026/gc/spring-open/competitions/block-a" is opened
      Then the grid has no carry forward columns
