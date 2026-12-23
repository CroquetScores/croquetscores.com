@browser @postgres
Feature: A block's page is one of its views, among the tournament's sections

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

  Rule: On a phone the grid scrolls across within the page

    Background:
      Given "organiser@example.com" has added the block "Block C" to "Spring Open"
      And 8 players have been entered in "Block C" of "Spring Open"

    Scenario: On a phone the page is no wider than the window
      Given a viewport 375 pixels wide
      When the page at "/2026/ac/spring-open/competitions/block-c" is opened
      Then the page is no wider than the window

    Scenario: On a phone the grid can be scrolled across
      Given a viewport 375 pixels wide
      When the page at "/2026/ac/spring-open/competitions/block-c" is opened
      Then the grid can be scrolled across

  Rule: The block's three views are offered, the grid marked

    Scenario: The views are offered in order
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first view offered is "Grid"
      And the second view offered is "Summary"
      And the third view offered is "Order of Play"

    Scenario: The grid is marked as the view being read
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Grid" is marked as the one being read

    Scenario: The summary is not marked
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Summary" is not marked as the one being read

    Scenario: Grid leads to the grid
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      When the view "Grid" is pressed
      Then the address is "/2026/ac/spring-open/competitions/block-a/grid"

    Scenario: Summary leads to the summary
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      When the view "Summary" is pressed
      Then the address is "/2026/ac/spring-open/competitions/block-a/summary"

    Scenario: Order of Play leads to the order of play
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      When the view "Order of Play" is pressed
      Then the address is "/2026/ac/spring-open/competitions/block-a/order-of-play"

  Rule: The block's own address shows the view a reader chose last

    Scenario: A reader who has chosen no view is shown the grid
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Grid" is marked as the one being read

    Scenario: A reader who chose the summary is shown the summary
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      And the view "Summary" is pressed
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Summary" is marked as the one being read

    Scenario: A reader who chose the order of play is shown the order of play
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      And the view "Order of Play" is pressed
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Order of Play" is marked as the one being read

    Scenario: A reader who chose the grid again is shown the grid
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      And the view "Summary" is pressed
      And the view "Grid" is pressed
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Grid" is marked as the one being read

    Scenario: Following a link to a view chooses it
      Given the page at "/2026/ac/spring-open/competitions/block-a/order-of-play" is open
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the view "Order of Play" is marked as the one being read

    Scenario: The section bar leads to the view chosen
      Given the page at "/2026/ac/spring-open/competitions/block-a/summary" is open
      And the page at "/2026/ac/spring-open" is open
      When the section "Block A" is pressed
      Then the view "Summary" is marked as the one being read

    Scenario: The view chosen is the one every block is shown in
      Given "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the page at "/2026/ac/spring-open/competitions/block-a/summary" is open
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the view "Summary" is marked as the one being read

    Scenario: The view chosen is kept in a cookie never sent in the clear
      When the page at "/2026/ac/spring-open/competitions/block-a/summary" is opened
      Then the view chosen is kept in a cookie marked Secure

    Scenario: The view chosen is kept in a cookie no script on the page can read
      When the page at "/2026/ac/spring-open/competitions/block-a/summary" is opened
      Then the view chosen is kept in a cookie marked HttpOnly

  Rule: Its sections are the tournament's, with the block marked

    Scenario: The block is marked as the section being read
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the section "Block A" is marked as current

    Scenario: Recent is not marked
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the section "Recent" is not marked as current

  Rule: An address with no block a reader is sent to is not a page

    Scenario: A slug no competition has is not found
      When the page at "/2026/ac/spring-open/competitions/block-z" is opened
      Then the page says "Not found"

    Scenario: An archived block is not found
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the page says "Not found"

    Scenario: An archived tournament's blocks are not found
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the page says "Not found"

    Scenario: An old address leads to the block where the tournament is now
      Given "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the address is "/2026/gc/spring-open/competitions/block-a"

    Scenario: An old address in another script leads to the block where the tournament is now
      Given "organiser@example.com" has created the tournament "Кубок"
      And "organiser@example.com" has added the block "Block A" to "Кубок"
      And "organiser@example.com" has moved the tournament "Кубок" to the sport "gc"
      When the page at "/2026/ac/кубок/competitions/block-a" is opened
      Then the competition is headed "Block A"

  Rule: Every word the page says is in the reader's language

    The test locale shows it (`language.feature`). What is nobody's language
    is left out: the block's name, the players' names, initials and what they
    represent, the scores, the totals and what is carried forward, which are
    what the tournament's managers and scorers typed or what is counted from
    it.

    Scenario: The page is in the reader's language
      Given a browser that asks for "en-XA"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then every word in the page's content but the tournament's own is in the test locale

    Scenario: The carry forward is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has given the player "Sam Someone" in "Block A" of "Spring Open" a carry forward of match wins of 2
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then every word in the page's content but the tournament's own is in the test locale
