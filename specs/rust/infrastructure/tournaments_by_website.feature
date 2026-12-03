@postgres
Feature: The tournaments of every website, asked across the sites

  The administrator reads the tournaments played in countries the world
  rankings do not list (`tournaments_in_unlisted_countries.feature`), whichever
  website they are on, so the read model can list them all, each with its
  sport, the soonest first and those starting on the same day by name. An
  archived tournament is not listed, since it is not one a reader is sent to.
  Only this question is asked of it here so far: the home page's come with its
  own.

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
