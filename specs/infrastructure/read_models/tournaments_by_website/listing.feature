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
