Feature: Which tournaments a reader asks to see

  The home page lists recent results and upcoming tournaments, and a reader
  can narrow both to a country, to a region of it, and to a sport
  (`home.feature`). What they ask for is a filter: each of the three is chosen
  or left out, and whatever is left out is not narrowed by, so a filter of
  nothing at all is every tournament on the website.

  A filter is held to what a tournament is held to when it is created
  (`create.feature`), since a filter no tournament could ever match is a
  mistake in what asked for it rather than a question with no answer. A
  region is a region of a country, so one is chosen only with its country,
  and only one that country has. A sport is one the website offers.

  Which country is meant is found by the application from its code, as it is
  for creating a tournament, so a country there is not is the application's
  to refuse. The filter is given the country itself.

  A reader can also ask for the tournaments starting from one day to another.
  Both days are included, since a reader who writes "from 1 March to 31 March"
  means the whole of March, and it is a tournament's start that is compared,
  not its finish, so that a tournament is in exactly one month's list rather
  than two.

  A first day alone is every tournament starting on that day or after it, with
  no last day to stop at: a reader who says where to begin and nothing of where
  to end has asked for all there is from there. It was once refused, and then
  taken by the pages as that one day, and neither was what a reader who left To
  empty meant. A last day alone is still refused, since every tournament there
  has ever been up to a day is not something a reader is likely to be after,
  and a To with no From is more likely a From they forgot.

  Where a scenario names no website, the filter is made on croquetscores.com.

  A character that cannot be seen is written \u and four hexadecimal digits, and
  a line break \n.

  Rule: Whatever is left out is not narrowed by

    Scenario: A filter of nothing filters by no country
      When the filter is made
      Then it filters by no country

    Scenario: A filter of nothing filters by no region
      When the filter is made
      Then it filters by no region

    Scenario: A filter of nothing filters by no sport
      When the filter is made
      Then it filters by no sport

    Scenario: A country alone filters by no region
      Given the country "nz"
      When the filter is made
      Then it filters by no region

    Scenario: A sport alone filters by no country
      Given the sport "gc"
      When the filter is made
      Then it filters by no country

  Rule: What is chosen is filtered by

    Scenario: A country chosen is filtered by
      Given the country "nz"
      When the filter is made
      Then it filters by the country "nz"

    Scenario: A region chosen is filtered by
      Given the country "nz"
      And the region "can"
      When the filter is made
      Then it filters by the region "can"

    Scenario: A sport chosen is filtered by
      Given the sport "gc"
      When the filter is made
      Then it filters by the sport "gc"

    Scenario: A region given in capitals is its country's region
      Given the country "nz"
      And the region "CAN"
      When the filter is made
      Then it filters by the region "can"

  Rule: A region is chosen only with its country

    Scenario: A region without a country is refused
      Given the region "can"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.RegionWithoutCountry"

    Scenario: A region the country does not have is refused
      Given the country "au"
      And the region "can"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.RegionNotInCountry"

    Scenario: A country not divided into regions has its own one region
      Given the country "mt"
      And the region "mt"
      When the filter is made
      Then it filters by the region "mt"

  Rule: A code a region was once known by filters by the region it is part of now

    A region chosen is kept in the address of the page that lists by it, so a
    link made when Spain's regions were its provinces still says a province.
    It finds the community the province is in, as a tournament recorded in
    the province does (`countries.feature`), so the link lists what is played
    there rather than being refused.

    Scenario: A province of Spain filters by the community it is in
      Given the country "es"
      And the region "sev"
      When the filter is made
      Then it filters by the region "and"

  Rule: A sport is one the website offers

    Scenario Outline: A sport the website offers is filtered by
      Given the website "<website>"
      And the sport "<sport>"
      When the filter is made
      Then it filters by the sport "<sport>"

      Examples:
        | website                | sport |
        | croquetscores.com      | ac    |
        | croquetscores.com      | gc    |
        | croquetscores.com      | a6w   |
        | croquetscores.com      | rc    |
        | gateballscores.com     | gb    |
        | try.croquetscores.com  | ac    |
        | try.gateballscores.com | gb    |

    Scenario: Gateball is refused on Croquet Scores
      Given the website "croquetscores.com"
      And the sport "gb"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.SportNotOffered"

    Scenario: A croquet sport is refused on Gateball Scores
      Given the website "gateballscores.com"
      And the sport "ac"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.SportNotOffered"

    Scenario: A sport there is not is refused
      Given the sport "xx"
      When the filter is made
      Then it is refused for breaking "Sport.Unknown"

  Rule: A last day is chosen only with a first

    Scenario: A filter of nothing filters by no first day
      When the filter is made
      Then it filters by no first day

    Scenario: A filter of nothing filters by no last day
      When the filter is made
      Then it filters by no last day

    Scenario: Both days chosen are filtered by
      Given the first day "2026-03-01"
      And the last day "2026-03-31"
      When the filter is made
      Then it filters by the first day "2026-03-01"
      And it filters by the last day "2026-03-31"

    Scenario: A first day alone is filtered by
      Given the first day "2026-03-01"
      When the filter is made
      Then it filters by the first day "2026-03-01"

    Scenario: A first day alone filters by no last day
      Given the first day "2026-03-01"
      When the filter is made
      Then it filters by no last day

    Scenario: A last day without a first day is refused
      Given the last day "2026-03-31"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.LastDayWithoutFirstDay"

  Rule: The first day is not after the last

    Scenario: A first day the day before the last is filtered by
      Given the first day "2026-03-30"
      And the last day "2026-03-31"
      When the filter is made
      Then it filters by the first day "2026-03-30"

    Scenario: A single day is filtered by
      Given the first day "2026-03-31"
      And the last day "2026-03-31"
      When the filter is made
      Then it filters by the last day "2026-03-31"

    Scenario: A first day after the last is refused
      Given the first day "2026-04-01"
      And the last day "2026-03-31"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.FirstDayAfterLastDay"

    Scenario: A day that is not a day is refused
      Given the first day "2026-02-30"
      And the last day "2026-03-31"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.DayNotADay"

    Scenario: A first day alone that is not a day is refused
      Given the first day "2026-02-30"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.DayNotADay"

  Rule: A day is one a tournament can start on

    A tournament's address holds a year of four digits, the first not a nought
    (`create.feature`), so no tournament starts before the year 1000 and a day
    before it asks the database for a day it does not have.

    Scenario: The first day of the year 1000 is filtered by
      Given the first day "1000-01-01"
      And the last day "2026-03-31"
      When the filter is made
      Then it filters by the first day "1000-01-01"

    Scenario: The last day of the year 999 is refused
      Given the first day "0999-12-31"
      And the last day "2026-03-31"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.DayOutOfRange"

    Scenario: A day in the year 0 is refused
      Given the first day "0000-01-01"
      And the last day "2026-03-31"
      When the filter is made
      Then it is refused for breaking "TournamentFilter.DayOutOfRange"
