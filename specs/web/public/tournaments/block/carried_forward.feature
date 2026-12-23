@browser @postgres
Feature: A block's grid shows what its players carry forward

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

  Rule: Where anybody in the block carries something forward, the grid shows it between the players' columns and the totals

    Most blocks carry nothing forward, and a group of empty columns would only
    make the grid wider than a phone sooner, so the group is there only where
    it has something to show. It stands next to the totals so that each carried
    column is read beside the total it is counted into, and its columns are
    headed together because, on their own, "Matches" twice in a row would not
    say which is which.

    Scenario: Nothing is shown where nobody carries anything forward
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the grid has no carry forward columns

    Scenario: The carry forward is shown where a player carries something forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the grid has 4 carry forward columns

    Scenario: The carry forward is shown where a player carries forward 0
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 0
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the grid has 4 carry forward columns

    Scenario: The carry forward is shown where only a withdrawn player carries something forward
      Given "organiser@example.com" has given the player "Alex Another" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the grid has 4 carry forward columns

    Scenario: The carry forward columns are headed together
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carry forward columns of the grid are headed "Carry Forward"

    Scenario: The carry forward's heading spans its columns
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the heading of the carry forward spans every carry forward column of the grid

    Scenario: The carry forward columns are headed in order
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first carry forward column of the grid is headed "Matches"
      And the second carry forward column of the grid is headed "Net Games"
      And the third carry forward column of the grid is headed "Games"
      And the fourth carry forward column of the grid is headed "Net Hoops"

    Scenario: A carry forward column is named in full
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first carry forward column of the grid is named "Carry Forward Matches"

    Scenario: A carry forward column headed in two words has a word to a line
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the second carry forward column of the grid is headed in 2 lines

    Scenario: The carry forward comes after the players' columns
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carry forward columns of the grid come after its players' columns

    Scenario: The carry forward comes before the totals
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carry forward columns of the grid come before its totals

    Scenario: The totals are still four
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the grid has 4 totals

  Rule: A carried column holds what the carry forward adds to the total of its name

    Scenario: A player's carried match wins are their carried matches
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Matches" of "Sam Someone" in the grid are "2"

    Scenario: A player's carried game wins are their carried games
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of game wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Games" of "Sam Someone" in the grid are "2"

    Scenario: A player's carried game wins add to their carried net games
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of game wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Net Games" of "Sam Someone" in the grid are "2"

    Scenario: A player's carried game losses take away from their carried net games
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of game losses of 3
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Net Games" of "Sam Someone" in the grid are "-3"

    Scenario: A player's carried hoops for are their carried net hoops
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of hoops for of 40
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Net Hoops" of "Sam Someone" in the grid are "40"

    Scenario: A player's carried hoops against take away from their carried net hoops
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of hoops against of 30
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Net Hoops" of "Sam Someone" in the grid are "-30"

    Scenario: A count carried as 0 is shown as 0
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 0
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Matches" of "Sam Someone" in the grid are "0"

    Scenario: A carried column none of whose counts are carried is blank
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Games" of "Sam Someone" in the grid are ""

    Scenario: A player who carries nothing forward has nothing shown
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Matches" of "Alex Another" in the grid are ""

    Scenario: The totals count what is carried forward with what is played
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Matches" of "Sam Someone" in the grid are "3"

    Scenario: What is played is not counted in what is carried forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Matches" of "Sam Someone" in the grid are "2"

  Rule: A withdrawn player's carry forward is shown, struck through, and counts for nothing

    Scenario: A withdrawn player's carry forward is shown
      Given "organiser@example.com" has given the player "Alex Another" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carried "Matches" of "Alex Another" in the grid are "2"

    Scenario: A withdrawn player's carry forward is struck through
      Given "organiser@example.com" has given the player "Alex Another" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carry forward of "Alex Another" in the grid is struck through

    Scenario: The carry forward of a player who has not withdrawn is not struck through
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the carry forward of "Sam Someone" in the grid is not struck through

    Scenario: A withdrawn player's carry forward does not count in their totals
      Given "organiser@example.com" has given the player "Alex Another" in "Block A" of "Spring Open" a carry forward of match wins of 2
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Matches" of "Alex Another" in the grid are "0"

  Rule: Where each match is a single game, the carry forward is wins and net hoops

    Background:
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"

    Scenario: The carry forward columns are headed in order
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first carry forward column of the grid is headed "Wins"
      And the second carry forward column of the grid is headed "Net Hoops"

    Scenario: There are two carry forward columns
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 2 carry forward columns

    Scenario: A player's carried game wins are their carried wins
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the carried "Wins" of "Sam Someone" in the grid are "1"

    Scenario: A player's carried net hoops are shown
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of hoops against of 3
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the carried "Net Hoops" of "Sam Someone" in the grid are "-3"

  Rule: Where each match is a single game and anybody carries forward match wins other than their game wins, the grid shows matches too

    The placings go by matches won, so a carry forward of match wins that the
    "Wins" column does not count would place a player where nothing on the
    grid says why. Showing the matches beside the wins, only where the two
    can differ, keeps the grid of most single-game blocks as narrow as it was,
    and keeps both counts as they were given rather than taking one for the
    other: carry forwards already given would otherwise come to be counted
    differently from how they were placed when they were given.

    Background:
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"

    Scenario: The totals are headed in order
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first total of the grid is headed "Matches"
      And the second total of the grid is headed "Wins"
      And the third total of the grid is headed "Net Hoops"

    Scenario: There are three totals
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 3 totals

    Scenario: The carry forward columns are headed in order
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first carry forward column of the grid is headed "Matches"
      And the second carry forward column of the grid is headed "Wins"
      And the third carry forward column of the grid is headed "Net Hoops"

    Scenario: There are three carry forward columns
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 3 carry forward columns

    Scenario: A player's carried match wins are their carried matches
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the carried "Matches" of "Sam Someone" in the grid are "1"

    Scenario: A player's carried match wins are not their carried wins
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the carried "Wins" of "Sam Someone" in the grid are ""

    Scenario: A player's matches count the match wins they carry forward with what they play
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the "Matches" of "Sam Someone" in the grid are "2"

    Scenario: A player's wins do not count the match wins they carry forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the "Wins" of "Sam Someone" in the grid are "1"

    Scenario: Carried game wins with no match wins show the matches too
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 3 totals

    Scenario: A player's matches do not count the game wins they carry forward
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the "Matches" of "Sam Someone" in the grid are "0"

    Scenario: A withdrawn player's carried match wins show the matches too
      Given "organiser@example.com" has given the player "Alex Another" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 3 totals

    Scenario: Match wins carried as many as game wins show no matches
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 1
      And "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of game wins of 1
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 2 totals

    Scenario: Match wins carried as 0 with no game wins show no matches
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of match wins of 0
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 2 totals

    Scenario: Carried hoops alone show no matches
      Given "organiser@example.com" has given the player "Sam Someone" in "Block B" of "Spring Open" a carry forward of hoops for of 3
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 2 totals
