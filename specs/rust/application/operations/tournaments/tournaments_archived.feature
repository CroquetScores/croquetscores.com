@postgres
Feature: The archived tournaments, for an app

  An app that keeps a year's tournaments would go on holding one that was
  archived, so it asks the API which have been archived (`archived.feature`
  under `specs/web/api/v1`), and the application answers it: the tournaments
  of the website asked about that are archived, each by its id with when it
  was archived, a page at a time. It is answered in the terms of a year's
  tournaments for an app (`tournaments_for_apps.feature`), so that an app reads
  both the same way.

  A tournament that is restored is not archived any more, and is not
  answered, and one archived again is answered as archived when it was
  archived last. The first archived is answered first.

  An app that reads the list again asks only for those archived since the
  last time, and is answered those archived after that moment, not at it. The
  moment it last read was answered as when the list last changed, so a
  tournament archived at that moment is one it was already told of.

  An answer is a page, with how many there are in all, the page it is, how
  many a page holds, and the page after it where there is one. A website can
  have many tournaments archived and anybody may ask, so the page is cut by
  the read model rather than from all of them. A page holds no more than 100,
  and a size asked for over it is answered as 100 and not refused, as a
  year's is.

  When the list last changed is when the latest of all of them was archived,
  on every page, so that every page of a list says the same of whether the
  list has changed. Where none are answered, nothing is said of when the list
  last changed.

  The TypeScript site refuses a website that is not text as
  `TournamentsArchived.NotText`; here it is text by its type, so there is
  nothing of that to refuse. Anything else that cannot be asked is refused by
  its own code rather than asked of the read model.

  The archived tournaments are for anybody, so nobody need be signed in to
  ask, and every scenario here asks with nobody signed in. Where a scenario
  says nothing of the page, the first is asked for, of 100.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-02-01T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And the sport "ac"
    And the tournament is to be played in the country "nz"
    And the tournament is to start at "2026-10-10T00:00:00Z"

  Rule: A tournament archived is answered

    Scenario: A tournament archived is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the archived tournaments are asked for
      Then "Spring Open" is answered as archived

    Scenario: A tournament not archived is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the archived tournaments are asked for
      Then "Spring Open" is not answered as archived

    Scenario: A tournament restored is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the archived tournaments are asked for
      Then "Spring Open" is not answered as archived

    Scenario: A tournament on another website is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the archived tournaments on "gateballscores.com" are asked for
      Then "Spring Open" is not answered as archived

    Scenario: The first archived is first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-03-01T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the archived tournaments are asked for
      Then the first archived tournament answered is "Autumn Open"
      And the second archived tournament answered is "Spring Open"

  Rule: A tournament is answered with when it was archived

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"

    Scenario: A tournament is answered as archived when it was archived
      Given the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the archived tournaments are asked for
      Then "Spring Open" is answered as archived at "2026-03-02T10:00:00Z"

    Scenario: A tournament archived again is answered as archived when it was archived last
      Given the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      And the moment "2026-03-03T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the archived tournaments are asked for
      Then "Spring Open" is answered as archived at "2026-03-03T10:00:00Z"

  Rule: Only those archived since a moment are answered, where one is given

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"

    Scenario: A tournament archived after the moment is answered
      Given only the tournaments archived since "2026-03-02T09:59:59Z" are to be asked for
      When the archived tournaments are asked for
      Then "Spring Open" is answered as archived

    Scenario: A tournament archived at the moment is not answered
      Given only the tournaments archived since "2026-03-02T10:00:00Z" are to be asked for
      When the archived tournaments are asked for
      Then "Spring Open" is not answered as archived

    Scenario: A tournament archived before the moment is not answered
      Given only the tournaments archived since "2026-03-02T10:00:01Z" are to be asked for
      When the archived tournaments are asked for
      Then "Spring Open" is not answered as archived

    Scenario: Those not archived since are not counted
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-03-04T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And only the tournaments archived since "2026-03-03T00:00:00Z" are to be asked for
      When the archived tournaments are asked for
      Then the total answered is 1

  Rule: The tournaments are answered a page at a time

    Background:
      Given "organiser@example.com" has created 3 tournaments
      And the moment "2026-03-01T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Tournament 1"
      And the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Tournament 2"
      And the moment "2026-03-03T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Tournament 3"
      And pages of 2 archived tournaments are to be asked for

    Scenario: The first page holds as many as a page holds
      When the archived tournaments are asked for
      Then 2 archived tournaments are answered

    Scenario: The last page holds those left
      When page 2 of the archived tournaments is asked for
      Then 1 archived tournament is answered

    Scenario: A page follows on from the one before
      When page 2 of the archived tournaments is asked for
      Then the first archived tournament answered is "Tournament 3"

    Scenario: A page past the last holds none
      When page 3 of the archived tournaments is asked for
      Then 0 archived tournaments are answered

    Scenario: How many there are in all is answered on every page
      When page 2 of the archived tournaments is asked for
      Then the total answered is 3

    Scenario: How many there are in all is answered on a page past the last
      When page 3 of the archived tournaments is asked for
      Then the total answered is 3

    Scenario: The page asked for is answered
      When page 2 of the archived tournaments is asked for
      Then the page answered is 2

    Scenario: How many a page holds is answered
      When the archived tournaments are asked for
      Then the page size answered is 2

    Scenario: The page after one that is not the last is answered
      When the archived tournaments are asked for
      Then the next page answered is 2

    Scenario: No page is answered after the last
      When page 2 of the archived tournaments is asked for
      Then no next page is answered

  Rule: A page holds no more than 100

    Scenario: A page asked for of more than 100 is answered as a page of 100
      Given pages of 500 archived tournaments are to be asked for
      When the archived tournaments are asked for
      Then the page size answered is 100

  Rule: When the list last changed is when the latest of all of them was archived, on every page

    Scenario: The latest archived on another page is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the moment "2026-03-01T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And pages of 1 archived tournament are to be asked for
      When the archived tournaments are asked for
      Then the first archived tournament answered is "Autumn Open"
      And the list is answered as last changed at "2026-03-02T10:00:00Z"

    Scenario: The latest archived is answered on a page past the last
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the moment "2026-03-02T10:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When page 2 of the archived tournaments is asked for
      Then the list is answered as last changed at "2026-03-02T10:00:00Z"

    Scenario: Nothing is said of when a list of none last changed
      When the archived tournaments are asked for
      Then the list is answered as never changed

  Rule: What cannot be asked is refused

    A page and its size are counted from 1.

    Scenario: A page before the first is refused
      When page 0 of the archived tournaments is asked for
      Then it is refused with "TournamentsArchived.PageOutOfRange"

    Scenario: A page that is not whole is refused
      When page 1.5 of the archived tournaments is asked for
      Then it is refused with "TournamentsArchived.PageNotWhole"

    Scenario: A page of none is refused
      Given pages of 0 archived tournaments are to be asked for
      When the archived tournaments are asked for
      Then it is refused with "TournamentsArchived.PageSizeOutOfRange"

    Scenario: A page size that is not whole is refused
      Given pages of 2.5 archived tournaments are to be asked for
      When the archived tournaments are asked for
      Then it is refused with "TournamentsArchived.PageSizeNotWhole"
