@postgres
Feature: The rules that fit the years to the window are a stylesheet of the site's

  The home page and a year's page have the years there are tournaments in
  as their secondary navigation, as many of the newest as fit on one row as
  tabs and the rest in a drop-down list (`home.feature`). Which fit is
  decided by rules that depend on how many years there are, so they cannot
  be in the site's stylesheet, and they were written into each page. The
  page's policy no longer allows a style written into a page
  (`security_headers.feature`), so the site serves the rules for each number
  of years as a stylesheet of its own, which the page links.

  Its address carries the number of years and a code made from the rules,
  as the site's own files carry one made from what they hold
  (`static_files.feature`). Asked for by its current code it can never come
  to mean other rules, and is kept for a year. Asked for by another code, or
  by none, which a page held in a browser's cache from a deploy ago may do,
  the rules for that number of years are still served, and kept for a
  minute.

  A number of years is a whole number from 1 to 100. A page with no years
  links no rules, and no site has a hundred years of tournaments, so
  anything else is an address that is not there, and a program asking for
  a great many years gets nothing to build.

  No browser is needed: these scenarios send plain requests. Whether the
  rules fit the years is what `home.feature` asks, in a browser.

  Background:
    Given a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A page with years links the rules that fit them

    Scenario: The home page links the rules for its years
      When a reader asks for the page at "/"
      Then it links the rules that fit 1 year

    Scenario: A year's page links the rules for its years
      When a reader asks for the page at "/2026"
      Then it links the rules that fit 1 year

    Scenario: A page with no years links no rules
      When a reader asks for the page at "/help"
      Then it links no rules that fit years

  Rule: The rules a page links are a stylesheet kept as long as anyone likes

    Scenario: The rules are served as a stylesheet
      Given a reader has asked for the page at "/"
      When the rules it links are asked for
      Then the file is served as a stylesheet

    Scenario: The rules fit the years to the window
      Given a reader has asked for the page at "/"
      When the rules it links are asked for
      Then the file has a rule for the window's width

    Scenario: The rules are kept for a year
      Given a reader has asked for the page at "/"
      When the rules it links are asked for
      Then the file is kept for a year and never changes

  Rule: Rules asked for by another code, or none, are served and not promised to stay

    Scenario: Rules with another code are served
      When "/years-fitted/3.00000000.css" is asked for
      Then the file is served as a stylesheet

    Scenario: Rules with another code are kept for a minute
      When "/years-fitted/3.00000000.css" is asked for
      Then the file is kept for a minute

    Scenario: Rules with no code are served
      When "/years-fitted/3.css" is asked for
      Then the file is served as a stylesheet

    Scenario: Rules with no code are kept for a minute
      When "/years-fitted/3.css" is asked for
      Then the file is kept for a minute

  Rule: Anything but a number of years from 1 to 100 is not there

    Scenario Outline: <asked> is not there
      When "<asked>" is asked for
      Then the answer is that there is nothing there

      Examples:
        | asked                          |
        | /years-fitted/0.css            |
        | /years-fitted/101.css          |
        | /years-fitted/three.css        |
        | /years-fitted/03.css           |
        | /years-fitted/3.1a2b3c4d.txt   |
        | /years-fitted/3                |
