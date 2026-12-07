@postgres
Feature: The names of a website's tournaments

  The form that creates a tournament suggests a name from those the website's
  tournaments already have (`new.feature`), so that a tournament held again is
  called what it was called before. The application answers what the
  tournaments of the website asked about are called, each name once, however
  many tournaments have it, and in the order of the names, so that the
  suggestions read as a list rather than in the order the tournaments were
  made in.

  An archived tournament's name is not answered, since no list of a website's
  tournaments has one. A tournament that has been renamed is answered by the
  name it has now, which is the one a reader sees.

  The names are those of the website's public pages, so they name no account,
  and every scenario here asks with nobody signed in. A website there is not is
  refused as the website refuses it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"

  Rule: A tournament is answered by the name it has now

    Scenario: A tournament's name is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the names of the tournaments are asked for
      Then the name "Spring Open" is answered

    Scenario: A renamed tournament is answered by its new name
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has renamed the tournament "Spring Open" to "Easter Open"
      When the names of the tournaments are asked for
      Then the name "Easter Open" is answered

    Scenario: A renamed tournament is not answered by the name it had
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has renamed the tournament "Spring Open" to "Easter Open"
      When the names of the tournaments are asked for
      Then the name "Spring Open" is not answered

    Scenario: A website with no tournaments has no names
      When the names of the tournaments are asked for
      Then no name is answered

  Rule: An archived tournament is not answered

    Scenario: An archived tournament's name is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the names of the tournaments are asked for
      Then the name "Spring Open" is not answered

    Scenario: A tournament in use beside an archived one is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the names of the tournaments are asked for
      Then the name "Autumn Open" is answered

  Rule: Each name is answered once

    Scenario: A name two tournaments have is answered once
      Given the tournament is to start at "2025-10-03T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2026-10-03T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of the tournaments are asked for
      Then 1 name is answered

  Rule: The names are in their own order

    Scenario: The name first in order is answered first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the names of the tournaments are asked for
      Then the first name answered is "Autumn Open"

    Scenario: The name next in order is answered second
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the names of the tournaments are asked for
      Then the second name answered is "Spring Open"

  Rule: The names are of the website asked about

    Scenario: Another website's tournament is not answered
      Given "organiser@example.com" has created the tournament "Beach Open" on "gateballscores.com"
      When the names of the tournaments on "croquetscores.com" are asked for
      Then no name is answered

    Scenario: A website's own tournament is answered
      Given "organiser@example.com" has created the tournament "Beach Open" on "gateballscores.com"
      When the names of the tournaments on "gateballscores.com" are asked for
      Then the name "Beach Open" is answered

    Scenario: A website there is not is refused
      When the names of the tournaments on "example.com" are asked for
      Then it is refused with "Website.Unknown"
