@postgres
Feature: The years of an account's tournaments

  The admin lists the tournaments of the account the reader is signed in to a
  year at a time, and offers the years there are any in, newest first, each
  once. The years are of the account the reader is signed in to, and never of
  one the reader chose, so nobody can learn which years another account has
  tournaments in.

  An account's year is one it manages or scores a tournament starting in on
  the website being read. A tournament's year is the year it starts, so one
  over the new year is in the year it started. An archived tournament counts
  as any other does, since the admin lists archived tournaments too, after
  the rest.

  An account that administers the site is answered every year any tournament
  on the website starts in, since an administrator may do to every tournament
  what its managers may. One that is a world ranking officer is answered the
  years of the tournaments it manages or scores, and of every tournament of a
  sport whose rankings it looks after besides, since it looks after the world
  ranking names of their players. A forgotten account holds no role, so it is
  answered as any other account is.

  The account is named by its id, as the session holds it. One written as no
  account's id is refused as the id refuses it, and one there is not is
  answered as an account with no tournaments. A website there is not is
  refused as the website refuses it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "someone@example.com" has an account, confirmed, called "Sam Someone"
    And the tournament is to start at "2024-10-03T00:00:00Z"

  Rule: The years are those the account manages or scores a tournament in

    Scenario: The year of a tournament the account created is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then the year 2024 is answered

    Scenario: The year of a tournament the account was made a manager of is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "someone@example.com" a manager of "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: The year of a tournament the account scores is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "someone@example.com" a scorer of "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: The year of a tournament the account has no part in is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then no year is answered

    Scenario: The year of a tournament the account was taken off the scorers of is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "someone@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has taken "someone@example.com" off the scorers of "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then no year is answered

    Scenario: The year of an archived tournament is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then the year 2024 is answered

    Scenario: A tournament over the new year is answered in the year it starts
      Given the tournament is to start at "2025-12-30T00:00:00Z"
      And the tournament is to finish at "2026-01-02T00:00:00Z"
      And "organiser@example.com" has created the tournament "New Year Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then the year 2025 is answered

    Scenario: A tournament over the new year is not answered in the year it finishes
      Given the tournament is to start at "2025-12-30T00:00:00Z"
      And the tournament is to finish at "2026-01-02T00:00:00Z"
      And "organiser@example.com" has created the tournament "New Year Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then the year 2026 is not answered

  Rule: The years are newest first, each once

    Scenario: The years are newest first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2027-03-06T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament is to start at "2025-10-03T00:00:00Z"
      And "organiser@example.com" has created the tournament "Summer Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then the first year answered is 2027
      And the second year answered is 2025
      And the third year answered is 2024

    Scenario: A year is answered once however many tournaments the account has in it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then 1 year is answered

    Scenario: A year is answered once where the account both manages and scores in it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "someone@example.com" has created the tournament "Autumn Open"
      And "someone@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then 1 year is answered

  Rule: The years are of the website being read

    # A tournament created on another website starts on the day that step
    # gives it, in 2026, whatever the scenario said the next is to start at.

    Scenario: A year of the account's tournaments on another website alone is not answered
      Given "organiser@example.com" has created the tournament "Spring Open" on "gateballscores.com"
      When the years of the tournaments of the account for "organiser@example.com" are asked for
      Then no year is answered

    Scenario: The years of the account's tournaments on the website being read are answered
      Given "organiser@example.com" has created the tournament "Spring Open" on "gateballscores.com"
      When the years of the tournaments of the account for "organiser@example.com" on "gateballscores.com" are asked for
      Then the year 2026 is answered

    Scenario: A website there is not is refused
      When the years of the tournaments of the account for "organiser@example.com" on "example.com" are asked for
      Then it is refused with "Website.Unknown"

  Rule: An administrator is answered every year there is a tournament in

    Scenario: An administrator is answered the year of a tournament it has no part in
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: An administrator is answered the year of an archived tournament
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: An administrator is not answered the year of a tournament on another website
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open" on "gateballscores.com"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then no year is answered

    Scenario: An account whose role was taken away is answered only its own years
      Given "someone@example.com" has been given the role "Administrator"
      And "someone@example.com" has had the role "Administrator" taken away
      And "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then no year is answered

    Scenario: A forgotten administrator is answered only its own years
      Given "someone@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the years of the tournaments of the account taken hold of are asked for
      Then no year is answered

  Rule: A world ranking officer is answered the years of the sports it looks after

    Scenario: A world ranking officer is answered the year of a tournament of its sport
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the tournament is to be for the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: A world ranking officer is not answered the year of a tournament of another sport
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then no year is answered

    Scenario: A world ranking officer is answered the year of a tournament of another sport it scores
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has made "someone@example.com" a scorer of "Spring Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then the year 2024 is answered

    Scenario: A world ranking officer of both sports is answered the years of each
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      And "someone@example.com" has been given the role "GC World Ranking Officer"
      And the tournament is to be for the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2025-10-03T00:00:00Z"
      And the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament is to start at "2027-03-06T00:00:00Z"
      And the tournament is to be for the sport "a6w"
      And "organiser@example.com" has created the tournament "Summer Open"
      When the years of the tournaments of the account for "someone@example.com" are asked for
      Then 2 years are answered

  Rule: The account is named by its id

    Scenario: An account written as no account's id is refused
      When the years of the tournaments of the account written as "not-an-id" are asked for
      Then it is refused with "Id.WrongKind"

    Scenario: An account there is not is answered no year
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the years of the tournaments of an account there is not are asked for
      Then no year is answered

    Scenario: Something that is not text is refused
      When the years of the tournaments of an account are asked for by something that is not text
      Then it is refused with "TournamentYearsOfAccount.NotText"
