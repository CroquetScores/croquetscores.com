@postgres
Feature: A year's tournaments, for an app

  An app that follows the sport asks the API for a year's tournaments
  (`tournaments.feature` under `specs/web/api/v1`), and the application
  answers it: the tournaments of the website asked about that start in the
  year, each with when it last changed, a page at a time. The archived and
  the changed years are answered in the same terms (`TournamentsArchived`,
  `TournamentsChangedYear`), so that an app reads all three the same way.

  A tournament is in the year it starts in, and an archived tournament is not
  answered, as with the year's page (`TournamentsInYear.feature`), since the
  read model that answers both is the same. The list can be narrowed to a
  sport, and only to a sport, since an app that wants one sport says which
  and is told every country's. A sport the website does not offer is the
  filter's to refuse (`TournamentFilter.feature`).

  A tournament has changed when anything was last kept of it or of any of its
  competitions, so an app that reads a year again asks only for what changed
  since the last time, and is answered those changed after that moment, not
  at it. The moment it last read was answered as when the list last changed,
  so a tournament changed at that moment is one it was already told of.

  An answer is a page, with how many there are in all, the page it is, how
  many a page holds, and the page after it where there is one. A year has a
  few hundred tournaments at most, so the page is cut from all of them rather
  than asked of the read model, which is asked once. A page holds no more
  than 100, and a size asked for over it is answered as 100 and not refused,
  so that an app that asks for more than it may is still answered with what
  it may have.

  When the list last changed is that of the latest of all of them that are
  answered, on every page, so that every page of a list says the same of
  whether the list has changed. Where none are answered, nothing is said of
  when the list last changed.

  A website or a sport that is not text is refused as
  `TournamentsForApps.NotText`, which a request can say and these scenarios
  cannot. Anything else that cannot be asked is refused by its own code
  rather than asked of the read model.

  A year's tournaments are for anybody, so nobody need be signed in to ask,
  and every scenario here asks with nobody signed in. Where a scenario says
  nothing of the page, the first is asked for, of 100.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And the tournament is to be for the sport "ac"
    And the tournament is to be played in the country "nz"
    And the tournament is to start at "2026-10-10T00:00:00Z"

  Rule: A tournament starting in the year is answered

    Scenario: A tournament starting in the year is answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered

    Scenario: A tournament starting in another year is not answered
      Given the tournament is to start at "2027-03-06T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is not answered

    Scenario: A tournament starting on the first day of the year is answered
      Given the tournament is to start at "2026-01-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "New Year Open"
      When the tournaments for apps in 2026 are asked for
      Then "New Year Open" is answered

    Scenario: A tournament starting on the last day of the year is answered
      Given the tournament is to start at "2026-12-31T00:00:00Z"
      And "organiser@example.com" has created the tournament "Year End Open"
      When the tournaments for apps in 2026 are asked for
      Then "Year End Open" is answered

    Scenario: An archived tournament is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is not answered

    Scenario: A tournament on another website is not answered
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments for apps on "gateballscores.com" in 2026 are asked for
      Then "Spring Open" is not answered

    Scenario: The tournament starting soonest is first
      Given the tournament is to start at "2026-11-07T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2026-03-07T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the tournaments for apps in 2026 are asked for
      Then the first tournament answered is "Autumn Open"
      And the second tournament answered is "Spring Open"

  Rule: What is answered of a tournament is what an app shows and when it last changed

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"

    Scenario: The tournament's start is answered
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered as starting on "2026-10-10"

    Scenario: The tournament's address is answered
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered at the address "2026/ac/spring-open"

    Scenario: A tournament is answered as last changed when it was created
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered as last changed at "2026-09-26T10:00:00Z"

    Scenario: A competition added changes its tournament
      Given the moment "2026-09-30T10:00:00Z"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered as last changed at "2026-09-30T10:00:00Z"

  Rule: The tournaments can be narrowed to a sport

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"

    Scenario: A tournament of the sport asked for is answered
      Given a filter of the sport "ac"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered

    Scenario: A tournament of another sport is not answered
      Given a filter of the sport "gc"
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is not answered

    Scenario: A sport the website does not offer is refused
      Given a filter of the sport "gb"
      When the tournaments for apps in 2026 are asked for
      Then it is refused with "TournamentFilter.SportNotOffered"

  Rule: Only those changed since a moment are answered, where one is given

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"

    Scenario: A tournament changed after the moment is answered
      Given only the tournaments changed since "2026-09-26T09:59:59Z" are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered

    Scenario: A tournament changed at the moment is not answered
      Given only the tournaments changed since "2026-09-26T10:00:00Z" are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is not answered

    Scenario: A tournament whose competition changed after the moment is answered
      Given the moment "2026-09-30T10:00:00Z"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And only the tournaments changed since "2026-09-28T00:00:00Z" are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then "Spring Open" is answered

    Scenario: Those not changed since are not counted
      Given the moment "2026-09-30T10:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And only the tournaments changed since "2026-09-28T00:00:00Z" are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then the total answered is 1

  Rule: The tournaments are answered a page at a time

    Background:
      Given "organiser@example.com" has created 3 tournaments
      And pages of 2 tournaments are to be asked for

    Scenario: The first page holds as many as a page holds
      When the tournaments for apps in 2026 are asked for
      Then 2 tournaments are answered

    Scenario: The last page holds those left
      When page 2 of the tournaments for apps in 2026 is asked for
      Then 1 tournament is answered

    Scenario: A page follows on from the one before
      When page 2 of the tournaments for apps in 2026 is asked for
      Then the first tournament answered is "Tournament 3"

    Scenario: A page past the last holds none
      When page 3 of the tournaments for apps in 2026 is asked for
      Then 0 tournaments are answered

    Scenario: How many there are in all is answered on every page
      When page 2 of the tournaments for apps in 2026 is asked for
      Then the total answered is 3

    Scenario: The page asked for is answered
      When page 2 of the tournaments for apps in 2026 is asked for
      Then the page answered is 2

    Scenario: How many a page holds is answered
      When the tournaments for apps in 2026 are asked for
      Then the page size answered is 2

    Scenario: The page after one that is not the last is answered
      When the tournaments for apps in 2026 are asked for
      Then the next page answered is 2

    Scenario: No page is answered after the last
      When page 2 of the tournaments for apps in 2026 is asked for
      Then no next page is answered

  Rule: A page holds no more than 100

    Scenario: A page asked for of more than 100 holds 100
      Given "organiser@example.com" has created 101 tournaments
      And pages of 500 tournaments are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then 100 tournaments are answered

    Scenario: A page asked for of more than 100 is answered as a page of 100
      Given pages of 500 tournaments are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then the page size answered is 100

  Rule: When the list last changed is the latest of all of them, on every page

    Scenario: The latest change on another page is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the moment "2026-10-01T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And pages of 1 tournament are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then the first tournament answered is "Autumn Open"
      And the list is answered as last changed at "2026-10-01T10:00:00Z"

    Scenario: Nothing is said of when a list of none last changed
      When the tournaments for apps in 2026 are asked for
      Then the list is answered as never changed

  Rule: What cannot be asked is refused

    A tournament's address holds the year it starts to four digits, the first
    not a nought (`TournamentAddress.feature`), so no tournament can start in
    any other year, and it is refused rather than asked of the read model, as
    with the year's page. A page and its size are counted from 1.

    Scenario Outline: A year a tournament cannot start in is refused
      When the tournaments for apps in <year> are asked for
      Then it is refused with "TournamentsForApps.YearOutOfRange"

      Examples:
        | year  |
        | 999   |
        | 10000 |

    Scenario Outline: The first and the last year a tournament can start in are asked for
      When the tournaments for apps in <year> are asked for
      Then 0 tournaments are answered

      Examples:
        | year |
        | 1000 |
        | 9999 |

    Scenario: A year that is not whole is refused
      When the tournaments for apps in 2026.5 are asked for
      Then it is refused with "TournamentsForApps.YearNotWhole"

    Scenario: A page before the first is refused
      When page 0 of the tournaments for apps in 2026 is asked for
      Then it is refused with "TournamentsForApps.PageOutOfRange"

    Scenario: A page that is not whole is refused
      When page 1.5 of the tournaments for apps in 2026 is asked for
      Then it is refused with "TournamentsForApps.PageNotWhole"

    Scenario: A page of none is refused
      Given pages of 0 tournaments are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then it is refused with "TournamentsForApps.PageSizeOutOfRange"

    Scenario: A page size that is not whole is refused
      Given pages of 2.5 tournaments are to be asked for
      When the tournaments for apps in 2026 are asked for
      Then it is refused with "TournamentsForApps.PageSizeNotWhole"
