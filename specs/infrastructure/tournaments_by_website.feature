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
  tournament starts in, each once, none of an archived tournament alone.

  The home page lists the tournaments about to start, which are those under
  way on a day or starting after it (`upcoming_tournaments.feature`), so the
  read model answers them too. It lists the tournaments a game has been added
  to lately as well (`recent_results.feature`): a tournament is found as
  played since a moment where a game in use in it last changed then or after,
  the most lately played first and those played at the same moment by name. A
  game has changed when an event about it was kept, as the rule of when each
  last changed says below, so one restored or corrected counts from then. An
  archived game counts for nothing, as it does everywhere games are counted,
  and nor do the games of an archived competition, since what is archived is
  set aside. How long ago is lately is the application's to say: the read
  model is asked for the tournaments with a game changed since a moment, and
  answers exactly that.

  When a tournament was last played is held with the tournament, so that the
  home page, which asks each time it is opened, reads the tournaments alone
  and none of their games. It is worked out again whenever a game changes, or
  a competition is added, archived or restored, and so moves back when the
  last game is archived. A tournament with no game that counts is held as
  never played.

  The export copies again only the tournaments that have changed since it last
  did, by a fingerprint of each that changes whenever anything is kept of the
  tournament or of any of its competitions (`tournament_fingerprints.feature`).
  How many events have been kept of a tournament, and of each of its
  competitions, is held with each, so that the fingerprints are read from the
  tournaments alone and none of their events.

  The tournaments are held once for every list of them
  (`tournaments.feature`), and are put together when asked.

  Games are added to a competition rather than to the tournament, and a
  competition's events do not say which tournament it is in. The tournament's
  do, when the competition is added to it, so the read models keep which
  tournament each competition is in, and each game by its competition
  (`competition_games.feature`). A rebuild takes the streams in any order: a
  competition's games projected before the tournament that has it are still
  its games once the tournament is, and count towards when it was last played.

  The projection is safe to run twice, as rebuilding the read model does.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", is played in the region "vic" of the country "au",
  and is looked for there.

  Background:
    Given the tournaments by website read model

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

  Rule: A tournament is found as played since a game was added to it

    Scenario: A tournament with a game added since the moment is found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: A tournament whose last game was added before the moment is not found
      Given a tournament "Spring Open" to start on "2026-09-14"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-15T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament with a game added at the moment itself is found
      Given a tournament "Spring Open" to start on "2026-09-24"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-25T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: A tournament with no games is not found as played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: When the last game was added is held
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T15:00:00Z"

    Scenario: A tournament is found once however many games are added to it
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then 1 tournament is found

    Scenario Outline: A game in any kind of competition counts
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the <kind> "<competition>" is added to "Spring Open"
      And a game is added to "<competition>" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

      Examples:
        | kind            | competition |
        | block           | Block A     |
        | knockout        | Main Event  |
        | losers knockout | Plate       |
        | Swiss           | Swiss Event |
        | test            | AUS v ENG   |

  Rule: Only games in use count

    Scenario: A tournament whose only recent game is archived is not found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: An archived game is not when the last game was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z" is archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-29T10:00:00Z"

    Scenario: A game restored counts from when it was restored
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is restored at "2026-10-01T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-10-01T10:00:00Z"

    Scenario: A game corrected counts from when it was corrected
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is corrected at "2026-10-01T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-10-01T10:00:00Z"

    Scenario: The games of an archived competition do not count
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: The games of a competition restored count again
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      And "Spring Open" has its competition "Block A" restored
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: Archiving a competition leaves the last game of another as the last
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And the block "Block B" is added to "Spring Open"
      And a game is added to "Block B" of "Spring Open" at "2026-09-30T15:00:00Z"
      And "Spring Open" has its competition "Block B" archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-29T10:00:00Z"

    Scenario: A game in another tournament does not count
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-09-28"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Autumn Open"
      And a game is added to "Block A" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

  Rule: The tournament played most lately comes first

    Scenario: The tournament with the latest game is first
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And a tournament "Autumn Open" to start on "2026-09-26"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block B" is added to "Autumn Open"
      And a game is added to "Block B" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

    Scenario: Tournaments last played at the same moment are found by name
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And a tournament "Autumn Open" to start on "2026-09-26"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block B" is added to "Autumn Open"
      And a game is added to "Block B" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then the first tournament found is "Autumn Open"
      And the second tournament found is "Spring Open"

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

  Rule: A tournament is found as under way on any day from its start to its finish

    The upcoming tournaments are those under way on a day or starting after
    it, so a tournament that started before the first day is still found while
    it has not finished. The ends are both days it is played, so a tournament
    finishing on the first day is found, and one that finished the day before
    is not. Those that started before a day of its own are left out, so that a
    tournament played for weeks is not found for as long as it is played.

    Scenario: A tournament that started before the day it may start from is not found
      Given a tournament "Spring Open" to start on "2026-09-20"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-30", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament that started on the day it may start from is found
      Given a tournament "Spring Open" to start on "2026-09-30"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-30", are looked for
      Then "Spring Open" is found

    Scenario: A tournament that started before the first day and finishes after it is found
      Given a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is found

    Scenario: A tournament finishing on the first day is found
      Given a tournament "Spring Open" to start on "2026-09-30"
      And "Spring Open" to finish on "2026-10-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is found

    Scenario: A tournament finishing before the first day is not found
      Given a tournament "Spring Open" to start on "2026-09-29"
      And "Spring Open" to finish on "2026-10-01"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament starting after the last day is not found as under way
      Given a tournament "Spring Open" to start on "2026-12-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament that started first comes first
      Given a tournament "Autumn Open" to start on "2026-10-10"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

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

  Rule: A tournament is found on its own website

    Scenario: A tournament played on its own website is found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played on "gateballscores.com" since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: A tournament played on another website is not found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" to be for the sport "gb"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played on "croquetscores.com" since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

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

  Rule: An archived tournament is not found until it is restored

    Scenario: An archived tournament is not found as played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament restored is found as played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is archived
      And "Spring Open" is restored
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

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

    Scenario: A tournament played lately is narrowed by the filter as well
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" to be for the sport "ac"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And a filter of the sport "gc"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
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

  Rule: What is found of a tournament is what it is now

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

    Scenario: A tournament renamed after a game is still held as played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is renamed "Autumn Open"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Autumn Open" is held as last played at "2026-09-30T10:00:00Z"

  Rule: Whether a tournament is national or international is held

    The lists bold the row of one that is, and the lists are drawn from this
    read model, so it keeps what the tournament's organiser ticked and follows
    it as it is changed.

    Scenario: A national tournament is held as national
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be national
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is held as national

    Scenario: A national tournament is not held as international
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be national
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not held as international

    Scenario: An international tournament is held as international
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be international
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is held as international

    Scenario: A tournament that is neither is held as neither
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not held as national
      And "Spring Open" is not held as international

    Scenario: A tournament made national after it was created is held as national
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When "Spring Open" is updated to be national
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is held as national

    Scenario: A national tournament made international is held as international
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" to be national
      And "Spring Open" is created by the account for "organiser@example.com"
      When "Spring Open" is updated to be international
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is held as international
      And "Spring Open" is not held as national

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

  Rule: When a tournament, a competition and a game last changed is held

    A row says when it last changed, which is when the last event that changed
    it happened, and never when the row was written, so that making the read
    model again from the events gives the same moments. The API asks them and
    so asks the events nothing.

    A game has changed when an event about it was kept: added, corrected,
    moved, withdrawn, archived or restored. A competition has changed when
    anything was kept of its own events, or of its tournament's that are about
    it, and when its tournament's days, address or players change, since what
    is told of every competition says them. A tournament has changed when
    anything was kept of its own events or of any of its competitions'.

    Scenario: A tournament created is held as last changed when it was created
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      Then the tournament "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A competition added is held as last changed when it was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A game added is held as last changed when it was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes its competition
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes its tournament
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game corrected is held as last changed when it was corrected
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is corrected at "2026-10-02T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-10-02T10:00:00Z"

    Scenario: A game restored is held as last changed when it was restored
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is restored at "2026-10-03T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-10-03T10:00:00Z"

    Scenario: A change that happened before the last does not move it back
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes the competition it is in and no other
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And the block "Block B" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the competition "Block B" of "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A game added does not change another game
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-10-02T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-10-02T10:00:00Z"

    Scenario: A tournament renamed is held as last changed when it was renamed
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the tournament "Autumn Open" is held as last changed at "2026-10-05T10:00:00Z"

    Scenario: A tournament renamed changes what is told of its competitions
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"

    Scenario: A tournament renamed does not change a game
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A competition changed by its tournament is held as last changed when it was changed
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And the competition "Block A" of "Spring Open" is renamed "Block Z" at "2026-10-05T10:00:00.000Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"

  Rule: Projecting the same events again changes nothing

    Scenario: A tournament's creation projected twice is one tournament
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When its events are projected again
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then 1 tournament is found

    Scenario: A game projected twice leaves the last game where it was
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the events of "Block A" of "Spring Open" are projected again
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T10:00:00Z"

    Scenario: A game's archiving projected twice leaves it archived
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      When the events of "Block A" of "Spring Open" are projected again
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: A game projected twice leaves when it last changed where it was
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the events of "Block A" of "Spring Open" are projected again
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

  Rule: The read model is rebuilt from the events alone

    Every scenario here says the rebuild did not fail as well as what the
    table holds afterwards, because a rebuild that fails is rolled back with
    the transaction it ran in, which leaves the table exactly as it was.

    Scenario: A tournament rebuilt is found as starting
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the read model is rebuilt from the events
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is found

    Scenario: A tournament rebuilt keeps when it was last played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the read model is rebuilt from the events
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is held as last played at "2026-09-30T10:00:00Z"

    Scenario: A competition's games rebuilt before its tournament are still its games
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is found

    Scenario: A rebuild holds when each last changed as the projection did
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A competition's change rebuilt before its tournament still reaches the tournament
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A tournament renamed later is held as last changed then once rebuilt
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the tournament "Autumn Open" is held as last changed at "2026-10-05T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: An archived tournament rebuilt is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the read model is rebuilt from the events
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is not found

  Rule: A migration holds when each tournament was last played

    The tournaments held before this was kept are given it by the migration
    that makes room for it, from the games already held, so that the home page
    lists the week's results as soon as the site is deployed, with nobody
    having to remember to rebuild the read models.

    Scenario: A tournament with games is held as last played once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T15:00:00Z"

    Scenario: An archived game does not count once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: The games of an archived competition do not count once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

  Rule: A fingerprint changes with every event kept, whenever it says it happened

    It is made of how many events were kept and not of when, since a moment
    says nothing of something kept at the same moment as another, or kept by a
    slow transaction after a later one. When a tournament last changed moves
    only forwards, so a change that says it happened before the last would
    leave it as it was, and the export would not copy the tournament again.

    Scenario: A fingerprint changes when a competition keeps something that says it happened earlier
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      And the game added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z" is corrected at "2026-09-29T10:00:00Z"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" has changed

    Scenario: A fingerprint stays the same while nothing is kept
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

  Rule: A fingerprint is as it was once the read model is rebuilt

    A rebuild hands every event of each stream over again, so a tournament
    rebuilt is held with as many events as it was, and the export does not copy
    it again for having been rebuilt.

    Scenario: A fingerprint is as it was once rebuilt
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      When the read model is rebuilt from the events
      And the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

  Rule: A migration holds how many events were kept of each tournament and competition

    The tournaments held before this was kept are given it by the migration
    that makes room for it, counted from the events already kept, so that each
    fingerprint is the one the export was last given, and nothing is copied
    again for the site having been deployed.

    Scenario: A fingerprint is as it was once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      And the events of "Spring Open" are in the event store
      And nothing is held of how many events were kept of "Spring Open", as it was before the migration
      When the migration holding how many events were kept of each tournament is applied
      And the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was
