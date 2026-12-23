@browser @postgres
Feature: The admin's list is a hundred tournaments to a page

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_list.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: The list is a hundred tournaments to a page

    The list of an administrator, or of a world ranking officer, can be every
    tournament on the website in a year, which is more than a phone should be
    asked to draw at once. A hundred are listed to a page, in the order the
    list is in, with "Previous", "Next" and "Page 2 of 5" beneath, left out where
    everything fits on one page. The page is in the address as the year is
    (`/admin/2026?page=2`), so the back button undoes a turn. A page beyond the
    last is the last, and one that is not a whole number is the first, since
    nothing here is the reader's mistake to refuse. The page is counted over
    the list as narrowed, so a filter shortens it, and choosing a filter, or
    another year, goes back to the first.

    Background:
      Given the tournament is to start at "2026-10-10T00:00:00Z"
      And "organiser@example.com" has created 101 tournaments

    Scenario: A hundred are listed on the first page
      When the admin is opened
      Then 100 tournaments are listed

    Scenario: The rest are listed on the next page
      When the admin is opened at "/admin/2026?page=2"
      Then 1 tournament is listed

    Scenario: The page is said to be the first of two
      When the admin is opened
      Then the page is said to be "Page 1 of 2"

    Scenario: The first page offers Next and not Previous
      When the admin is opened
      Then the way to turn to the next page is offered
      And the way to turn to the previous page is not offered

    Scenario: The last page offers Previous and not Next
      When the admin is opened at "/admin/2026?page=2"
      Then the way to turn to the previous page is offered
      And the way to turn to the next page is not offered

    Scenario: The ways to turn are marked with arrows
      When the admin is opened at "/admin/2026?page=2"
      Then the way to turn to the previous page reads "<< Previous"

    Scenario: Pressing Next lists the next page
      Given the admin is open
      When the way to turn to the next page is pressed
      Then 1 tournament is listed

    Scenario: The page is in the address
      Given the admin for 2026 is open
      When the way to turn to the next page is pressed
      Then the address is "/admin/2026?page=2"

    Scenario: A page beyond the last is the last
      When the admin is opened at "/admin/2026?page=9"
      Then the page is said to be "Page 2 of 2"

    Scenario: A page that is not a whole number is the first
      When the admin is opened at "/admin/2026?page=0"
      Then the page is said to be "Page 1 of 2"

    Scenario: Choosing a filter goes back to the first page
      Given the admin is opened at "/admin/2026?page=2"
      When "Australia" is chosen as the country
      Then the page is said to be "Page 1 of 2"

  Rule: A list that fits on one page says nothing of pages

    Scenario: A hundred tournaments say nothing of pages
      Given the tournament is to start at "2026-10-10T00:00:00Z"
      And "organiser@example.com" has created 100 tournaments
      When the admin is opened
      Then no page is said
