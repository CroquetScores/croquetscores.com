@postgres
Feature: The tournaments that every read model of tournaments is built on

  The lists of tournaments (`tournaments_by_website.feature`) once each kept
  their own copy of what a tournament is, which meant every change to a
  tournament was written once for each of them, and a fault in one copy left
  two lists disagreeing about the same tournament.

  A tournament is held once, with the facts that are true of it whoever asks:
  its name, its days, its address, the website it was created on, its country,
  its region, its sport, whether it is national or international, whether it
  is archived, and when it last changed. What only one list needs stays in that
  list, which joins to these when it is asked. Only the tournaments are held
  so far: the competitions the TypeScript site holds beside them come with the
  operations that add them.

  The projection is safe to run twice, as rebuilding the read models does.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", is played in the region "vic" of the country "au".

  Background:
    Given the tournaments read model

  Rule: A tournament is held once, as it was created

    Scenario: A tournament created is held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then 1 tournament is found
      And "Spring Open" is found

    Scenario: Its days are held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to finish on "2026-10-05"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as starting on "2026-10-03"
      And "Spring Open" is held as finishing on "2026-10-05"

    Scenario: Where it is found is held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held at the address "2026/ac/spring-open"

    Scenario: Where it is played is held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" to be played in the region "can"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as played in the country "nz"
      And "Spring Open" is held as played in the region "can"

    Scenario: A tournament played in no region is held as played in none
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be played in no region
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as played in no region

    Scenario: Its sport is held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as for the sport "gc"

    Scenario: The website it was created on is held
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as on the website "gateballscores.com"

    Scenario: A tournament that is national is held as national
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be national
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as national
      And "Spring Open" is not held as international

    Scenario: A tournament that is international is held as international
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be international
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then "Spring Open" is held as international
      And "Spring Open" is not held as national

  Rule: What is held of a tournament is what it is now

    Scenario: A tournament renamed is held under its new name
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open"
      When the tournaments are read back
      Then "Autumn Open" is found
      And "Spring Open" is not found

    Scenario: A tournament moved to other days is held on them
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2026-11-14"
      When the tournaments are read back
      Then "Spring Open" is held as starting on "2026-11-14"

    Scenario: A tournament moved to another sport is held for it
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is updated to be as it is to be
      When the tournaments are read back
      Then "Spring Open" is held as for the sport "gc"

    Scenario: A tournament updated keeps the website it was created on
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2026-11-14"
      When the tournaments are read back
      Then "Spring Open" is held as on the website "gateballscores.com"

    Scenario: A tournament updated to be national is held as national
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to be national
      When the tournaments are read back
      Then "Spring Open" is held as national

    Scenario: A tournament updated to be international is held as international
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to be international
      When the tournaments are read back
      Then "Spring Open" is held as international

  Rule: An archived tournament is held as archived until it is restored

    Scenario: A tournament is not archived when it is created
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then the tournament "Spring Open" is held as not archived

    Scenario: A tournament archived is held as archived
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the tournaments are read back
      Then the tournament "Spring Open" is held as archived

    Scenario: A tournament restored is held as not archived
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the tournaments are read back
      Then the tournament "Spring Open" is held as not archived

  Rule: An archived tournament is held with the moment it was archived

    The moment is what the API says of an archived tournament
    (`archived.feature`). A tournament restored has none, so that one archived
    again says when it was archived last.

    Scenario: A tournament archived is held with the moment it was archived
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the tournaments are read back
      Then the tournament "Spring Open" is held as archived at "2026-09-26T10:00:00Z"

    Scenario: A tournament not archived is held with no moment
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then the tournament "Spring Open" is held as archived at no moment

    Scenario: A tournament restored is held with no moment
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the tournaments are read back
      Then the tournament "Spring Open" is held as archived at no moment

  Rule: When a tournament last changed is when the newest event of it happened

    A row says when it last changed, which is when the last event that changed
    it happened, and never when the row was written, so that making the read
    model again from the events gives the same moments. The API asks them
    (`tournament.feature`) and so asks the events nothing. An event that says
    it happened after it was written, as those imported from the old sites did,
    is held at the moment it was written.

    Scenario: A tournament created is held as last changed when it was created
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments are read back
      Then the tournament "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A tournament changed is held as last changed when it was changed
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments are read back
      Then the tournament "Autumn Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A change that happened before the last one does not move it back
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open" at "2026-09-24T10:00:00Z"
      When the tournaments are read back
      Then the tournament "Autumn Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A change that is said to happen in the future is held as last changed no later than now
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open" at "2999-01-01T00:00:00Z"
      When the tournaments are read back
      Then the tournament "Autumn Open" is held as last changed no later than now

  Rule: Projecting the same events again changes nothing

    Scenario: A tournament's creation projected twice is one tournament
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      When its events are projected again
      And the tournaments are read back
      Then 1 tournament is found

    Scenario: A tournament's archiving projected twice is still archived
      Given a tournament "Spring Open" to start on "2026-10-03"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When its events are projected again
      And the tournaments are read back
      Then the tournament "Spring Open" is held as archived
