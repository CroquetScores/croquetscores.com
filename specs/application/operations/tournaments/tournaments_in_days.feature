@postgres
Feature: The tournaments starting from one day to another, a page at a time

  A reader can ask a list of tournaments for those starting from a day they
  choose to another (`tournament_filter.feature`), and the list is answered a
  page at a time, a hundred to a page, so that a website with many years of
  tournaments never sends a reader every one at once. The pages are the
  application's to cut, since the web pages and the admin list ask the same
  and must agree on where one page ends.

  Both days are included, and it is a tournament's start that is compared. The
  tournaments are answered the soonest first, and those starting on the same
  day by name, as a year's are (`tournaments_in_year.feature`), so that a
  tournament is on the same page from one visit to the next and is never on
  two.

  The reader can sort the list by the tournament's start or by its name, from
  the smallest or from the largest, and it is the whole range that is sorted
  before it is cut into pages, so that the first page holds the first of the
  tournaments in that order and not the first of the start order. Names are
  ordered as the reader's language orders them, which the question names, since
  "Östersund" comes after "Zebra" in Swedish and before it in English. Rows
  alike in what is sorted by keep the order they began in, so that a tournament
  is on the same page from one visit to the next. Asked for no sorting, the list
  is in the order it begins in. A sorting that is neither is refused as
  `TournamentsInDays.NoSuchSorting`, and a language that is not one a language
  is written as, such as "en_NZ", is refused as
  `TournamentsInDays.NoSuchLanguage`, whatever the list is sorted by, as the old
  site refused it.

  Pages are counted from the first. A page asked for beyond the last is not a
  mistake, since a reader whose list shrank under them is not at fault: it is
  answered with no tournaments, and with the number of the last page so that
  the page can send the reader there. A page that is not a whole number of at
  least one, or is too large for a number to count exactly, is refused as
  `TournamentsInDays.NoSuchPage`.

  Asked for neither day, every tournament is answered, a hundred to a page,
  since a reader who has chosen no days has not narrowed by them. Asked for a
  first day alone, every tournament starting on that day or after it is
  answered, however far off, since no last day was chosen to stop at. A last
  day alone is refused by the filter (`tournament_filter.feature`).

  An archived tournament is not answered, and the list is of the website asked
  about (`read_models/tournaments_by_website.feature`); a website there is not is refused
  as `Website.Unknown`. The list can be narrowed to a country, a region of it
  and a sport (`tournament_filter.feature`), and a country there is not is
  refused as `TournamentsInDays.NoSuchCountry`.

  Where a scenario says nothing else, the tournaments are asked for from page 1,
  in the order they begin in.

  Background:
    Given the application's tournaments
    And the moment "2026-02-01T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the sport "ac"
    And the tournament is to be played in the country "nz"
    And the tournament is to be played in the region "can"

  Rule: Only tournaments starting from the first day to the last are answered

    Scenario: A tournament starting on the first day is answered
      Given the tournament is to start at "2026-03-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is answered

    Scenario: A tournament starting on the last day is answered
      Given the tournament is to start at "2026-03-31T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is answered

    Scenario: A tournament starting the day before the first day is not answered
      Given the tournament is to start at "2026-02-28T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is not answered

    Scenario: A tournament starting the day after the last day is not answered
      Given the tournament is to start at "2026-04-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is not answered

    Scenario: A tournament starting before and finishing inside the days is not answered
      Given the tournament is to start at "2026-02-27T00:00:00Z"
      And the tournament is to finish at "2026-03-02T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is not answered

  Rule: Neither day lists every tournament

    Scenario: A tournament is answered where no days are asked for
      Given the tournament is to start at "2026-03-10T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for
      Then "Spring Open" is answered

    Scenario: The soonest tournament is answered where no days are asked for
      Given the tournament is to start at "2026-02-02T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for
      Then "Spring Open" is answered

    Scenario: A tournament in another year is answered where no days are asked for
      Given the tournament is to start at "2027-03-10T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for
      Then "Spring Open" is answered

  Rule: A first day alone is every tournament starting from it

    Scenario: A tournament starting on the first day is answered where no last day is asked for
      Given the tournament is to start at "2026-03-01T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for from "2026-03-01" only
      Then "Spring Open" is answered

    Scenario: A tournament starting the day before the first day is not answered where no last day is asked for
      Given the tournament is to start at "2026-02-28T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for from "2026-03-01" only
      Then "Spring Open" is not answered

    Scenario: A tournament starting at the end of the next year is answered
      Given the tournament is to start at "2027-12-31T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the tournaments are asked for from "2026-03-01" only
      Then "Spring Open" is answered

    Scenario: A last day alone is refused
      When the tournaments are asked for to "2026-03-31" only
      Then it is refused with "TournamentFilter.LastDayWithoutFirstDay"

  Rule: The list is of the website asked about, narrowed by what the reader chose

    Scenario: A website there is not is refused
      Given the request came to "example.com"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "Website.Unknown"

    Scenario: A tournament in another country than the one chosen is not answered
      Given the tournament is to start at "2026-03-10T00:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And a filter of the country "au"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Spring Open" is not answered

    Scenario: A country there is not is refused
      Given a filter of the country "xx"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchCountry"

  Rule: A hundred tournaments are answered to a page

    Background:
      Given the tournament is to start at "2026-03-10T00:00:00Z"

    Scenario: A hundred tournaments are answered on the first page
      Given "organiser@example.com" has created 100 tournaments
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then 100 tournaments are answered

    Scenario: A hundred and one tournaments are answered a hundred on the first page
      Given "organiser@example.com" has created 101 tournaments
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then 100 tournaments are answered

    Scenario: A hundred and one tournaments are answered one on the second page
      Given "organiser@example.com" has created 101 tournaments
      And the page is to be 2
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then 1 tournament is answered

    Scenario: The soonest hundred are on the first page
      Given "organiser@example.com" has created 100 tournaments
      And the tournament is to start at "2026-03-30T00:00:00Z"
      And "organiser@example.com" has created the tournament "Late Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Late Open" is not answered

    Scenario: Tournaments starting on the same day are cut by name
      Given "organiser@example.com" has created 101 tournaments
      And "organiser@example.com" has created the tournament "Aardvark Open"
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Aardvark Open"

    Scenario: The number of tournaments in all is answered with a page
      Given "organiser@example.com" has created 101 tournaments
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the number of tournaments in all is 101

    Scenario: The number of the last page is answered with a page
      Given "organiser@example.com" has created 101 tournaments
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the last page is 2

    Scenario: No tournaments is answered as one page with nothing on it
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the last page is 1

  Rule: The whole range is sorted before it is cut into pages

    Background:
      Given the tournament is to start at "2026-03-10T00:00:00Z"
      And "organiser@example.com" has created 101 tournaments
      And the tournament is to start at "2026-03-30T00:00:00Z"
      And "organiser@example.com" has created the tournament "Aardvark Open"

    Scenario: Asked for no sorting the latest start is on the last page
      Given the page is to be 2
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Aardvark Open" is answered

    Scenario: Sorted by name from the smallest, the first name is on the first page
      Given the list is to be sorted by name from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Aardvark Open"

    Scenario: Sorted by name from the largest, the first name is on the last page
      Given the list is to be sorted by name from the largest
      And the page is to be 2
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Aardvark Open" is answered

    Scenario: Sorted by start from the largest, the latest start is on the first page
      Given the list is to be sorted by date from the largest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Aardvark Open"

    Scenario: Sorted by start from the smallest, the latest start is on the last page
      Given the list is to be sorted by date from the smallest
      And the page is to be 2
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then "Aardvark Open" is answered

  Rule: Names are ordered as the reader's language orders them

    Background:
      Given the tournament is to start at "2026-03-10T00:00:00Z"
      And "organiser@example.com" has created the tournament "Zebra Open"
      And "organiser@example.com" has created the tournament "Östersund Open"

    Scenario: In English a name beginning with Ö comes before Z
      Given the reader reads the language "en"
      And the list is to be sorted by name from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Östersund Open"

    Scenario: In Swedish a name beginning with Ö comes after Z
      Given the reader reads the language "sv"
      And the list is to be sorted by name from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Zebra Open"

    Scenario: A language with a region orders names as the language does
      Given the reader reads the language "en-NZ"
      And the list is to be sorted by name from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the first tournament answered is "Östersund Open"

  Rule: A sorting there is not is refused

    Scenario: A column there is not is refused
      Given the list is to be sorted by colour from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchSorting"

    Scenario: An order there is not is refused
      Given the list is to be sorted by name from the middle
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchSorting"

  Rule: A language there is not is refused

    Scenario: A language written with an underscore is refused
      Given the reader reads the language "en_NZ"
      And the list is to be sorted by name from the smallest
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchLanguage"

  Rule: A page there is not is refused or is empty

    Background:
      Given the tournament is to start at "2026-03-10T00:00:00Z"
      And "organiser@example.com" has created 101 tournaments

    Scenario: A page beyond the last is answered with no tournaments
      Given the page is to be 3
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then 0 tournaments are answered

    Scenario: A page beyond the last is answered with the number of the last page
      Given the page is to be 3
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then the last page is 2

    Scenario: Page 0 is refused
      Given the page is to be 0
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchPage"

    Scenario: A page that is not a whole number is refused
      Given the page is to be 1.5
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchPage"

    Scenario: A page too large to be counted exactly is refused
      Given the page is to be 9007199254740992
      When the tournaments from "2026-03-01" to "2026-03-31" are asked for
      Then it is refused with "TournamentsInDays.NoSuchPage"
