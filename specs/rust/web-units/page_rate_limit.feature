@postgres
Feature: A program that asks for pages faster than a reader could is slowed

  Every public page is drawn from the database, and a program that opens them
  faster than a reader ever would holds every connection the site has, so that
  the readers who come in the meantime are told the site is busy
  (`database_unavailable.feature`). Slowing it keeps the site for them.

  Pages are counted by the address they are asked from, in the memory of the
  running site, as the API's allowance for a caller with no key is
  (`rate_limit.feature`). A second copy of the site would count for itself.

  A reader signed in is not counted: they are somebody the site knows, and an
  address shared by a club or a school is not made to stand for all of them.
  The files a page is made of, its styles, scripts and images, are not counted
  either, since one page asks for several of them at once.

  Rule: A page is asked for no more often than the site is told to allow

    The allowance is a number of pages a minute for each address, set by
    `PAGE_REQUESTS_A_MINUTE` and usually 120: two a second, which is quicker
    than anybody reads and slower than a program that is scanning.

    Background:
      Given the application is built with the site's own events and read models

    Scenario: Pages asked for within the allowance are answered
      Given the site allows 3 page requests a minute
      When a page is asked for 3 times from one address
      Then every one is answered

    Scenario: A page asked for beyond the allowance is refused
      Given the site allows 3 page requests a minute
      When a page is asked for 4 times from one address
      Then the fourth is refused as asking too often

    Scenario: The refusal says how long to wait
      Given the site allows 3 page requests a minute
      When a page is asked for 4 times from one address
      Then the refusal says how long to wait before asking again

    Scenario: Another address is counted on its own
      Given the site allows 3 page requests a minute
      And a page was asked for 4 times from one address
      When a page is asked for from another address
      Then it is answered

    Scenario: The count starts again when the minute is over
      Given the site allows 3 page requests a minute
      And a page was asked for 4 times from one address
      When a minute has passed
      And a page is asked for from the same address
      Then it is answered

  Rule: What is not a page is not counted

    Background:
      Given the application is built with the site's own events and read models

    Scenario: The files a page is made of are not counted
      Given the site allows 3 page requests a minute
      When a style sheet is asked for 4 times from one address
      Then every one is answered

    Scenario: A reader who is signed in is not counted
      Given the site allows 3 page requests a minute
      And the reader is signed in
      When a page is asked for 4 times from one address
      Then every one is answered

  Rule: A refused request does not reach the database

    Background:
      Given the application is built with the site's own events and read models

    Scenario: A page that is refused does not take a connection
      Given the site allows 3 page requests a minute
      And a page was asked for 3 times from one address
      When a page is asked for from the same address
      Then no connection is taken for it

  Rule: The allowance is a setting that is read with care

    Scenario: A site not told the allowance allows 120 a minute
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then page requests are allowed 120 a minute

    Scenario Outline: A whole number above nought is the only allowance accepted
      Given the administrator's email address is "administrator@example.com"
      And page requests are allowed "<allowance>" a minute in the environment
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "PAGE_REQUESTS_A_MINUTE"

      Examples:
        | allowance |
        | often     |
        | 0         |
        | -3        |
        | 2.5       |
