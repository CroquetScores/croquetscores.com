@browser @postgres
Feature: The home page offers every tournament of the years the upcoming ones start in

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_lists.feature`, beside it.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: Every tournament in the years the upcoming tournaments start in is offered beneath them

    The way beneath the upcoming tournaments is for a reader after one further
    off or long finished, so it leads to the year the upcoming tournaments are
    in. A tournament is in the year it starts in, which is the year whose page
    lists it (`tournaments_in_year.feature`). Upcoming tournaments start in at
    most two years, around the new year, and then each year is offered, the
    earlier first, so that every tournament listed has the way to its year
    beneath it. With nothing upcoming there is no year to go by, and this year
    by the server's clock is offered.

    Scenario: This year's tournaments are offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      When the home page is opened
      Then the upcoming tournaments are followed by "All tournaments in 2026"

    Scenario: This year's tournaments are at this year's address
      Given the home page is open
      When "All tournaments in 2026" is pressed
      Then the address is "/2026"

    Scenario: This year is the year by the server's clock
      Given the server's clock reads "2027-01-01T00:30:00Z"
      When the home page is opened
      Then the upcoming tournaments are followed by "All tournaments in 2027"

    Scenario: This year's tournaments are offered when nothing is upcoming
      When the home page is opened
      Then the upcoming tournaments are followed by "All tournaments in 2026"

    Scenario: Next year's tournaments are offered when every upcoming tournament starts next year
      Given the server's clock reads "2026-12-20T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2027-01-10"
      When the home page is opened
      Then the upcoming tournaments are followed by "All tournaments in 2027"
      And 1 way is beneath the upcoming tournaments

    Scenario: Next year's tournaments are at next year's address
      Given the server's clock reads "2026-12-20T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2027-01-10"
      And the home page is open
      When "All tournaments in 2027" is pressed
      Then the address is "/2027"

    Scenario: Each year the upcoming tournaments start in is offered
      Given the server's clock reads "2026-12-20T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2027-01-10"
      And "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-12-28"
      When the home page is opened
      Then 2 ways are beneath the upcoming tournaments
      And the first way beneath the upcoming tournaments is "All tournaments in 2026"
      And the second way beneath the upcoming tournaments is "All tournaments in 2027"

    Scenario: The years are offered in order however the upcoming tournaments are sorted
      Given the server's clock reads "2026-12-20T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2027-01-10"
      And "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-12-28"
      And the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the first way beneath the upcoming tournaments is "All tournaments in 2026"
      And the second way beneath the upcoming tournaments is "All tournaments in 2027"

    Scenario: A year is offered once however many upcoming tournaments start in it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-11-07"
      When the home page is opened
      Then 1 way is beneath the upcoming tournaments

    # The one case where the way leads to last year rather than this one. It
    # goes to the year whose page lists the tournament, as every other case
    # does; offering this year instead whenever every upcoming tournament
    # started last year would leave the tournament without the way to its
    # year. Decided by the owner on issue #1421, and the scenario to change
    # if that is ever decided the other way.
    Scenario: A tournament carried over the new year is offered in the year it started
      Given the server's clock reads "2027-01-01T10:00:00Z"
      And "organiser@example.com" has created the tournament "New Year Open"
      And the tournament "New Year Open" starts on "2026-12-31"
      And the tournament "New Year Open" finishes on "2027-01-02"
      When the home page is opened
      Then the upcoming tournaments are followed by "All tournaments in 2026"

    Scenario: The year of a tournament the filter leaves out is not offered
      Given the server's clock reads "2026-12-20T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2027-01-10"
      And the home page is open
      And "Scotland" is chosen as the country
      When "Filter" is pressed
      Then the upcoming tournaments are followed by "All tournaments in 2026"

  Rule: The way to a year's tournaments keeps the filter

    The filter is what the reader is looking at, so moving to a year's page
    narrows it as the home page was. Sorting is not carried over: the home
    page's two lists and a year's list are not sorted alike.

    Scenario: The way to a year's tournaments keeps the country
      Given the home page is open
      And "Scotland" is chosen as the country
      And "Filter" is pressed
      When "All tournaments in 2026" is pressed
      Then the country chosen is "Scotland"

    Scenario: The way to a year's tournaments keeps the sport
      Given the home page is open
      And "Association Croquet" is chosen as the sport
      And "Filter" is pressed
      When "All tournaments in 2026" is pressed
      Then the sport chosen is "Association Croquet"

    Scenario: The way to a year's tournaments keeps the region
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      And "Filter" is pressed
      When "All tournaments in 2026" is pressed
      Then the region chosen is "Canterbury"

    Scenario: The way to a year's tournaments does not keep the sorting
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And the column "Name" of the upcoming tournaments is pressed
      When "All tournaments in 2026" is pressed
      Then the address is "/2026?country=nz"

  Rule: The years with tournaments are the secondary navigation, newest first

    Scenario: A year with a tournament in it is offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      When the home page is opened
      Then the year 2024 is offered

    Scenario: A year with no tournament in it is not offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      When the home page is opened
      Then the year 2026 is not offered

    Scenario: A year of archived tournaments alone is not offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the home page is opened
      Then the year 2024 is not offered

    Scenario: A year of another website's tournaments alone is not offered
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "gateballscores.com"
      And the tournament "Spring Open" starts on "2024-10-03"
      When the home page is opened
      Then the year 2024 is not offered

    Scenario: The years are offered newest first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2027-03-06"
      When the home page is opened
      Then the first year offered is 2027
      And the second year offered is 2024

    Scenario: A year leads to its tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And the home page is open
      When the year 2024 is pressed
      Then the address is "/2024"

    Scenario: A year keeps the country chosen
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And the home page is open
      And "Scotland" is chosen as the country
      And "Filter" is pressed
      When the year 2024 is pressed
      Then the country chosen is "Scotland"

    Scenario: A year keeps the region chosen
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And the home page is open
      And "Scotland" is chosen as the country
      And "Filter" is pressed
      And "Angus" is chosen as the region
      And "Filter" is pressed
      When the year 2024 is pressed
      Then the region chosen is "Angus"

    Scenario: A year keeps the sport chosen
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And the home page is open
      And "Association Croquet" is chosen as the sport
      And "Filter" is pressed
      When the year 2024 is pressed
      Then the sport chosen is "Association Croquet"

    Scenario: A year does not keep the sorting
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And the column "Name" of the upcoming tournaments is pressed
      When the year 2024 is pressed
      Then the address is "/2024?country=nz"

    Scenario: No year is marked on the home page
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      When the home page is opened
      Then no year is marked as chosen

    Scenario: A website with no tournaments has no secondary navigation
      When the home page is opened
      Then no section bar is shown

  Rule: The years fit the width of the window

    Scenario: A few years on a phone are all tabs
      Given a viewport 375 pixels wide
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the home page is opened
      Then every year offered is a tab

    Scenario: A few years on a phone need no drop-down list
      Given a viewport 375 pixels wide
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the home page is opened
      Then no drop-down list of years is offered

    Scenario: Many years on a phone keep the newest as a tab
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the year 2026 is a tab

    Scenario: Many years on a phone put the oldest in the drop-down list
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the year 2015 is in the drop-down list

    Scenario: A year that is a tab is not in the drop-down list as well
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the year 2026 is not in the drop-down list

    Scenario: The tabs and the drop-down list keep to one row
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the years take one row of the bar

    Scenario: Many years on a wide screen are all tabs
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then every year offered is a tab

    Scenario: The drop-down list opens with no scripting
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      And the home page is open
      When the drop-down list of years is pressed
      Then the year 2015 is visible

    Scenario: A year in the drop-down list leads to its tournaments
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      And the home page is open
      And the drop-down list of years is pressed
      When the year 2015 is pressed
      Then the address is "/2015"

    Scenario: The drop-down list is named
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the drop-down list is named "Earlier years"

    Scenario: The drop-down list can be pressed with a thumb
      Given a viewport 375 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the home page is opened
      Then the drop-down list is at least 44 pixels tall
