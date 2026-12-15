Feature: Changing what a tournament is

  Everything a tournament was created with can be changed afterwards except
  its id and the website it is run on (`create.feature`). Updating says all of
  it again: the name, when it starts and finishes, the format, the sport, the
  country, the region, the subtitle, whether it is a national or an international
  event, and whether it draws a test level on matches. What is asked of those
  together when a tournament is created is asked again when it is updated, of
  the website it was created on.

  A tournament keeps its address when its name is corrected, so that a link
  somebody has already sent still finds it where it was. Its address changes
  only when the year it starts or its sport does, since those are part of it,
  and the tournament is then found at an address made as a new tournament's
  is, in the new year or sport, from its name as it now is. Every address it
  has been found at is kept, so that an old link can be sent on to where it is
  now, and an address it was found at once is its own to go back to: it still
  leads to it, and whatever says which addresses are taken does not count it
  as somebody else's.

  Whether a tournament is played by teams is in its format
  (`tournament_format.feature`), and it decides what the tournament holds: a
  Standard tournament has players and blocks, knockouts and Swiss, and one
  played by teams has teams and tests (`add_team.feature`, `add_test.feature`).
  So once a tournament holds any of them, archived ones counting, an update
  that would change whether it is played by teams is refused: what it held
  would be things it could no longer have. One format played by teams can be
  changed for another, since the tournament holds the same things in each,
  and a tournament that holds nothing yet can be changed to any format its
  website's site offers. A tournament's days changed leave its tests as they
  were (`add_test.feature`).

  An update that changes nothing records nothing, because nothing happened.

  An archived tournament can only be restored (`restore.feature`), so
  updating one is refused.

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: An update is recorded, and is what the tournament is

    Scenario: Updating records it
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open Championship"
      When the tournament is updated
      Then it has recorded 1 event
      And the first thing it recorded is its update

    Scenario: An updated tournament has its new name
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open Championship"
      When the tournament is updated
      Then the tournament is called "Spring Open Championship"

    Scenario: An updated tournament finishes when it was updated to
      Given a stream where a tournament was created finishing at 1791158400000 milliseconds after the start of 1970
      And the tournament is rebuilt from the stream
      And the update finishes it at 1791244800000 milliseconds after the start of 1970
      When the tournament is updated
      Then the tournament finishes at "2026-10-06T00:00:00.000Z"

    Scenario: An updated tournament is in the format it was updated to
      Given a stream where a tournament was created in the format "Standard"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then the tournament is played in the format "Teams"

    Scenario: An updated tournament is in the region it was updated to
      Given a stream where a tournament was created in the country "au"
      And it was created in the region "vic"
      And the tournament is rebuilt from the stream
      And the update puts it in the region "nsw"
      When the tournament is updated
      Then the tournament is played in the region "nsw"

    Scenario: An updated tournament is in no region where the update puts it in none
      Given a stream where a tournament was created in the country "au"
      And it was created in the region "vic"
      And the tournament is rebuilt from the stream
      And the update puts it in no region
      When the tournament is updated
      Then the tournament is played in no region

    Scenario: A tournament in no region is in the region it was updated to
      Given a stream where a tournament was created in the country "au"
      And it was created in no region
      And the tournament is rebuilt from the stream
      And the update puts it in the region "nsw"
      When the tournament is updated
      Then the tournament is played in the region "nsw"

    Scenario: An updated tournament has the subtitle it was updated with
      Given a stream where a tournament was created with no subtitle
      And the tournament is rebuilt from the stream
      And the update gives it the subtitle "Lunch is at noon."
      When the tournament is updated
      Then the tournament's subtitle is "Lunch is at noon."

    Scenario: An updated tournament is on the website it was created on
      Given a stream where a tournament was created on the website "gateballscores.com"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open Championship"
      When the tournament is updated
      Then the tournament is on the website "gateballscores.com"

    Scenario: A tournament rebuilt after an update is as the update left it
      Given a stream where a tournament was created as "Spring Open"
      And it was updated with the name "Spring Open Championship"
      When the tournament is rebuilt from the stream
      Then the tournament is called "Spring Open Championship"

  Rule: What is asked of a new tournament is asked of an updated one

    Scenario: Updating to a sport the website's site does not offer is refused
      Given a stream where a tournament was created on the website "croquetscores.com"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "gb"
      When the tournament is updated
      Then it is refused for breaking "Tournament.SportNotOffered"

    Scenario: Updating to start before the year 1000 is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update starts it at -30641760000000 milliseconds after the start of 1970
      And the update finishes it at -30641760000000 milliseconds after the start of 1970
      When the tournament is updated
      Then it is refused for breaking "TournamentAddress.YearOutOfRange"

    Scenario: Updating to a format the website's site does not offer is refused
      Given a stream where a tournament was created on the website "gateballscores.com"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then it is refused for breaking "Tournament.FormatNotOffered"

    Scenario: Updating to finish before the tournament starts is refused
      Given a stream where a tournament was created starting at 1790985600000 milliseconds after the start of 1970
      And the tournament is rebuilt from the stream
      And the update finishes it at 1790899200000 milliseconds after the start of 1970
      When the tournament is updated
      Then it is refused for breaking "Tournament.FinishesBeforeStarts"

    Scenario: Updating to start in the year after next is refused
      Given a stream where a tournament was created starting at 1790985600000 milliseconds after the start of 1970
      And the tournament is rebuilt from the stream
      And the update starts it at 1830297600000 milliseconds after the start of 1970
      And the update finishes it at 1830384000000 milliseconds after the start of 1970
      When the tournament is updated
      Then it is refused for breaking "Tournament.StartsAfterNextYear"

    Scenario: Updating to finish in the year after next is refused
      Given a stream where a tournament was created starting at 1790985600000 milliseconds after the start of 1970
      And the tournament is rebuilt from the stream
      And the update starts it at 1830211200000 milliseconds after the start of 1970
      And the update finishes it at 1830297600000 milliseconds after the start of 1970
      When the tournament is updated
      Then it is refused for breaking "Tournament.FinishesAfterNextYear"

    Scenario: A tournament played by teams updated to draw a level test does
      Given a stream where a tournament was created in the format "Teams"
      And the tournament is rebuilt from the stream
      And the update draws a level test
      When the tournament is updated
      Then the tournament draws a level test

    Scenario: A tournament updated to the Standard format while drawing a level test is refused
      Given a stream where a tournament was created in the format "Teams"
      And it was created drawing a level test
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Standard"
      When the tournament is updated
      Then it is refused for breaking "Tournament.DrawnTestsWithoutTeams"

    Scenario: Updating to a code a region was once known by puts it in the region it is part of now
      Given a stream where a tournament was created in the country "es"
      And it was created in the region "mad"
      And the tournament is rebuilt from the stream
      And the update puts it in the region "sev"
      When the tournament is updated
      Then the tournament is played in the region "and"

    Scenario: Updating to a region of another country is refused
      Given a stream where a tournament was created in the country "au"
      And it was created in the region "vic"
      And the tournament is rebuilt from the stream
      And the update puts it in the region "can"
      When the tournament is updated
      Then it is refused for breaking "Tournament.RegionNotInCountry"

    Scenario: Updating to be both national and international is refused
      Given a stream where a tournament was created as a national event
      And the tournament is rebuilt from the stream
      And the update makes it an international event
      When the tournament is updated
      Then it is refused for breaking "Tournament.NationalAndInternational"

  Rule: A tournament keeps its address unless the year it starts or its sport changes

    Scenario: Correcting the name leaves the tournament where it was
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update calls it "Autumn Open"
      When the tournament is updated
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: Moving the start within the year leaves the tournament where it was
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update starts it at 1794009600000 milliseconds after the start of 1970
      And the update finishes it at 1794096000000 milliseconds after the start of 1970
      When the tournament is updated
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: Moving the start into another year finds the tournament in that year
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update starts it at 1822435200000 milliseconds after the start of 1970
      And the update finishes it at 1822521600000 milliseconds after the start of 1970
      When the tournament is updated
      Then the tournament is found at "2027/ac/spring-open"

    Scenario: Changing the sport finds the tournament in that sport
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "gc"
      When the tournament is updated
      Then the tournament is found at "2026/gc/spring-open"

    Scenario: A new address is made from the name as it now is
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "gc"
      And the update calls it "Autumn Open"
      When the tournament is updated
      Then the tournament is found at "2026/gc/autumn-open"

    Scenario: A new address somebody else has is followed by "-01"
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the address "2026/gc/spring-open" is taken
      And the update plays it in the sport "gc"
      When the tournament is updated
      Then the tournament is found at "2026/gc/spring-open-01"

  Rule: Every address a tournament has been found at is kept

    Scenario: A tournament whose address changed has been found at both
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "gc"
      When the tournament is updated
      Then the tournament has been found at "2026/ac/spring-open"
      And the tournament has been found at "2026/gc/spring-open"

    Scenario: A tournament rebuilt after its address changed has been found at both
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And it was updated with the sport "gc"
      When the tournament is rebuilt from the stream
      Then the tournament has been found at "2026/ac/spring-open"
      And the tournament has been found at "2026/gc/spring-open"

    Scenario: A tournament goes back to an address it was found at before
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And it was updated with the sport "gc"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "ac"
      When the tournament is updated
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: Going back to an address it was found at before keeps it once
      Given a stream where a tournament was created at "2026/ac/spring-open"
      And it was updated with the sport "gc"
      And the tournament is rebuilt from the stream
      And the update plays it in the sport "ac"
      When the tournament is updated
      Then the tournament has been found at 2 addresses

  Rule: A tournament that holds anything keeps whether it is played by teams

    Scenario: A Standard tournament with no players or competitions can be played by teams
      Given a stream where a tournament was created in the format "Standard"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then the tournament is played in the format "Teams"

    Scenario: A tournament with no teams can be moved between formats played by teams
      Given a stream where a tournament was created in the format "Teams"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Eire Cup"
      When the tournament is updated
      Then the tournament is played in the format "Eire Cup"

    Scenario: A Standard tournament with a player cannot be played by teams
      Given a stream where a tournament was created in the format "Standard"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario: A Standard tournament with an archived player cannot be played by teams
      Given a stream where a tournament was created in the format "Standard"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario: A Standard tournament with a competition cannot be played by teams
      Given a stream where a tournament was created in the format "Standard"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Teams"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario: A tournament played by teams with no teams can be made Standard
      Given a stream where a tournament was created in the format "Teams"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Standard"
      When the tournament is updated
      Then the tournament is played in the format "Standard"

    Scenario: A tournament with a team cannot be made Standard
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Standard"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario Outline: A tournament with a team cannot be played in <other> instead of Teams
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "<other>"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

      Examples:
        | other                      |
        | Eire Cup                   |
        | Interstate Shield          |
        | GC World Team Championship |

    Scenario: A tournament with a team cannot be moved from an Eire Cup to an Interstate Shield
      Given a stream where a tournament was created in the format "Eire Cup"
      And the team "Australia" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Interstate Shield"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario: A tournament with a team can be updated in the format it has
      Given a stream where a tournament was created in the format "Eire Cup"
      And the team "Australia" was added to it
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Eire Cup"
      When the tournament is updated
      Then the tournament has the team "Australia"


  Rule: An update that changes nothing records nothing

    A tournament kept in one of Spain's provinces is already in the
    province's community (`create.feature`), so an update that puts it there
    changes nothing, and its creation is left saying the province.

    Scenario: Updating a tournament to what it already is records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open"
      When the tournament is updated
      Then it has recorded 0 events

    Scenario: Updating a tournament to what it already is is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open"
      When the tournament is updated
      Then it is not refused

    Scenario: Updating a tournament kept in one of Spain's provinces to the province's community records nothing
      Given a stream where a tournament was created in the country "es"
      And it was created in the region "sev"
      And the tournament is rebuilt from the stream
      And the update puts it in the region "and"
      When the tournament is updated
      Then it has recorded 0 events

  Rule: A tournament kept before it could say whether it draws a level test says so with its first update

    Whether a tournament draws a level test was not always kept, and a
    tournament kept without it is read as not drawing one. Its first update says
    so, even one that changes nothing else, and records it; an update after that
    records nothing when it changes nothing, as for any other.

    Scenario: A tournament kept without whether it draws a level test does not draw one
      Given a stream where a tournament was created as "Spring Open"
      And the creation was kept without whether a level test is drawn
      When the tournament is rebuilt from the stream
      Then the tournament decides a level test on net games and hoops

    Scenario: Updating such a tournament to what it is records the update
      Given a stream where a tournament was created as "Spring Open"
      And the creation was kept without whether a level test is drawn
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open"
      When the tournament is updated
      Then it has recorded 1 event

    Scenario: Updating such a tournament to what it is a second time records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the creation was kept without whether a level test is drawn
      And it was updated with the name "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open"
      When the tournament is updated
      Then it has recorded 0 events

  Rule: An archived tournament cannot be updated

    Scenario: Updating an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And it was archived
      And the tournament is rebuilt from the stream
      And the update calls it "Spring Open Championship"
      When the tournament is updated
      Then it is refused for breaking "Tournament.Archived"

  Rule: A tournament with a test in a group keeps the format it has

    A test in an Eire Cup or an Interstate Shield is in no group
    (`add_test.feature`), so a tournament whose tests are in groups cannot be
    played in either. Once a tournament holds a team its format played by
    teams is fixed, so that it is never left holding what its format cannot
    have; this is the same refusal as for any other change between them.

    Scenario Outline: A tournament with a test in a group cannot be played in <format>
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the test between "Australia" and "England" was added to it
      And the test "AUS v ENG" was updated to be in the group "Group A"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "<format>"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

      Examples:
        | format            |
        | Eire Cup          |
        | Interstate Shield |

    Scenario: A tournament with an archived test in a group cannot be played in an Eire Cup
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the test between "Australia" and "England" was added to it
      And the test "AUS v ENG" was updated to be in the group "Group A"
      And the competition "AUS v ENG" was archived
      And the tournament is rebuilt from the stream
      And the update plays it in the format "Eire Cup"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"

    Scenario: A tournament with a test in a group cannot be played in another format that has groups
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the test between "Australia" and "England" was added to it
      And the test "AUS v ENG" was updated to be in the group "Group A"
      And the tournament is rebuilt from the stream
      And the update plays it in the format "GC World Team Championship"
      When the tournament is updated
      Then it is refused for breaking "Tournament.PlayedByTeamsFixed"


  Rule: A tournament's days changed leave its tests as they were

    Scenario: A tournament made to start after its test starts keeps the test
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the test between "Australia" and "England" was added to it
      And the tournament is rebuilt from the stream
      And the update starts it at 1791072000000 milliseconds after the start of 1970
      And the update finishes it at 1791158400000 milliseconds after the start of 1970
      When the tournament is updated
      Then the test "AUS v ENG" starts on "2026-10-03"

