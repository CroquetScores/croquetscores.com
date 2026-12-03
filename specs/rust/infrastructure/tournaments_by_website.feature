@postgres
Feature: The tournaments of every website, asked across the sites

  The administrator reads the tournaments played in countries the world
  rankings do not list (`tournaments_in_unlisted_countries.feature`), whichever
  website they are on, so the read model can list them all, each with its
  sport, the soonest first and those starting on the same day by name. An
  archived tournament is not listed, since it is not one a reader is sent to.

  The page of a year lists the tournaments starting in it, the soonest first
  and those starting on the same day by name (`tournaments_in_year.feature`),
  so the read model answers a website's tournaments starting from one day to
  another, both ends with them, narrowed to a country, a region of it and a
  sport where the reader chose one (`tournament_filter.feature`). An archived
  tournament is not found until it is restored.

  The home page offers the years a website has tournaments in, newest first,
  and a sport's page offers those it has tournaments of the sport in
  (`tournament_years.feature`), so the read model answers them too: the year a
  tournament starts in, each once, none of an archived tournament alone. Only
  these questions are asked of it here so far: the home page's others come
  with their own.

  The tournaments are held once for every list of them
  (`tournaments.feature`), and are put together when asked.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", is played in the region "vic" of the country "au".

  Background:
    Given the tournaments read model

  Rule: Every website's tournaments can be listed with their sport

    Scenario: A tournament is listed
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments of every website are looked for
      Then "Spring Open" is found

    Scenario: A tournament of another website is listed
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments of every website are looked for
      Then "Spring Open" is found

    Scenario: A tournament is listed with its sport
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments of every website are looked for
      Then "Spring Open" is found for the sport "gc"

    Scenario: An archived tournament is not listed
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the tournaments of every website are looked for
      Then "Spring Open" is not found

    Scenario: A tournament restored is listed again
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the tournaments of every website are looked for
      Then "Spring Open" is found

    Scenario: Nothing is listed where there are no tournaments
      When the tournaments of every website are looked for
      Then nothing is found

  Rule: The soonest is listed first, and those starting on the same day by name

    Scenario: The tournament that starts first is listed first
      Given a tournament "Autumn Open" to start on "2026-11-14"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments of every website are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

    Scenario: Tournaments starting on the same day are listed by name
      Given a tournament "Spring Plate" to start on "2026-10-10"
      And "Spring Plate" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments of every website are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Spring Plate"

  Rule: A tournament is found as starting on the day it starts

    Scenario: A tournament starting between the days is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting on the first day is found
      Given a tournament "Spring Open" to start on "2026-10-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting on the last day is found
      Given a tournament "Spring Open" to start on "2026-12-01"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting before the first day is not found
      Given a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament starting after the last day is not found
      Given a tournament "Spring Open" to start on "2026-12-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament moved into the days is found
      Given a tournament "Spring Open" to start on "2027-03-06"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2026-10-10"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament moved out of the days is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2027-03-06"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

  Rule: The tournament starting soonest comes first

    Scenario: The tournament starting soonest is first
      Given a tournament "Autumn Open" to start on "2026-11-07"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

    Scenario: Tournaments starting on the same day are found by name
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-10-10"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then the first tournament found is "Autumn Open"
      And the second tournament found is "Spring Open"

  Rule: A tournament is found starting on its own website

    Scenario: A tournament starting on its own website is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting on "gateballscores.com" from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting on another website is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting on "croquetscores.com" from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

  Rule: An archived tournament is not found as starting until it is restored

    Scenario: An archived tournament is not found as starting
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament restored is found as starting
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

  Rule: What is asked for is narrowed by the filter

    Scenario: A tournament in the country filtered by is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "can"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the country "nz"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament in another country is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "au"
      And "Spring Open" to be played in the region "vic"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the country "nz"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament in the region filtered by is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "can"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the country "nz"
      And a filter of the region "can"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament in another region of the country is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "auc"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the country "nz"
      And a filter of the region "can"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament in a region of the same code in another country is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "at"
      And "Spring Open" to be played in the region "sal"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the country "ar"
      And a filter of the region "sal"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament for the sport filtered by is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the sport "gc"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament for another sport is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be for the sport "ac"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a filter of the sport "gc"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament moved to another country is found in it
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "can"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" to be played in the country "au"
      And "Spring Open" to be played in the region "vic"
      And "Spring Open" is updated to be as it is to be
      And a filter of the country "au"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

  Rule: What is found of a tournament starting is what it is now

    Scenario: The tournament's start is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to finish on "2026-10-12"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found as starting on "2026-10-10"

    Scenario: The tournament's finish is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to finish on "2026-10-12"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found as finishing on "2026-10-12"

    Scenario: The tournament's country is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "can"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found as played in the country "nz"

    Scenario: The tournament's address is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be for the sport "ac"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found at the address "2026/ac/spring-open"

    Scenario: A tournament renamed is found under its new name
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Autumn Open" is found

    Scenario: A tournament renamed is not found under its old name
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament moved to another year is found at its new address
      Given a tournament "Spring Open" to start on "2027-01-09"
      And "Spring Open" to be for the sport "ac"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2026-11-07"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found at the address "2026/ac/spring-open"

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
