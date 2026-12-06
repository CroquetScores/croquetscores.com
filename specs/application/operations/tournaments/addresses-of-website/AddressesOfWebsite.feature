@postgres
Feature: The addresses of a website's tournaments

  A sitemap lists each tournament's page (`sitemap.feature`), so the
  application answers where each tournament of the website asked about is
  found, as "2026/ac/spring-open". Only the address a tournament has now is
  answered, and so each tournament once: an address it has moved on from leads
  to the new one for good, and is not a page of its own for a search engine to
  find.

  An archived tournament is not answered, since a reader is not sent to one.
  The addresses are answered in the order of the addresses themselves, and not
  in the order the tournaments were made in, so that the sitemap says the same
  of a website however its tournaments came to be.

  The addresses are for anybody, since tournaments are public, so nobody need
  be signed in to ask, and every scenario here asks with nobody signed in. A
  website there is not is refused as the website refuses it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"

  Rule: A tournament is answered at the address it has now

    Scenario: A tournament's address is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the addresses of the tournaments are asked for
      Then the address "2026/ac/spring-open" is answered

    Scenario: A tournament that has moved is answered at the address it has now
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the addresses of the tournaments are asked for
      Then the address "2026/gc/spring-open" is answered

    Scenario: A tournament that has moved is not answered at the address it left
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the addresses of the tournaments are asked for
      Then the address "2026/ac/spring-open" is not answered

    Scenario: A tournament that has moved is answered once
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the addresses of the tournaments are asked for
      Then 1 address is answered

    Scenario: A website with no tournaments has no addresses
      When the addresses of the tournaments are asked for
      Then no address is answered

  Rule: An archived tournament is not answered

    Scenario: An archived tournament's address is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the addresses of the tournaments are asked for
      Then the address "2026/ac/spring-open" is not answered

    Scenario: A tournament in use beside an archived one is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the addresses of the tournaments are asked for
      Then the address "2026/ac/autumn-open" is answered

  Rule: The addresses are in their own order

    Scenario: The address first in order is answered first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the addresses of the tournaments are asked for
      Then the first address answered is "2026/ac/autumn-open"

    Scenario: The address next in order is answered second
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the addresses of the tournaments are asked for
      Then the second address answered is "2026/ac/spring-open"

    Scenario: An earlier year is answered before a later one
      Given the tournament is to start at "2027-03-06T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament is to start at "2026-10-03T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the addresses of the tournaments are asked for
      Then the first address answered is "2026/ac/spring-open"

  Rule: The addresses are of the website asked about

    Scenario: Another website's tournament is not answered
      Given "organiser@example.com" has created the tournament "Beach Open" on "gateballscores.com"
      When the addresses of the tournaments on "croquetscores.com" are asked for
      Then no address is answered

    Scenario: A website's own tournament is answered
      Given "organiser@example.com" has created the tournament "Beach Open" on "gateballscores.com"
      When the addresses of the tournaments on "gateballscores.com" are asked for
      Then the address "2026/gb/beach-open" is answered

    Scenario: A website there is not is refused
      When the addresses of the tournaments on "example.com" are asked for
      Then it is refused with "Website.Unknown"
