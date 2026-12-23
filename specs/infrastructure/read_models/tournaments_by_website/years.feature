@postgres
Feature: A website's years are those it has tournaments in

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `listing.feature`, beside it.

  Background:
    Given the tournaments by website read model

  Rule: A website's years are those it has tournaments in, newest first

    Scenario: The year a tournament starts in is one of the website's years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" are looked for
      Then the first year is 2024

    Scenario: The years are newest first
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2027-03-06"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" are looked for
      Then the first year is 2027
      And the second year is 2024

    Scenario: A year is found once however many tournaments are in it
      Given a tournament "Spring Open" to start on "2026-03-07"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-10-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" are looked for
      Then 1 year is found

    Scenario: A tournament over the new year is in the year it starts
      Given a tournament "New Year Open" to start on "2025-12-30"
      And "New Year Open" to finish on "2026-01-02"
      And "New Year Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" are looked for
      Then the first year is 2025

    Scenario: The year of an archived tournament alone is not one of its years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the years of "croquetscores.com" are looked for
      Then no year is found

    Scenario: The year of a tournament restored is one of its years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the years of "croquetscores.com" are looked for
      Then the first year is 2024

    Scenario: The year a tournament has moved away from is not one of its years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2025-10-03"
      When the years of "croquetscores.com" are looked for
      Then 1 year is found
      And the first year is 2025

    Scenario: The years of another website's tournaments are not among them
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" are looked for
      Then no year is found

    Scenario: A website with no tournaments has no years
      When the years of "croquetscores.com" are looked for
      Then no year is found

  Rule: A website's years can be those it has tournaments of one sport in

    Scenario: The year of a tournament of the sport is one of the sport's years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" for the sport "gc" are looked for
      Then the first year is 2024

    Scenario: The year of another sport's tournament alone is not one of the sport's years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" to be for the sport "ac"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" for the sport "gc" are looked for
      Then no year is found

    Scenario: A year is found once however many of the sport's tournaments are in it
      Given a tournament "Spring Open" to start on "2026-03-07"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-10-03"
      And "Autumn Open" to be for the sport "gc"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the years of "croquetscores.com" for the sport "gc" are looked for
      Then 1 year is found

    Scenario: The year of an archived tournament of the sport alone is not one of its years
      Given a tournament "Spring Open" to start on "2024-10-03"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the years of "croquetscores.com" for the sport "gc" are looked for
      Then no year is found
