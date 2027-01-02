@postgres
Feature: How the teams of a tournament played by teams stand, for anybody to read

  A tournament played by teams has a Summary section, whose page shows how
  its teams stand. The application answers it: each team of the tournament in
  use, by its name and its short name, with the tests it has won, lost and
  drawn, the matches and the games its players have won and lost in them, and
  the hoops they have scored and had scored against them, and the teams
  ranked; and whether any of its tests in use has matches the best of more
  than 1, since where none has, a match is its one game, and the page need
  not say its matches as well as its games.

  A test between two teams is won by the team that wins more of its matches,
  a match being won by the side that wins more than half the games it is the
  best of. A test level on matches is decided by net games, the games its
  team won in it less the games they lost, then by net hoops, the hoops they
  scored in it less the hoops scored against them; unless the tournament says
  a test level on matches is drawn ("drawn matches are not decided by net
  hoops"), when it is drawn. A test level on matches, net games and net hoops
  alike is drawn too, since nothing is left to decide it.

  A test is won, lost or drawn only once every match it is expected to have
  is decided, since until then its result is not known; but every game
  played in it counts towards the games and hoops of its teams from the
  first. A test is won sooner where a team has won more than half the
  matches it is expected to have, as 2 of 3 or 3 of 4, since the other team
  can no longer win as many; its matches still to be played change nothing
  but its games and hoops. A shared match, as a best of 2 can end, is won by
  neither team.

  A team's matches are those its players have won and lost in the
  tournament's tests, each once it is decided and not before, and a shared
  match neither. A team's games are those its players have won and lost in
  the tournament's tests, a drawn game being neither, and its hoops the
  points they scored and had scored against them, the points being the
  number a score starts with, so that "26tp" is 26. An archived game counts
  for nothing, as everywhere games are counted. A test with games in use
  cannot be archived (`archive_competition.feature`), so an archived test has
  none to count.

  The teams are ranked by the tests they have won, most first; where that is
  the same, by the matches they have won across all their tests, most first,
  then by their net games, then by their net hoops, and where all of those
  are the same, in the tournament's order of its teams. An archived team is
  not answered, and so is not ranked.

  The page is a section of the tournament's, so the tournament is answered
  with it as with a test (`public_test_of_tournament.feature`): its name,
  where it is found now, its subtitle, its manager notes and commentaries
  with when each last changed, and its tests in use with where each is
  found.

  A Standard tournament has no teams to stand, and asking for one is refused
  as `PublicTeamSummaryOfTournament.NotPlayedByTeams`. An address no
  tournament of the website has been found at, or an archived tournament's,
  is refused as `PublicTeamSummaryOfTournament.NoSuchTournament`. An address
  the tournament has moved on from still finds it, and it is answered with
  where it is found now.

  A tournament in the Interstate Shield format is different in two ways, since
  Croquet Australia ranks its teams by the tests they have won, then by their
  net matches, then by their net games, then by their net hoops (rule 29.13
  of its rules). A team's net matches are the matches it has won less the
  matches it has lost, so that a lost match counts against it where a drawn
  one, being won by neither team, does not. Net games and net hoops are the
  same difference of games and of hoops. Its teams are ranked by net matches
  where every other tournament's are ranked by matches won, and the summary
  is answered as showing net matches and net games, which the page then
  shows. The people who announce the finishing order of the Shield have read
  it the wrong way round when the summary did not show them, since a reader
  who is not shown a net takes it to be of no account and ranks the teams by
  their wins alone, which treats a loss as a draw. Where teams are still
  level after the net hoops, the rule goes on to the test already played
  between them: of the teams level, the one that has won more of the tests
  played among those teams alone is ranked higher. A test against a team that
  is not level counts for nothing here, since the rule names the teams in the
  tie. Teams still level after that share the trophy, and are left in the
  tournament's order, since a table of figures has no tied place to show. An
  organisation is free to rank its teams as it sees fit, so the summary's
  disclosure stays.

  Nobody need be signed in to ask, and every scenario here asks with nobody
  signed in.

  Where a scenario says nothing else, "Spring Tests" is played by teams, its
  teams "Australia", "AUS", with "Pat Player" and "Pam Partner", and
  "England", "ENG", with "Kim Keeper" and "Ken Kicker", and its test between
  them is expected to have 2 matches, each the best of 1. A game a scenario
  plays is played in the competition it looked at last.

  What the summary counts is kept as the events say it, so that answering it
  does not rebuild the tournament or its competitions from their streams. The
  application is given no event store to answer it with, only the read
  models, so no scenario here takes the streams away to show it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Pat Player" to the team
    And "organiser@example.com" has added the player "Pam Partner" to the team
    And "organiser@example.com" has added the team "England"
    And "organiser@example.com" has added the player "Kim Keeper" to the team
    And "organiser@example.com" has added the player "Ken Kicker" to the team
    And the test is to be expected to have 2 matches
    And "organiser@example.com" has added the test
    And the competition looked at is "AUS v ENG"

  Rule: Each team in use is answered, with the tournament

    Scenario: A team is answered by its short name
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary known for short as "AUS"

    Scenario: The teams are answered in the tournament's order
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team answered in the summary is "Australia"
      And the second team answered in the summary is "England"

    Scenario: A team added later is answered after the teams before it, whatever its name
      Given "organiser@example.com" has added the team "Brazil"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the third team answered in the summary is "Brazil"

    Scenario: An archived team is not answered
      Given "organiser@example.com" has added the team "New Zealand"
      And "organiser@example.com" has archived the team "New Zealand"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then 2 teams are answered in the summary

    Scenario: An archived team is not ranked
      Given "organiser@example.com" has added the team "New Zealand"
      And "organiser@example.com" has archived the team "New Zealand"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then 2 teams are ranked in the summary

    Scenario: The tournament is answered with the summary
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the tournament answered is called "Spring Tests"

    Scenario: The tournament's tests are answered with where each is found
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the competition "AUS v ENG" is answered as found at "2026/ac/spring-tests/tests/aus-v-eng"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Tests"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Tests" to "Lunch is at one"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Tests"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Pat is two hoops up" to "Day one" of "Spring Tests"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the tournament answered is found at "2026/gc/spring-tests"

  Rule: A test is won by the team that wins more of its matches, once every match is decided

    Scenario: The team that wins more matches wins the test
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test won

    Scenario: The other team loses it
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test lost

    Scenario: The second team wins the test as the first would
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test won

    Scenario: The first team loses a test the second team wins
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test lost

    Scenario: A test with a match not yet decided is won by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 tests won

    Scenario: A test with a match not yet decided is lost by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 0 tests lost

    Scenario: A test with a match not yet decided is drawn by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 tests drawn

  Rule: A test is won once a team has won more than half the matches it is expected to have

    Background:
      Given the update makes the test expected to have 3 matches
      And "organiser@example.com" has updated the test "AUS v ENG"

    Scenario: A team that has won more than half of an odd number of expected matches wins the test
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test won

    Scenario: The other team loses it
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test lost

    Scenario: The second team wins the test as the first would
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test won

    Scenario: A team that has won no more than half of the expected matches has not yet won the test
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 tests won

    Scenario: A team that has won more than half of an even number of expected matches wins the test
      Given the update makes the test expected to have 4 matches
      And "organiser@example.com" has updated the test "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      And "Pat Player" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test won

    Scenario: A team that has won half of an even number of expected matches has not yet won the test
      Given the update makes the test expected to have 4 matches
      And "organiser@example.com" has updated the test "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 tests won

  Rule: A test level on matches is decided by net games, then net hoops

    Scenario: A test level on matches is decided by net games
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 2 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 25 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test won

    Scenario: A test decided by net games is lost by the team with fewer
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 2 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 25 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test lost

    Scenario: A test level on matches and net games is decided by net hoops
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 25 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test won

    Scenario: A test decided by net hoops is won by the second team where it has more
      Given "Pat Player" has beaten "Kim Keeper" 26 to 25 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test won

    Scenario: A test level on matches, net games and net hoops is drawn
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 test drawn

    Scenario: A drawn test is drawn by both its teams
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 test drawn

    Scenario: A drawn test is won by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 tests won

  Rule: A tournament that says so draws a test level on matches

    Background:
      Given the tournament is to draw level tests
      And "organiser@example.com" has created the tournament "Autumn Tests"
      And "organiser@example.com" has added the team "Scotland"
      And "organiser@example.com" has added the player "Sam Scott" to the team
      And "organiser@example.com" has added the player "Sue Scott" to the team
      And "organiser@example.com" has added the team "Wales"
      And "organiser@example.com" has added the player "Wyn Walker" to the team
      And "organiser@example.com" has added the player "Wil Weaver" to the team
      And the test's first team is to be "Scotland"
      And the test's second team is to be "Wales"
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test
      And the competition looked at is "SCO v WAL"

    Scenario: A tournament that draws a level test draws one level on matches
      Given "Sam Scott" has beaten "Wyn Walker" 26 to 17 in the competition
      And "Wil Weaver" has beaten "Sue Scott" 26 to 25 in the competition
      When the summary of the teams of the tournament at "2026/ac/autumn-tests" is asked for
      Then the team "Scotland" is answered in the summary with 1 test drawn

    Scenario: A tournament that draws a level test still gives a test won on matches to its winner
      Given "Sam Scott" has beaten "Wyn Walker" 26 to 17 in the competition
      And "Sue Scott" has beaten "Wil Weaver" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/autumn-tests" is asked for
      Then the team "Scotland" is answered in the summary with 1 test won

  Rule: A team's matches are its players' in the tournament's tests, each once decided

    Background:
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"

    Scenario: A match won by a team's player is a match won by the team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 match won

    Scenario: A match lost by a team's player is a match lost by the team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 match lost

    Scenario: A match won by the second team's player is a match won by the second team
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      And "Kim Keeper" has beaten "Pat Player" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 match won

    Scenario: A match won by the second team's player is a match lost by the first team
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      And "Kim Keeper" has beaten "Pat Player" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 match lost

    Scenario: A match not yet decided is won by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 matches won

    Scenario: A match not yet decided is lost by neither team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 0 matches lost

  Rule: The summary says whether any test has matches the best of more than 1

    Scenario: A tournament whose tests' matches are each the best of 1 has none
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the summary is answered with no test of matches the best of more than 1

    Scenario: A tournament with a test whose matches are the best of 3 has one
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the summary is answered with a test of matches the best of more than 1

  Rule: A team's games and hoops are its players' in the tournament's tests

    Scenario: A game won by a team's player is a game won by the team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 1 game won

    Scenario: A game lost by a team's player is a game lost by the team
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 1 game lost

    Scenario: A game won is not a game lost by the team that won it
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 games lost

    Scenario: A drawn game is won by neither team
      Given "Pat Player" has beaten "Kim Keeper" 13 to 13 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 games won
      And the team "England" is answered in the summary with 0 games won

    Scenario: A drawn game is lost by neither team
      Given "Pat Player" has beaten "Kim Keeper" 13 to 13 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 games lost
      And the team "England" is answered in the summary with 0 games lost

    Scenario: A team's hoops for are the points its players scored
      Given "Pat Player" has beaten "Kim Keeper" 26tp to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 20 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 46 hoops for

    Scenario: A team's hoops against are the points scored against its players
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 20 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 43 hoops against

    Scenario: The other team's hoops for are its own players' points
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pam Partner" 26 to 20 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "England" is answered in the summary with 43 hoops for

    Scenario: An archived game counts for nothing
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And the score of "Pat Player" beating "Kim Keeper" has been archived
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 games won

    Scenario: An archived game's hoops count for nothing
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And the score of "Pat Player" beating "Kim Keeper" has been archived
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the team "Australia" is answered in the summary with 0 hoops for

  Rule: The teams are ranked by tests won, then matches won, then net games, then net hoops

    Background:
      Given "organiser@example.com" has added the team "New Zealand"
      And "organiser@example.com" has added the player "Nat Ninth" to the team
      And "organiser@example.com" has added the player "Ned Tenth" to the team
      And the test's first team is to be "England"
      And the test's second team is to be "New Zealand"
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test

    Scenario: The team with more tests won is ranked higher
      Given "Pat Player" has beaten "Kim Keeper" 26 to 25 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 25 in the competition
      And the update makes the test expected to have 4 matches
      And "organiser@example.com" has updated the test "ENG v NEW"
      And the competition looked at is "ENG v NEW"
      And "Nat Ninth" has beaten "Kim Keeper" 26 to 2 in the competition
      And "Nat Ninth" has beaten "Ken Kicker" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team of the summary ranked is "Australia"

    Scenario: Teams with the same tests won are ranked by matches won, not by net matches
      Given the update makes the test expected to have 5 matches
      And "organiser@example.com" has updated the test "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And "Pam Partner" has beaten "Ken Kicker" 26 to 17 in the competition
      And "Kim Keeper" has beaten "Pam Partner" 26 to 17 in the competition
      And "Ken Kicker" has beaten "Pat Player" 26 to 17 in the competition
      And the competition looked at is "ENG v NEW"
      And "Nat Ninth" has beaten "Ken Kicker" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team of the summary ranked is "Australia"

    Scenario: Teams with the same tests won and matches won are ranked by net games
      Given the update makes the test expected to have 3 matches
      And the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      And the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "ENG v NEW"
      And "Pat Player" has beaten "Kim Keeper" 26 to 25 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 25 in the competition
      And the competition looked at is "ENG v NEW"
      And "Nat Ninth" has beaten "Ken Kicker" 26 to 2 in the competition
      And "Ken Kicker" has beaten "Nat Ninth" 26 to 25 in the competition
      And "Nat Ninth" has beaten "Ken Kicker" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team of the summary ranked is "Australia"
      And the second team of the summary ranked is "New Zealand"

    Scenario: Teams with the same tests won, matches won and net games are ranked by net hoops
      Given "Pat Player" has beaten "Kim Keeper" 26 to 25 in the competition
      And the competition looked at is "ENG v NEW"
      And "Nat Ninth" has beaten "Ken Kicker" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team of the summary ranked is "New Zealand"
      And the second team of the summary ranked is "Australia"

    Scenario: Teams alike in everything are ranked in the tournament's order
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the first team of the summary ranked is "Australia"
      And the second team of the summary ranked is "England"
      And the third team of the summary ranked is "New Zealand"

    Scenario: A team alike in everything to those before it is ranked after them, whatever its name
      Given "organiser@example.com" has added the team "Brazil"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the fourth team of the summary ranked is "Brazil"

  Rule: A tournament in the Interstate Shield format is ranked by net matches and shows its nets

    Where a scenario says nothing else, the tests of "Shield 2026" are each
    expected to have 1 match, the best of 2, which two players can share.

    Background:
      Given the tournament is to be played as "Interstate Shield"
      And "organiser@example.com" has created the tournament "Shield 2026"
      And the team's name is to be "South Australia"
      And the team is to be known for short as "SA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Sam South" to the team
      And "organiser@example.com" has added the player "Sue Southern" to the team
      And the team's name is to be "New South Wales"
      And the team is to be known for short as "NSW"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Nat North" to the team
      And "organiser@example.com" has added the player "Nell Northern" to the team
      And the team's name is to be "Victoria"
      And the team is to be known for short as "VIC"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Vic Vale" to the team
      And "organiser@example.com" has added the player "Val Valley" to the team
      And the test's first team is to be "South Australia"
      And the test's second team is to be "New South Wales"
      And the test's matches are to be each the best of 2
      And "organiser@example.com" has added the test
      And the test's first team is to be "New South Wales"
      And the test's second team is to be "Victoria"
      And the test's matches are to be each the best of 2
      And "organiser@example.com" has added the test
      And the competition looked at is "SA v NSW"

    Scenario: The summary is answered as showing net matches and net games
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the summary is answered as showing net matches and net games

    Scenario: A team that has won a match is a match up
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Sam South" has beaten "Nat North" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "South Australia" is answered in the summary with 1 net match

    Scenario: A team that has lost a match is a match down
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Sam South" has beaten "Nat North" 26 to 3 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "New South Wales" is answered in the summary with -1 net matches

    Scenario: A shared match is neither up nor down
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Nat North" has beaten "Sam South" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "South Australia" is answered in the summary with 0 net matches

    Scenario: A shared match is won by neither team
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Nat North" has beaten "Sam South" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "South Australia" is answered in the summary with 0 matches won
      And the team "New South Wales" is answered in the summary with 0 matches won

    Scenario: A test whose one match is shared is drawn where its hoops are level
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Nat North" has beaten "Sam South" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "South Australia" is answered in the summary with 1 test drawn

    Scenario: A team's net games are the games it has won less the games it has lost
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "SA v NSW"
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Nat North" has beaten "Sam South" 26 to 17 in the competition
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "South Australia" is answered in the summary with 1 net game

    Scenario: A team's net hoops are the hoops it has scored less the hoops scored against it
      Given "Sam South" has beaten "Nat North" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the team "New South Wales" is answered in the summary with -9 net hoops

    Scenario: Teams with the same tests won are ranked by net matches, not by matches won
      Given the update makes the test expected to have 5 matches
      And the update makes the competition the best of 1
      And "organiser@example.com" has updated the test "SA v NSW"
      And the update makes the test expected to have 4 matches
      And the update makes the competition the best of 1
      And "organiser@example.com" has updated the test "NSW v VIC"
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And "Sue Southern" has beaten "Nell Northern" 26 to 17 in the competition
      And "Nat North" has beaten "Sue Southern" 26 to 17 in the competition
      And "Nell Northern" has beaten "Sam South" 26 to 17 in the competition
      And the competition looked at is "NSW v VIC"
      And "Vic Vale" has beaten "Nell Northern" 26 to 2 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-2026" is asked for
      Then the first team of the summary ranked is "Victoria"
      And the second team of the summary ranked is "South Australia"

    Scenario: A tournament in another format is answered as not showing them
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the summary is answered as not showing net matches and net games

  Rule: Interstate Shield teams still level are ranked by the tests they won against one another

    Rule 29.13 goes on to the test already played between the teams in the
    tie. Only tests among those teams count, since a win over a team outside
    the tie says nothing about the two. Teams level after that share the
    trophy, which the table cannot show, so they stay in the tournament's
    order. Each scenario builds its own tournament, since none needs another's,
    its tests each expected to have 1 match, the best of 1.

    Scenario: Teams level in everything are ranked by the test played between them
      Given the tournament is to be played as "Interstate Shield"
      And "organiser@example.com" has created the tournament "Shield Tie"
      And the team's name is to be "New South Wales"
      And the team is to be known for short as "NSW"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Nat North" to the team
      And the team's name is to be "South Australia"
      And the team is to be known for short as "SA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Sam South" to the team
      And the team's name is to be "Victoria"
      And the team is to be known for short as "VIC"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Vic Vale" to the team
      And the team's name is to be "Western Australia"
      And the team is to be known for short as "WA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Wes West" to the team
      And the test's first team is to be "South Australia"
      And the test's second team is to be "New South Wales"
      And "organiser@example.com" has added the test
      And the test's first team is to be "Victoria"
      And the test's second team is to be "South Australia"
      And "organiser@example.com" has added the test
      And the test's first team is to be "New South Wales"
      And the test's second team is to be "Western Australia"
      And "organiser@example.com" has added the test
      And the competition looked at is "SA v NSW"
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And the competition looked at is "VIC v SA"
      And "Vic Vale" has beaten "Sam South" 26 to 17 in the competition
      And the competition looked at is "NSW v WA"
      And "Nat North" has beaten "Wes West" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-tie" is asked for
      Then the first team of the summary ranked is "Victoria"
      And the second team of the summary ranked is "South Australia"
      And the third team of the summary ranked is "New South Wales"

    Scenario: Teams that have each won a test among themselves are left in the tournament's order
      Given the tournament is to be played as "Interstate Shield"
      And "organiser@example.com" has created the tournament "Shield Share"
      And the team's name is to be "New South Wales"
      And the team is to be known for short as "NSW"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Nat North" to the team
      And the team's name is to be "South Australia"
      And the team is to be known for short as "SA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Sam South" to the team
      And the team's name is to be "Victoria"
      And the team is to be known for short as "VIC"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Vic Vale" to the team
      And the test's first team is to be "South Australia"
      And the test's second team is to be "New South Wales"
      And "organiser@example.com" has added the test
      And the test's first team is to be "New South Wales"
      And the test's second team is to be "Victoria"
      And "organiser@example.com" has added the test
      And the test's first team is to be "Victoria"
      And the test's second team is to be "South Australia"
      And "organiser@example.com" has added the test
      And the competition looked at is "SA v NSW"
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And the competition looked at is "NSW v VIC"
      And "Nat North" has beaten "Vic Vale" 26 to 17 in the competition
      And the competition looked at is "VIC v SA"
      And "Vic Vale" has beaten "Sam South" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/shield-share" is asked for
      Then the first team of the summary ranked is "New South Wales"
      And the second team of the summary ranked is "South Australia"
      And the third team of the summary ranked is "Victoria"

    Scenario: Teams level in everything in another format are left in the tournament's order, whoever beat whom
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Teams Tie"
      And the team's name is to be "New South Wales"
      And the team is to be known for short as "NSW"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Nat North" to the team
      And the team's name is to be "South Australia"
      And the team is to be known for short as "SA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Sam South" to the team
      And the team's name is to be "Victoria"
      And the team is to be known for short as "VIC"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Vic Vale" to the team
      And the team's name is to be "Western Australia"
      And the team is to be known for short as "WA"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Wes West" to the team
      And the test's first team is to be "South Australia"
      And the test's second team is to be "New South Wales"
      And "organiser@example.com" has added the test
      And the test's first team is to be "Victoria"
      And the test's second team is to be "South Australia"
      And "organiser@example.com" has added the test
      And the test's first team is to be "New South Wales"
      And the test's second team is to be "Western Australia"
      And "organiser@example.com" has added the test
      And the competition looked at is "SA v NSW"
      And "Sam South" has beaten "Nat North" 26 to 17 in the competition
      And the competition looked at is "VIC v SA"
      And "Vic Vale" has beaten "Sam South" 26 to 17 in the competition
      And the competition looked at is "NSW v WA"
      And "Nat North" has beaten "Wes West" 26 to 17 in the competition
      When the summary of the teams of the tournament at "2026/ac/teams-tie" is asked for
      Then the second team of the summary ranked is "New South Wales"
      And the third team of the summary ranked is "South Australia"

  Rule: A tournament of many tests asks the database no more than one of few

    The teams are stood from the games of every test in use, which are asked
    for together (`read_models/competition_games.feature`).

    Scenario: Ten more tests ask nothing more
      Given the questions asked of the database for the summary of the teams of the tournament at "2026/ac/spring-tests" are counted
      And 10 more tests are added to "Spring Tests"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then the database is asked as many questions as were counted

  Rule: Only a tournament played by teams that a reader is sent to is answered

    Scenario: A Standard tournament is refused
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the summary of the teams of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicTeamSummaryOfTournament.NotPlayedByTeams"

    Scenario: An address no tournament has been found at is refused
      When the summary of the teams of the tournament at "2026/ac/winter-tests" is asked for
      Then it is refused with "PublicTeamSummaryOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the summary of the teams of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicTeamSummaryOfTournament.NoSuchTournament"
