@postgres
Feature: The tournaments that changed year, for an app

  An app keeps a year's tournaments as it was told them (`tournaments_for_apps`),
  and an organiser can move a tournament to another year. The app would go on
  holding one that has left the year, and would never ask for one that has
  come into a year it already read, so it asks the API which tournaments have
  changed their year (`changedYear.feature` of the TypeScript site, under
  `specs/web/api/v1`), and the application answers it in the same terms as a
  year's tournaments: a page at a time, with how many there are in all and
  when the list last changed.

  Each is answered by its id, with the year it was in before it came into the
  year it is in now, that year, and when it came into it. A tournament moved
  twice answers the year it was in just before the last move, and one moved
  and moved back answers the year it was moved back from, since an app that
  read that year still holds it. A tournament moved within its year has not
  changed it, and one that is archived is not answered, as it is in no year's
  list. The read model keeps the years
  (`tournament_read_models_changed_at.feature` says how), and these scenarios
  are about what is answered of them.

  An app that reads the list again asks only for those that changed year since
  the last time, and is answered those that came into their year after that
  moment, not at it, as with a year's tournaments. They are answered the first
  to come into its year first, so that a list cut into pages cuts it in the
  same place each time. The page is cut from all of them rather than asked of
  the read model, since only a tournament that has been moved to another year
  is one, which is few beside the tournaments there are. A page holds no more
  than 100, and a size asked for over it is answered as 100 and not refused.

  When the list last changed is when the latest of all of them came into its
  year, on every page. Where there are none, nothing is said of it.

  The TypeScript site refuses a website that is not text as
  `TournamentsChangedYear.NotText`; here it is text by its type, so there is
  nothing of that to refuse. A page or a size that cannot be asked is refused
  by its own code rather than asked of the read model.

  The tournaments that changed year are for anybody, so nobody need be signed
  in to ask, and every scenario here asks with nobody signed in. Where a
  scenario says nothing of the page, the first is asked for, of 100.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the sport "ac"
    And the tournament is to be played in the country "nz"
    And the tournament is to start at "2026-10-10T00:00:00Z"
    And the tournament is to finish at "2026-10-12T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A tournament moved to another year is answered

    Scenario: A tournament moved to the next year is answered
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having changed year

    Scenario: A tournament moved to the year before is answered
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2025-10-10T00:00:00Z" and finish at "2025-10-12T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having changed year

    Scenario: A tournament that has not been moved is not answered
      When the tournaments that changed year are asked for
      Then "Spring Open" is not answered as having changed year

    Scenario: A tournament moved within its year is not answered
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2026-11-01T00:00:00Z" and finish at "2026-11-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is not answered as having changed year

    Scenario: An archived tournament is not answered
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the tournaments that changed year are asked for
      Then "Spring Open" is not answered as having changed year

    Scenario: A tournament on another website is not answered
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      When the tournaments that changed year on "gateballscores.com" are asked for
      Then "Spring Open" is not answered as having changed year

    Scenario: The tournament first to come into its year is first
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Autumn Open" to start at "2027-04-01T00:00:00Z" and finish at "2027-04-03T00:00:00Z"
      And the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then the first tournament answered as having changed year is "Autumn Open"
      And the second tournament answered as having changed year is "Spring Open"

  Rule: What is answered of a tournament is the year it was in, the year it is in, and when it came into it

    Background:
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"

    Scenario: The year it was in before is answered
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having been in 2026 before

    Scenario: The year it is in now is answered
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as in 2027 now

    Scenario: When it came into the year it is in is answered
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having changed year at "2026-09-27T10:00:00Z"

    Scenario: A tournament moved twice answers the year it was in before the last move
      Given the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2025-03-01T00:00:00Z" and finish at "2025-03-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having been in 2027 before

    Scenario: A tournament moved twice answers the year it was moved into last
      Given the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2025-03-01T00:00:00Z" and finish at "2025-03-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as in 2025 now

    Scenario: A tournament moved and moved back answers the year it was moved back from
      Given the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2026-10-10T00:00:00Z" and finish at "2026-10-12T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having been in 2027 before

    Scenario: A tournament moved and moved back answers the year it is back in
      Given the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2026-10-10T00:00:00Z" and finish at "2026-10-12T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as in 2026 now

    Scenario: A tournament moved within the year it came into still answers when it came into it
      Given the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-04-01T00:00:00Z" and finish at "2027-04-03T00:00:00Z"
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having changed year at "2026-09-27T10:00:00Z"

  Rule: Only those that changed year since a moment are answered, where one is given

    Background:
      Given the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"

    Scenario: A tournament that changed year after the moment is answered
      Given only the tournaments changed since "2026-09-27T09:59:59Z" are to be asked for
      When the tournaments that changed year are asked for
      Then "Spring Open" is answered as having changed year

    Scenario: A tournament that changed year at the moment is not answered
      Given only the tournaments changed since "2026-09-27T10:00:00Z" are to be asked for
      When the tournaments that changed year are asked for
      Then "Spring Open" is not answered as having changed year

    Scenario: A tournament changed since in some other way is not answered
      Given the moment "2026-09-29T10:00:00Z"
      And "organiser@example.com" has renamed the tournament "Spring Open" to "Spring Classic"
      And only the tournaments changed since "2026-09-28T00:00:00Z" are to be asked for
      When the tournaments that changed year are asked for
      Then the total answered is 0

    Scenario: Those that did not change year since are not counted
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-09-30T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Autumn Open" to start at "2027-04-01T00:00:00Z" and finish at "2027-04-03T00:00:00Z"
      And only the tournaments changed since "2026-09-28T00:00:00Z" are to be asked for
      When the tournaments that changed year are asked for
      Then the total answered is 1

  Rule: The tournaments are answered a page at a time

    Background:
      Given "organiser@example.com" has created 3 tournaments
      And the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Tournament 1" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And the moment "2026-09-28T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Tournament 2" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And the moment "2026-09-29T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Tournament 3" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And pages of 2 tournaments are to be asked for

    Scenario: The first page holds as many as a page holds
      When the tournaments that changed year are asked for
      Then 2 tournaments are answered as having changed year

    Scenario: The last page holds those left
      When page 2 of the tournaments that changed year is asked for
      Then 1 tournament is answered as having changed year

    Scenario: A page follows on from the one before
      When page 2 of the tournaments that changed year is asked for
      Then the first tournament answered as having changed year is "Tournament 3"

    Scenario: A page past the last holds none
      When page 3 of the tournaments that changed year is asked for
      Then 0 tournaments are answered as having changed year

    Scenario: How many there are in all is answered on every page
      When page 2 of the tournaments that changed year is asked for
      Then the total answered is 3

    Scenario: The page asked for is answered
      When page 2 of the tournaments that changed year is asked for
      Then the page answered is 2

    Scenario: How many a page holds is answered
      When the tournaments that changed year are asked for
      Then the page size answered is 2

    Scenario: The page after one that is not the last is answered
      When the tournaments that changed year are asked for
      Then the next page answered is 2

    Scenario: No page is answered after the last
      When page 2 of the tournaments that changed year is asked for
      Then no next page is answered

  Rule: A page holds no more than 100

    Scenario: A page asked for of more than 100 holds 100
      Given "organiser@example.com" has created 101 tournaments
      And the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved every tournament to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And pages of 500 tournaments are to be asked for
      When the tournaments that changed year are asked for
      Then 100 tournaments are answered as having changed year

    Scenario: A page asked for of more than 100 is answered as a page of 100
      Given pages of 500 tournaments are to be asked for
      When the tournaments that changed year are asked for
      Then the page size answered is 100

  Rule: When the list last changed is when the latest of all of them came into its year, on every page

    Scenario: The latest change on another page is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-09-27T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Autumn Open" to start at "2027-04-01T00:00:00Z" and finish at "2027-04-03T00:00:00Z"
      And the moment "2026-10-01T10:00:00Z"
      And "organiser@example.com" has moved the tournament "Spring Open" to start at "2027-03-01T00:00:00Z" and finish at "2027-03-03T00:00:00Z"
      And pages of 1 tournament are to be asked for
      When the tournaments that changed year are asked for
      Then the first tournament answered as having changed year is "Autumn Open"
      And the list is answered as last changed at "2026-10-01T10:00:00Z"

    Scenario: Nothing is said of when a list of none last changed
      When the tournaments that changed year are asked for
      Then the list is answered as never changed

  Rule: What cannot be asked is refused

    A page and its size are counted from 1.

    Scenario: A page before the first is refused
      When page 0 of the tournaments that changed year is asked for
      Then it is refused with "TournamentsChangedYear.PageOutOfRange"

    Scenario: A page that is not whole is refused
      When page 1.5 of the tournaments that changed year is asked for
      Then it is refused with "TournamentsChangedYear.PageNotWhole"

    Scenario: A page of none is refused
      Given pages of 0 tournaments are to be asked for
      When the tournaments that changed year are asked for
      Then it is refused with "TournamentsChangedYear.PageSizeOutOfRange"

    Scenario: A page size that is not whole is refused
      Given pages of 2.5 tournaments are to be asked for
      When the tournaments that changed year are asked for
      Then it is refused with "TournamentsChangedYear.PageSizeNotWhole"
