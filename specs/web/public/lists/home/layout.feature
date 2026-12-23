@browser @postgres
Feature: The home page is laid out for every width, and speaks the reader's language

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_lists.feature`, beside it.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: The upcoming tournaments are beneath the recent results at every width

    Background:
      Given "organiser@example.com" has created the tournament "The Northern Counties Invitation Golf Croquet Championship"
      And the tournament "The Northern Counties Invitation Golf Croquet Championship" starts on "2026-10-10"

    Scenario: On a wide screen the upcoming tournaments are beneath the recent results
      Given a viewport 1280 pixels wide
      When the home page is opened
      Then the upcoming tournaments are below the recent results

    Scenario: On a phone the upcoming tournaments are beneath the recent results too
      Given a viewport 375 pixels wide
      When the home page is opened
      Then the upcoming tournaments are below the recent results

    Scenario: On a phone the page is no wider than the window
      Given a viewport 375 pixels wide
      When the home page is opened
      Then the page is no wider than the window

    Scenario: On a phone a long name is not cut short
      Given a viewport 375 pixels wide
      When the home page is opened
      Then the name "The Northern Counties Invitation Golf Croquet Championship" is shown whole

  Rule: The tables are drawn as the secondary navigation is, with rows told apart by colour

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-17"
      And "organiser@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-10-24"

    Scenario: The column headings are on the secondary navigation's colour
      When the home page is opened
      Then the column headings of the upcoming tournaments are on the colour the secondary navigation is on

    Scenario: The column headings are in the secondary navigation's words' colour
      When the home page is opened
      Then the column headings of the upcoming tournaments are in the colour the secondary navigation's words are in

    Scenario: The second row is on a colour of its own
      When the home page is opened
      Then the second of the upcoming tournaments is not on the colour the first is on

    Scenario: The third row is on the colour of the first
      When the home page is opened
      Then the third of the upcoming tournaments is on the colour the first is on

    Scenario: There are no lines between the cells
      When the home page is opened
      Then the upcoming tournaments have no lines between their cells

    Scenario: The column headings are on the secondary navigation's colour in dark
      Given a machine that prefers dark
      When the home page is opened
      Then the column headings of the upcoming tournaments are on the colour the secondary navigation is on

  Rule: The two tables have the same columns, as wide in one as in the other

    The recent results are above the upcoming tournaments and read down the
    page with them, but a table sized by what is in it is as wide in each
    column as its own longest cell, so that the dates of one list were wider
    than the other's and the names began in a different place in each. The
    columns have the widths a year's months' have (`year_months.feature`),
    enough for the longest dates and the sport's code and the flag, and the
    tables are drawn as a year's are.

    Background:
      Given the server's clock reads "2026-09-19T10:00:00Z"
      And "organiser@example.com" has created the tournament "Played Open"
      And the tournament "Played Open" starts on "2026-09-20"
      And the tournament "Played Open" finishes on "2026-09-20"
      And "organiser@example.com" has added the player "Sam Someone" to "Played Open"
      And "organiser@example.com" has added the player "Alex Another" to "Played Open"
      And "organiser@example.com" has added the block "Block A" to "Played Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Played Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Played Open"
      And the server's clock reads "2026-09-20T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Played Open"
      And the server's clock reads "2026-09-21T10:00:00Z"
      And "organiser@example.com" has created the tournament "Long Dates Open"
      And the tournament "Long Dates Open" starts on "2026-09-28"
      And the tournament "Long Dates Open" finishes on "2026-10-03"

    Scenario: The dates are as wide in each table
      When the home page is opened
      Then the column "Date" of the recent results is as wide as that of the upcoming tournaments

    Scenario: The names are as wide in each table
      When the home page is opened
      Then the column "Name" of the recent results is as wide as that of the upcoming tournaments

    Scenario: The names begin in the same place in each table
      When the home page is opened
      Then the names of the recent results begin where those of the upcoming tournaments do

    Scenario: The longest dates fit their column
      When the home page is opened
      Then the dates of the upcoming tournaments fit their column

    Scenario: The longest dates fit their column on a phone
      Given a viewport 360 pixels wide and 700 pixels tall
      When the home page is opened
      Then the dates of the upcoming tournaments fit their column

  Rule: On a phone the dates' column is as wide as a weekend's dates, and the names have the rest

    A phone has room for little, and the names are what a reader came for. The
    dates' column is wide enough for the dates that are written on one line,
    which are a day, "19 Nov", and days of one month, "19-21 Nov". Days that
    are in two months, "29 Oct-03 Dec", are longer than that, so they are
    broken on to a second line before their hyphen, with the hyphen
    beginning it, rather than a column made wide for them alone. The names'
    column is what is left. Where there is room, from a tablet's width, the
    dates are on one line as they were (`40rem`, as for the navigation in
    `navigation.feature`).

    Background:
      Given a viewport 375 pixels wide
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "organiser@example.com" has created the tournament "One Day Open"
      And the tournament "One Day Open" starts on "2026-11-19"
      And the tournament "One Day Open" finishes on "2026-11-19"
      And "organiser@example.com" has created the tournament "Weekend Open"
      And the tournament "Weekend Open" starts on "2026-11-19"
      And the tournament "Weekend Open" finishes on "2026-11-21"
      And "organiser@example.com" has created the tournament "Long Dates Open"
      And the tournament "Long Dates Open" starts on "2026-10-29"
      And the tournament "Long Dates Open" finishes on "2026-12-03"

    Scenario: A day is on one line
      When the home page is opened
      Then the dates of "One Day Open" in the upcoming tournaments are on 1 line

    Scenario: Days of one month are on one line
      When the home page is opened
      Then the dates of "Weekend Open" in the upcoming tournaments are on 1 line

    Scenario: Days of two months are on two lines
      When the home page is opened
      Then the dates of "Long Dates Open" in the upcoming tournaments are on 2 lines

    Scenario: Days of two months are broken before the hyphen
      When the home page is opened
      Then the first line of the dates of "Long Dates Open" in the upcoming tournaments is "29 Oct"
      And the second line of the dates of "Long Dates Open" in the upcoming tournaments is "-03 Dec"

    Scenario: The dates' column is narrower than days of two months on one line
      When the home page is opened
      Then the dates' column of the upcoming tournaments is narrower than the dates of "Long Dates Open" on one line

    Scenario: The dates fit their column
      When the home page is opened
      Then the dates of the upcoming tournaments fit their column

    Scenario: The names have the rest of the table
      When the home page is opened
      Then the names' column of the upcoming tournaments begins where the dates' column ends
      And the names' column of the upcoming tournaments ends where the table does

    Scenario: From a tablet's width the dates are on one line
      Given a viewport 768 pixels wide
      When the home page is opened
      Then the dates of "Long Dates Open" in the upcoming tournaments are on 1 line

  Rule: Every word the page says is in the reader's language

    The test locale shows it (`language.feature`). What is nobody's language
    is left out: a tournament's name, which is what its manager called it, its
    dates, whose months are named in the reader's language but whose days are
    numbers, and the years, which are numbers.

    Scenario: The lists are in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      When the home page is opened
      Then every word in the page's content but the tournaments' own is in the test locale

    Scenario: Lists with nothing in them say so in the reader's language
      Given a browser that asks for "en-XA"
      When the home page is opened
      Then every word in the page's content but the tournaments' own is in the test locale

    Scenario: The filter is in the reader's language once a country is chosen
      Given a browser that asks for "en-XA"
      When the home page is opened for the country "nz"
      Then every word in the page's content but the tournaments' own is in the test locale

    Scenario: The drop-down list of years is named in the reader's language
      Given a browser that asks for "en-XA"
      And a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the drop-down list of years is named in the test locale
