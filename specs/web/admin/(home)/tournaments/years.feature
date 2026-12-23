@browser @postgres
Feature: The admin's list is of one year at a time

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_list.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: The list is of one year, and this year to begin with

    Scenario: This year's tournaments are listed to begin with
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      When the admin is opened
      Then the tournament "Spring Open" is listed

    Scenario: Last year's tournaments are not listed to begin with
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the admin is opened
      Then the tournament "Spring Open" is not listed

    Scenario: The year listed to begin with is said
      When the admin is opened
      Then the year chosen is 2026

    Scenario: Another year's tournaments are listed once it is chosen
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      And the admin is open
      When the year 2025 is chosen
      Then the tournament "Spring Open" is listed

    Scenario: The year chosen before is no longer listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2025-10-03"
      And the admin is open
      When the year 2025 is chosen
      Then the tournament "Spring Open" is not listed

    Scenario: A tournament over the new year is listed in the year it starts
      Given "organiser@example.com" has created the tournament "New Year Open"
      And the tournament "New Year Open" starts on "2025-12-30"
      And the tournament "New Year Open" finishes on "2026-01-02"
      And the admin is open
      When the year 2025 is chosen
      Then the tournament "New Year Open" is listed

    Scenario: A tournament over the new year is not listed in the year it finishes
      Given "organiser@example.com" has created the tournament "New Year Open"
      And the tournament "New Year Open" starts on "2025-12-30"
      And the tournament "New Year Open" finishes on "2026-01-02"
      When the admin is opened
      Then the tournament "New Year Open" is not listed

    Scenario: A year with no tournaments says so
      When the admin is opened
      Then the list says there are no tournaments

  Rule: The years offered are those the reader has tournaments in, newest first

    A year is offered for a tournament the reader manages or scores, archived
    or not, on this website. This year is offered whether they have a
    tournament in it or not, since it is where the list starts, and it takes
    its place among the others: a tournament already set up for next year puts
    next year before it.

    Scenario: A year the reader has a tournament in is offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      When the admin is opened
      Then the year 2024 is offered

    Scenario: A year the reader scores a tournament in is offered
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the year 2024 is offered

    Scenario: A year of archived tournaments alone is offered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the year 2024 is offered

    Scenario: This year is offered when the reader has no tournament in it
      When the admin is opened
      Then the year 2026 is offered

    Scenario: A year the reader has no tournament in is not offered
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      When the admin is opened
      Then the year 2024 is not offered

    Scenario: A year of another website's tournaments alone is not offered
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "gateballscores.com"
      And the tournament "Spring Open" starts on "2024-10-03"
      When the admin is opened
      Then the year 2024 is not offered

    Scenario: The years are offered newest first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2024-10-03"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2027-03-06"
      When the admin is opened
      Then the first year offered is 2027
      And the second year offered is 2026
      And the third year offered is 2024

    Scenario: A year is offered once however many tournaments are in it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      When the admin is opened
      Then 1 year is offered

  Rule: The years fit the width of the window

    The section bar wraps its tabs rather than hiding any (`docs/LAYOUT.md`),
    because they are the page's own sections. Years are not: they grow by one
    every season, and a club with fifteen years of tournaments would wrap onto
    four rows on a phone before the list had begun. So the newest years are
    tabs, as many as fit on one row of the bar, and the years that do not fit
    are in a drop-down list at the end of the row. Where every year fits there
    is no drop-down list at all. It is the window's width now that decides,
    not its width when the admin was opened, since turning a phone round
    changes it.

    The year chosen is marked where it is. As a tab it is on black, as the
    section being read is (`docs/LAYOUT.md`). In the drop-down list it is the item
    selected, and no tab is on black. Where the year chosen is a tab, the
    drop-down list selects none of its years and says "Earlier years", which
    is also its name for a reader who is listening rather than looking.

    Scenario: A few years on a phone are all tabs
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the admin is opened
      Then every year offered is a tab

    Scenario: A few years on a phone need no drop-down list
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the admin is opened
      Then no drop-down list of years is offered

    Scenario: Many years on a phone keep the newest as a tab
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the year 2026 is a tab

    Scenario: Many years on a phone put the oldest in the drop-down list
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the year 2015 is in the drop-down list

    Scenario: A year that is a tab is not in the drop-down list as well
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the year 2026 is not in the drop-down list

    Scenario: The tabs and the drop-down list keep to one row
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the years take one row of the bar

    Scenario: Many years on a wide screen are all tabs
      Given a viewport 1200 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then every year offered is a tab

    Scenario: Narrowing the window moves the oldest years into the drop-down list
      Given a viewport 1200 pixels wide
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      And the admin is open
      When the window is narrowed to 375 pixels
      Then the year 2015 is in the drop-down list

    Scenario: Widening the window brings every year back as a tab
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      And the admin is open
      When the window is widened to 1200 pixels
      Then every year offered is a tab

    Scenario: The year chosen as a tab is on black
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the tab for 2026 is marked as the year chosen

    Scenario: A year not chosen is not on black
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the tab for 2025 is not marked as the year chosen

    Scenario: The drop-down list selects no year while the year chosen is a tab
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the drop-down list selects no year

    Scenario: The year chosen in the drop-down list is the item selected
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin for 2015 is opened
      Then the year selected in the drop-down list is 2015

    Scenario: No tab is on black while the year chosen is in the drop-down list
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin for 2015 is opened
      Then no tab is marked as the year chosen

    Scenario: Choosing a year from the drop-down list lists it
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      And the admin is open
      When 2015 is chosen from the drop-down list
      Then the address is "/admin/2015"

    Scenario: The drop-down list is named for a screen reader
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the drop-down list is named "Earlier years"

    Scenario: The drop-down list can be pressed with a thumb
      Given "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the drop-down list is at least 44 pixels tall

  Rule: The year chosen is in the address

    Scenario: Choosing a year puts it in the address
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      And the admin is open
      When the year 2025 is chosen
      Then the address is "/admin/2025"

    Scenario: A year's address lists that year's tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the admin for 2025 is opened
      Then the tournament "Spring Open" is listed

    Scenario: A year's address says which year it is
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      When the admin for 2025 is opened
      Then the year chosen is 2025

    Scenario: Going back returns to the year before
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2025-10-03"
      And the admin is open
      And the year 2025 is chosen
      When the browser goes back
      Then the year chosen is 2026

    Scenario: The admin's front door stays where it is
      When the admin is opened
      Then the address is "/admin/"
