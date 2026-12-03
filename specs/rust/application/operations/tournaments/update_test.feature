@postgres
Feature: Changing what a tournament's test is

  A manager of the tournament can correct one of its tests, and the account
  the reader is signed in to is who corrected it. Only the tournament's
  managers can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`.

  An update says the test again: its two teams, the days it starts and
  finishes, how many matches it is expected to have, what each is the best of,
  and its group. Each is asked its own rules on the way in, as when a test is
  added (`add_test.feature`), and a request that breaks one is refused with
  `Request.Invalid` and the first rule it breaks. A team not chosen is refused
  with `UpdateTest.FirstTeamMissing` or `UpdateTest.SecondTeamMissing`. What
  the tournament asks of a test, a test there is and in use, two different
  teams of its own, and days within its own, is the tournament's to refuse
  (`domain/tournaments/tournament/update_test/update_test.feature`). A test
  is named for its teams, so a test given another team is called for it, and
  keeps its slug. An update that changes nothing records nothing. An update
  may say how it is played and counted, as a block's may.

  What has been played in the test bounds what it can be changed to, and the
  tournament does not know what has been played, so the application asks its
  games (`games.feature`). Once a test has a game in use, its teams are fixed,
  it is expected to have no fewer matches than have started, and each match
  is the best of no fewer games than any two players have played. An archived
  game counts for none of these. Whether it may be switched to or from
  Advantage turns on whether it has any game kept, archived or not.

  The tournament and the test are named by their ids. A tournament there is
  not is refused as `UpdateTest.NoSuchTournament`, a competition it does not
  have with `Tournament.NoSuchCompetition`, and an id written as no id could
  be with the id's own code. Only a tournament played by teams has tests, and
  it has no other kind of competition, so every competition it has is a test.
  A forgotten account changes nothing, and is refused with
  `Account.Forgotten`.

  The tournament starts on 3 October 2026 and finishes on 5 October 2026. The
  test is between Australia and England, starts and finishes on the
  tournament's first day, is expected to have 1 match, each the best of 1, and
  is in no group. An update says it again as it is, but for what the scenario
  says it changes. Games are not yet operations of their own, so the
  scenarios make them as the tournament's manager would. They run against
  Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team
    And "organiser@example.com" has added the player "Alex Another" to the team
    And "organiser@example.com" has added the team "England"
    And "organiser@example.com" has added the player "Chris Third" to the team
    And "organiser@example.com" has added the team "Scotland"
    And "organiser@example.com" has added the test

  Rule: A sound update is kept

    Scenario: The test is between the second team it was updated to have
      Given the update makes the test's second team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v SCO" is a test

    Scenario: The test is between the first team it was updated to have
      Given the update makes the test's first team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "SCO v ENG" is a test

    Scenario: A test given another team keeps its slug
      Given the update makes the test's second team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v SCO" has the slug "aus-v-eng"

    Scenario: The test starts on the day it was updated to
      Given the update makes the test start on "2026-10-04"
      And the update makes the test finish on "2026-10-05"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" starts on "2026-10-04"

    Scenario: The test finishes on the day it was updated to
      Given the update makes the test finish on "2026-10-05"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" finishes on "2026-10-05"

    Scenario: The test is expected to have the matches it was updated to
      Given the update makes the test expected to have 21 matches
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is expected to have 21 matches

    Scenario: Each of the test's matches is the best of what it was updated to
      Given the update makes the competition the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is the best of 3

    Scenario: The test is in the group it was updated to
      Given the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is in the group "Group A"

    Scenario: A test taken out of its group is in none
      Given the update puts the test in the group "Group A"
      And "organiser@example.com" has updated the test "AUS v ENG"
      And the update takes the test out of its group
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is in no group

    Scenario: Updating the test is recorded as done by whoever asked
      Given the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Updating the test is recorded as happening when it was asked for
      Given the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Updating the test is the one thing recorded
      Given the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then one thing more is recorded of the tournament

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then nothing more is recorded of the tournament

    Scenario: A test updated to be played under handicap is
      Given the update says the competition is played under handicap
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is played under handicap

    Scenario: An update that says no rules leaves the test played as it was
      Given the update says the competition is played under handicap
      And "organiser@example.com" has updated the test "AUS v ENG"
      And the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is played under handicap

  Rule: Each value must break none of its own rules

    Scenario: A test with no first team is refused
      Given the update leaves the test no first team
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "UpdateTest.FirstTeamMissing"

    Scenario: The rule a missing first team breaks is about the first team
      Given the update leaves the test no first team
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the first rule broken is "UpdateTest.FirstTeamMissing"
      And that rule is about the test's first team

    Scenario: A test with no second team is refused
      Given the update leaves the test no second team
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "UpdateTest.SecondTeamMissing"

    Scenario: A day that cannot be read is refused
      Given the update makes the test start on "2026-02-30"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ReadOnlyDate.Unreadable"

    Scenario: The rule a start that cannot be read breaks is about the start
      Given the update makes the test start on "soon"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the first rule broken is "ReadOnlyDate.Unreadable"
      And that rule is about the day the test starts

    Scenario: Expected matches of none are refused
      Given the update makes the test expected to have 0 matches
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ExpectedMatches.TooSmall"

    Scenario: A best-of of none is refused
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: The rule a best-of breaks is about the best-of
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the first rule broken is "BestOf.TooSmall"
      And that rule is about what each match is the best of

    Scenario: A group too long is refused
      Given the update puts the test in a group of 255 characters
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TestGroup.TooLong"

    Scenario: An update that breaks a rule changes nothing
      Given the update leaves the test no first team
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then nothing more is recorded of the tournament

  Rule: A test with a game in use keeps its teams

    Background:
      Given the competition looked at is "AUS v ENG"

    Scenario: Giving a test with a game another second team is refused as the tournament refuses it
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the update makes the test's second team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.TestHasGames"

    Scenario: Giving a test with a game another first team is refused as the tournament refuses it
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the update makes the test's first team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.TestHasGames"

    Scenario: A test with a game can be given a group
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the update puts the test in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is in the group "Group A"

    Scenario: A test whose only game is archived can be given another team
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the last game is archived
      And the update makes the test's second team "Scotland"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v SCO" is a test

  Rule: A test is expected to have no fewer matches than have started

    Background:
      Given the update makes the test expected to have 21 matches
      And "organiser@example.com" has updated the test "AUS v ENG"
      And the competition looked at is "AUS v ENG"
      And "Sam Someone" has beaten "Chris Third" in the competition
      And "Alex Another" has beaten "Chris Third" in the competition

    Scenario: Expected matches fewer than the matches started are refused as the tournament refuses them
      Given the update makes the test expected to have 1 matches
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.ExpectedMatchesBelowStarted"

    Scenario: Expected matches as many as the matches started are kept
      Given the update makes the test expected to have 2 matches
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is expected to have 2 matches

    Scenario: A match whose only game is archived has not started
      Given the last game is archived
      And the update makes the test expected to have 1 matches
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the test "AUS v ENG" is expected to have 1 matches

  Rule: Each match is the best of no fewer games than any two players have played

    Background:
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      And the competition looked at is "AUS v ENG"
      And "Sam Someone" has beaten "Chris Third" in the competition
      And "Chris Third" has beaten "Sam Someone" in the competition

    Scenario: A best-of fewer than the most games played is refused as the tournament refuses it
      Given the update makes the competition the best of 1
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.BestOfBelowGamesPlayed"

    Scenario: A best-of as many as the most games played is kept
      Given the update makes the competition the best of 2
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is the best of 2

    Scenario: An archived game does not count towards the most games played
      Given the last game is archived
      And the update makes the competition the best of 1
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is the best of 1

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: A test between a team and itself is refused as the tournament refuses it
      Given the update makes the test's second team "Australia"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.TestAgainstItself"

    Scenario: A test that finishes after the tournament is refused as the tournament refuses it
      Given the update makes the test finish on "2026-10-06"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.TestFinishesAfterTournament"

    Scenario: Updating an archived test is refused as the tournament refuses it
      Given the competition looked at is "AUS v ENG"
      And the competition is archived
      And the competition asked about is the one looked at
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Updating a test of an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.Archived"

    Scenario: Updating a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An update refused changes nothing
      Given the update makes the test's second team "Australia"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is, and a test and teams written as ids, can be asked about

    Scenario: Updating a test in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "UpdateTest.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

    Scenario: A test written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

    Scenario: A team written as no team's id is refused
      Given the update makes the test's second team one written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" updates the test "AUS v ENG"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" updates the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account updates the test "AUS v ENG"
      Then it is refused with "Account.Forgotten"

  Rule: A test with any game kept is not switched to or from Advantage

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Golf Tests"
      And "organiser@example.com" has added the team "Wales"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has added the team "Ireland"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And the test's first team is to be "Wales"
      And the test's second team is to be "Ireland"
      And "organiser@example.com" has added the test
      And the competition looked at is "WAL v IRE"

    Scenario: A test with a game is not switched to Advantage
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the test "WAL v IRE"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A test whose only game is archived is not switched to Advantage
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the test "WAL v IRE"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A test with no game is switched to Advantage
      Given the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the test "WAL v IRE"
      Then the tournament's competition "WAL v IRE" is Advantage

    Scenario: An Advantage test with a game is not switched from Advantage
      Given the update says the competition is Advantage
      And "organiser@example.com" has updated the test "WAL v IRE"
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the update says the competition is not Advantage
      When the reader signed in to the account for "organiser@example.com" updates the test "WAL v IRE"
      Then it is refused with "Tournament.AdvantageHasGames"
