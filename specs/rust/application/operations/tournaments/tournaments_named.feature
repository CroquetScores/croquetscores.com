@postgres
Feature: What tournaments are called

  The list of a reader's keys says which tournament a key is limited to
  (`what_a_key_may_do_in_tournament.feature`), and a key holds only the
  tournament's id, so the list asks what the tournaments its keys name are
  called. Each is answered with its name and the year it starts in, which tells
  tournaments of one name apart, in the order they were asked about.

  It is for anybody, since tournaments and their names are public. A
  tournament there is not, or an id that is none, is left out of the answer and
  not refused: a key may name a tournament that has since gone, and the list of
  keys is still to be drawn. An archived tournament is still named, since a key
  limited to it still is. A tournament asked about more than once, as one named
  by several keys is, is answered once.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: A tournament is answered with its name and the year it starts in

    Scenario: A tournament is answered by its name
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is asked about
      When the names are asked for
      Then the first tournament named is called "Spring Open"

    Scenario: A tournament is answered with the year it starts in
      Given the tournament is to start at "2027-03-10T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is asked about
      When the names are asked for
      Then the first tournament named starts in 2027

    Scenario: An archived tournament is named
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament has been archived
      And the tournament "Spring Open" is asked about
      When the names are asked for
      Then the first tournament named is called "Spring Open"

  Rule: The tournaments are answered in the order they were asked about

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"

    Scenario: The first tournament asked about is named first
      Given the tournament "Spring Open" is asked about
      And the tournament "Autumn Open" is asked about
      When the names are asked for
      Then the first tournament named is called "Spring Open"

    Scenario: The second tournament asked about is named second
      Given the tournament "Spring Open" is asked about
      And the tournament "Autumn Open" is asked about
      When the names are asked for
      Then the second tournament named is called "Autumn Open"

  Rule: A tournament asked about more than once is answered once

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is asked about
      And the tournament "Spring Open" is asked about

    Scenario: A tournament asked about twice is named once
      When the names are asked for
      Then 1 tournament is named

    Scenario: A tournament asked about twice is named by its name
      When the names are asked for
      Then the first tournament named is called "Spring Open"

  Rule: What is not a tournament is left out

    Scenario: A tournament there is not is left out
      Given a tournament there is not is asked about
      When the names are asked for
      Then no tournaments are named

    Scenario: Something that is not an id is left out
      Given the id "not-an-id" is asked about
      When the names are asked for
      Then no tournaments are named

    Scenario: Something that is not an id leaves the others named
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the id "not-an-id" is asked about
      And the tournament "Spring Open" is asked about
      When the names are asked for
      Then the first tournament named is called "Spring Open"

    Scenario: A tournament there is not leaves the others named
      Given "organiser@example.com" has created the tournament "Spring Open"
      And a tournament there is not is asked about
      And the tournament "Spring Open" is asked about
      When the names are asked for
      Then the first tournament named is called "Spring Open"
