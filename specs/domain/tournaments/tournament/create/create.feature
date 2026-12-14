Feature: Creating a tournament

  A tournament begins when it is created, on the website it is to be run on.
  Creating it says everything it begins with: its name, when it starts and
  finishes, the format and the sport it is played in, the country and the
  region of that country it is played in, and any subtitle. It also says
  whether it is a national or an international event, and whether a level test
  is drawn. How its competitions are played and counted, whether with
  handicaps, with drawn results, and towards the world rankings, is each
  competition's to say (`competition_rules.feature`).

  The tournament's own id is given it by whatever creates it, and names its
  stream. Creating it is its first event. What it is given is refused as each
  value would be on its own, and this says only what the tournament asks of
  them together.

  A tournament is run on one website, and keeps it: the sports and formats it
  may be played in are the ones that website's site offers, and a tournament
  that was not one of them would be played by rules its site has not written.
  It finishes no earlier than it starts, and starts before the year after
  next begins. Its region, where it has one, is one of its country's. It need
  have none: a tournament brought over by the import (`bring_over.feature`)
  is known to be in a country, from the time zone it was kept in, but not in
  which of its regions.

  A tournament is found at an address made from the year it starts, the code
  of its sport and a slug made from its name, as "2026/ac/spring-open". The
  year is the year the tournament starts as it is written in UTC. No two
  tournaments may be found at the same address, and whether an address is
  taken is not the tournament's to know: whatever creates it says, as it says
  its id. An address somebody else has is followed by "-01", then "-02", up
  to "-99", and the first of those not taken is the tournament's. Should all
  of them be taken, the slug is followed by the tournament id's own
  characters, which nobody else can have.

  National and international are each said or left unsaid. A tournament created
  without saying is neither a national event nor an international one. Saying it
  is both is refused rather than quietly undone.

  A test between two teams is won by the team that wins more of its matches.
  One level on matches is decided by net games, then by net hoops, unless the
  tournament says a test level on matches is drawn, as some team events have
  it. That is a thing only a tournament played by teams can say, so saying it
  of a Standard tournament is refused. The GC World Team Championship has
  always drawn a level test, so one in that format draws them unless it is
  said not to.

  A new tournament is not archived, and has no players and no competitions.

  Whoever creates a tournament is its first manager, and nobody else is: a
  tournament is run by its managers, and until the one who created it says
  who else is to, there is nobody else. It has no scorers
  (`add_manager.feature`, `add_scorer.feature`).

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Creating records that the tournament was created

    Scenario: Creating records the tournament's creation
      When a tournament is created
      Then it has recorded 1 event
      And the first thing it recorded is its creation

    Scenario: A new tournament is known by the id it was created with
      Given the tournament id "tournament/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When a tournament is created
      Then it is known by "tournament/7c9e6679-7425-40de-944b-e07fc1f90ae7"

  Rule: A tournament is what it was created as

    Scenario: A new tournament is on the website it was created on
      Given the website "croquetscores.com"
      When a tournament is created
      Then the tournament is on the website "croquetscores.com"

    Scenario: A new tournament has the name it was created with
      Given the tournament name "Spring Open"
      When a tournament is created
      Then the tournament is called "Spring Open"

    Scenario: A new tournament starts when it was created to
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      When a tournament is created
      Then the tournament starts at "2026-10-03T00:00:00.000Z"

    Scenario: A new tournament finishes when it was created to
      Given the tournament is to finish at 1791158400000 milliseconds after the start of 1970
      When a tournament is created
      Then the tournament finishes at "2026-10-05T00:00:00.000Z"

    Scenario: A new tournament is in the format it was created in
      Given the format "Teams"
      When a tournament is created
      Then the tournament is played in the format "Teams"

    Scenario: A new tournament is in the sport it was created in
      Given the sport "gc"
      When a tournament is created
      Then the tournament is played in the sport "gc"

    Scenario: A new tournament is in the country it was created in
      Given the country "au"
      When a tournament is created
      Then the tournament is played in the country "au"

    Scenario: A new tournament is in the region it was created in
      Given the country "au"
      And the region "vic"
      When a tournament is created
      Then the tournament is played in the region "vic"

    Scenario: A new tournament has the subtitle it was created with
      Given the subtitle "Lunch is at noon."
      When a tournament is created
      Then the tournament's subtitle is "Lunch is at noon."

    Scenario: A new tournament need have no subtitle
      Given no subtitle
      When a tournament is created
      Then the tournament has no subtitle

  Rule: A new tournament is not archived and has nobody and nothing in it

    Scenario: A new tournament is not archived
      When a tournament is created
      Then the tournament is not archived

    Scenario: A new tournament has no players
      When a tournament is created
      Then the tournament has no players

    Scenario: A new tournament has no competitions
      When a tournament is created
      Then the tournament has no competitions

  Rule: A tournament is played in a sport and a format its website's site offers

    Scenario: A croquet sport is accepted on Croquet Scores
      Given the website "croquetscores.com"
      And the sport "ac"
      When a tournament is created
      Then it is not refused

    Scenario: Gateball is accepted on Gateball Scores
      Given the website "gateballscores.com"
      And the sport "gb"
      And the format "Standard"
      When a tournament is created
      Then it is not refused

    Scenario: Gateball is refused on Croquet Scores
      Given the website "croquetscores.com"
      And the sport "gb"
      When a tournament is created
      Then it is refused for breaking "Tournament.SportNotOffered"

    Scenario: A croquet sport is refused on Gateball Scores
      Given the website "gateballscores.com"
      And the sport "ac"
      And the format "Standard"
      When a tournament is created
      Then it is refused for breaking "Tournament.SportNotOffered"

    Scenario: A try website offers the sports its site does
      Given the website "try.gateballscores.com"
      And the sport "ac"
      And the format "Standard"
      When a tournament is created
      Then it is refused for breaking "Tournament.SportNotOffered"

    Scenario: A team format is refused on Gateball Scores
      Given the website "gateballscores.com"
      And the sport "gb"
      And the format "Teams"
      When a tournament is created
      Then it is refused for breaking "Tournament.FormatNotOffered"

  Rule: A tournament finishes no earlier than it starts

    Scenario: A tournament that finishes the moment it starts is accepted
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the tournament is to finish at 1790985600000 milliseconds after the start of 1970
      When a tournament is created
      Then it is not refused

    Scenario: A tournament that finishes before it starts is refused
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the tournament is to finish at 1790985599000 milliseconds after the start of 1970
      When a tournament is created
      Then it is refused for breaking "Tournament.FinishesBeforeStarts"

  Rule: A tournament starts in a year written in four digits

    A tournament is found at an address made from the year it starts, and an address
    writes the year in four digits, so a start in a year before 1000 is refused rather than
    given an address nobody could read back. One after 9999 is further ahead than a
    tournament may start, and is refused for that.

    Scenario: A tournament that starts before the year 1000 is refused
      Given the tournament is to start at -30641760000000 milliseconds after the start of 1970
      And the tournament is to finish at -30641760000000 milliseconds after the start of 1970
      When a tournament is created
      Then it is refused for breaking "TournamentAddress.YearOutOfRange"

  Rule: A tournament starts before the year after next begins

    Next year is as far ahead as anybody plans a tournament. One that starts
    further ahead than that is a year typed wrongly, and would be found at
    that year's address, where nobody would look for it. The years are
    counted from the one the tournament is created in, as it is written in
    UTC, as the year of its address is.

    Scenario: A tournament that starts on the last day of next year is accepted
      Given the tournament is to start at 1830211200000 milliseconds after the start of 1970
      And the tournament is to finish at 1830211200000 milliseconds after the start of 1970
      When a tournament is created
      Then it is not refused

    Scenario: A tournament that starts on the first day of the year after next is refused
      Given the tournament is to start at 1830297600000 milliseconds after the start of 1970
      And the tournament is to finish at 1830297600000 milliseconds after the start of 1970
      When a tournament is created
      Then it is refused for breaking "Tournament.StartsAfterNextYear"

    Scenario: The years are counted from the year it is created in as it is written in UTC
      Given the moment 1798777800000 milliseconds after the start of 1970
      And the tournament is to start at 1843430400000 milliseconds after the start of 1970
      And the tournament is to finish at 1843430400000 milliseconds after the start of 1970
      When a tournament is created
      Then it is not refused

  Rule: A tournament finishes before the year after next begins

    For the same reason, held to the same year: a finish after next year is
    most often a year typed wrongly. So is a tournament over New Year at the
    end of next year refused until the year turns, since nothing here tells
    it from a slip of the year, and it is entered once the year it starts in
    is next year. Since a tournament finishes no earlier than it starts, one
    that starts too far ahead is refused for its start, which is asked
    first. The years are counted as they are for its start.

    Scenario: A tournament that finishes on the last day of next year is accepted
      Given the tournament is to start at 1830124800000 milliseconds after the start of 1970
      And the tournament is to finish at 1830211200000 milliseconds after the start of 1970
      When a tournament is created
      Then it is not refused

    Scenario: A tournament that finishes on the first day of the year after next is refused
      Given the tournament is to start at 1830211200000 milliseconds after the start of 1970
      And the tournament is to finish at 1830297600000 milliseconds after the start of 1970
      When a tournament is created
      Then it is refused for breaking "Tournament.FinishesAfterNextYear"

    Scenario: A tournament that starts and finishes in the year after next is refused for its start
      Given the tournament is to start at 1830297600000 milliseconds after the start of 1970
      And the tournament is to finish at 1830384000000 milliseconds after the start of 1970
      When a tournament is created
      Then it is refused for breaking "Tournament.StartsAfterNextYear"

    Scenario: The years are counted for its finish from the year it is created in as it is written in UTC
      Given the moment 1798777800000 milliseconds after the start of 1970
      And the tournament is to start at 1843430400000 milliseconds after the start of 1970
      And the tournament is to finish at 1861833600000 milliseconds after the start of 1970
      When a tournament is created
      Then it is not refused

  Rule: A tournament's region is one of its country's

    A region is found by a code it was once known by as well as by its own
    (`countries.feature`), and is the region it is part of now. What was kept
    is left as it was kept, and is read as that region, so a tournament
    recorded in one of Spain's provinces is in the province's community.

    Scenario: A region of another country is refused
      Given the country "au"
      And the region "can"
      When a tournament is created
      Then it is refused for breaking "Tournament.RegionNotInCountry"

    Scenario: A region given in capitals is its country's region
      Given the country "au"
      And the region "VIC"
      When a tournament is created
      Then the tournament is played in the region "vic"

    Scenario: A region given by a code it was once known by is the region it is part of now
      Given the country "es"
      And the region "sev"
      When a tournament is created
      Then the tournament is played in the region "and"

    Scenario: A tournament rebuilt from its creation in one of Spain's provinces is in the province's community
      Given a stream where a tournament was created in the country "es"
      And it was created in the region "sev"
      When the tournament is rebuilt from the stream
      Then the tournament is played in the region "and"

  Rule: A tournament need be in no region

    Scenario: A tournament created in no region is in none
      Given the country "au"
      And no region
      When a tournament is created
      Then the tournament is played in no region

    Scenario: A tournament created in no region is in its country
      Given the country "au"
      And no region
      When a tournament is created
      Then the tournament is played in the country "au"

    Scenario: A tournament rebuilt from its creation in no region is in none
      Given a stream where a tournament was created in the country "au"
      And it was created in no region
      When the tournament is rebuilt from the stream
      Then the tournament is played in no region

  Rule: A tournament is found at its year, its sport and a slug of its name

    Scenario: A tournament is found at the year it starts, its sport and its name's slug
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: The year is the year the tournament starts in UTC
      Given the tournament is to start at 1798758000000 milliseconds after the start of 1970
      And the tournament is to finish at 1798848000000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: A new tournament has been found nowhere else
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      When a tournament is created
      Then the tournament has been found at 1 address

    Scenario: A name that makes no slug is refused as a name, before the tournament is asked
      Given the tournament name "— ! —"
      When a tournament is created
      Then it is refused for breaking "TournamentName.NoLetterOrDigit"

  Rule: A tournament is not found at an address somebody else has

    Scenario: An address taken is followed by "-01"
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/ac/spring-open" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open-01"

    Scenario: An address followed by "-01" that is taken too is followed by "-02"
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/ac/spring-open" is taken
      And the address "2026/ac/spring-open-01" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open-02"

    Scenario: The first address not taken is the tournament's, whatever is taken after it
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/ac/spring-open" is taken
      And the address "2026/ac/spring-open-02" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open-01"

    Scenario: The last address followed by a number is "-99"
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/ac/spring-open" is taken
      And every address from "2026/ac/spring-open-01" to "2026/ac/spring-open-98" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open-99"

    Scenario: With every numbered address taken the slug is followed by the tournament's id
      Given the tournament id "tournament/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/ac/spring-open" is taken
      And every address from "2026/ac/spring-open-01" to "2026/ac/spring-open-99" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open-7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An address taken in another year does not count
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2025/ac/spring-open" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: An address taken in another sport does not count
      Given the tournament is to start at 1790985600000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Spring Open"
      And the address "2026/gc/spring-open" is taken
      When a tournament is created
      Then the tournament is found at "2026/ac/spring-open"

  Rule: A test level on matches is drawn only when a tournament played by teams says so

    Scenario: A tournament played by teams created without saying decides a level test on net games and hoops
      Given the format "Teams"
      And nothing is said of level tests
      When a tournament is created
      Then the tournament decides a level test on net games and hoops

    Scenario: A tournament played by teams said to draw a level test does
      Given the format "Teams"
      And the tournament is said to draw a level test
      When a tournament is created
      Then the tournament draws a level test

    Scenario: A GC World Team Championship created without saying draws a level test
      Given the format "GC World Team Championship"
      And nothing is said of level tests
      When a tournament is created
      Then the tournament draws a level test

    Scenario: A GC World Team Championship said not to draw a level test does not
      Given the format "GC World Team Championship"
      And the tournament is said not to draw a level test
      When a tournament is created
      Then the tournament decides a level test on net games and hoops

    Scenario: A Standard tournament created without saying decides a level test on net games and hoops
      Given the format "Standard"
      And nothing is said of level tests
      When a tournament is created
      Then the tournament decides a level test on net games and hoops

    Scenario: A Standard tournament said to draw a level test is refused
      Given the format "Standard"
      And the tournament is said to draw a level test
      When a tournament is created
      Then it is refused for breaking "Tournament.DrawnTestsWithoutTeams"

    Scenario: A tournament rebuilt from its creation draws a level test as it was created to
      Given a stream where a tournament was created in the format "Teams"
      And it was created drawing a level test
      When the tournament is rebuilt from the stream
      Then the tournament draws a level test

  Rule: A tournament may be national or international, but not both

    Scenario: A tournament created without saying is not a national event
      Given nothing is said of whether the tournament is national
      When a tournament is created
      Then the tournament is not a national event

    Scenario: A tournament created without saying is not an international event
      Given nothing is said of whether the tournament is international
      When a tournament is created
      Then the tournament is not an international event

    Scenario: A tournament said to be national is a national event
      Given the tournament is said to be national
      When a tournament is created
      Then the tournament is a national event

    Scenario: A tournament said to be international is an international event
      Given the tournament is said to be international
      When a tournament is created
      Then the tournament is an international event

    Scenario: A tournament said to be both national and international is refused
      Given the tournament is said to be national
      And the tournament is said to be international
      When a tournament is created
      Then it is refused for breaking "Tournament.NationalAndInternational"

  Rule: Whoever creates a tournament is its first manager

    Scenario: The account that creates a tournament manages it
      When a tournament is created
      Then the account "account/123e4567-e89b-42d3-a456-426614174000" manages the tournament

    Scenario: A new tournament has one manager
      When a tournament is created
      Then the tournament has 1 manager

    Scenario: A new tournament has no scorers
      When a tournament is created
      Then the tournament has no scorers

    Scenario: A tournament rebuilt from its creation is managed by whoever created it
      Given a stream where a tournament was created as "Spring Open"
      When the tournament is rebuilt from the stream
      Then the account "account/123e4567-e89b-42d3-a456-426614174000" manages the tournament

  Rule: A tournament rebuilt from its stream is as creating it left it

    Scenario: A tournament rebuilt from its creation has its name
      Given a stream where a tournament was created as "Spring Open"
      When the tournament is rebuilt from the stream
      Then the tournament is called "Spring Open"

    Scenario: A tournament rebuilt from its creation is found where it was created to be
      Given a stream where a tournament was created at "2026/ac/spring-open"
      When the tournament is rebuilt from the stream
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: A tournament rebuilt from its creation is on the website it was created on
      Given a stream where a tournament was created on the website "gateballscores.com"
      When the tournament is rebuilt from the stream
      Then the tournament is on the website "gateballscores.com"

    Scenario: A tournament rebuilt from its creation is not archived
      Given a stream where a tournament was created as "Spring Open"
      When the tournament is rebuilt from the stream
      Then the tournament is not archived

  Rule: A stream that did not begin by creating a tournament is not a tournament's

    Every tournament's stream begins by creating it, or bringing it over, so one
    that does not was never a tournament's. Here it is found out when the
    tournament is rebuilt, and refused, and not made into half of a tournament.

    Scenario: A stream that begins with something other than creating is refused
      Given a stream that begins with a tournament being archived
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.NotCreated"

    Scenario: A stream with nothing kept in it is refused
      Given a stream with nothing kept in it
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.NotCreated"

  Rule: A stream with something in it that cannot be read is refused

    What was kept is refused, whole, when a website, a name, a moment, a format,
    a sport, a place, an address or an account in it is not what creating would
    have made, rather than making half of a tournament from what could be read.

    Scenario Outline: What a tournament was created with that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the last thing kept has the <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing      | kept       |
        | website    | nonsense   |
        | name       |            |
        | starts     | yesterday  |
        | finishes   | yesterday  |
        | format     | nonsense   |
        | sport      | nonsense   |
        | country    | nonsense   |
        | region     | nonsense   |
        | address    | nonsense   |
        | moment     | yesterday  |
        | creator    | nonsense   |

    Scenario Outline: What a tournament was updated with that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And it was updated with the name "Spring Open Championship"
      And the last thing kept has the <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing      | kept       |
        | name       |            |
        | starts     | yesterday  |
        | finishes   | yesterday  |
        | format     | nonsense   |
        | sport      | nonsense   |
        | country    | nonsense   |
        | region     | nonsense   |
        | address    | nonsense   |
        | moment     | yesterday  |

    Scenario Outline: What happened to a tournament that was kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And <happening>
      And the last thing kept has the moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | happening                                                                    |
        | it was archived                                                              |
        | the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was made a manager of it |
        | the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it  |

    Scenario: A restoring kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And it was archived
      And it was restored
      And the last thing kept has the moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

    Scenario: A manager taken off kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was made a manager of it
      And the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was taken off its managers
      And the last thing kept has the moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

    Scenario: A scorer taken off kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it
      And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was taken off its scorers
      And the last thing kept has the moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

    Scenario Outline: An account kept as a manager or a scorer that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was made a <role> of it
      And the last thing kept has the account "nonsense"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | role    |
        | manager |
        | scorer  |
