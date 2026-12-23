@postgres
Feature: Adding a test to a tournament

  A manager of a tournament played by teams can add a test to it, and the
  account the reader is signed in to is who added it. The test is given a new
  id, and the answer is that id. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`.

  A test is asked for by its two teams, each named by its id, the days it
  starts and finishes, how many matches it is expected to have, what each
  match is the best of, and the group it is in, if any. Each is asked its own
  rules on the way in, and a request that breaks one is refused with
  `Request.Invalid` and the first rule it breaks. A team not chosen is refused
  with `AddTest.FirstTeamMissing` or `AddTest.SecondTeamMissing`, and a day
  that cannot be read as one with `ReadOnlyDate.Unreadable`: a day the
  calendar has not got, as 30 February, among them, rather than being taken
  for the day it would run on to. What the tournament asks of a test, two
  different teams, both its own and in use, days within its own, and that it
  is played by teams, is the tournament's to refuse
  (`domain/tournaments/tournament/add_test/add_test.feature`), and so are its
  name and its slug. How it is played and counted may be said as a block's
  is.

  A test is a competition, but a competition's stream begins with the first
  thing done to it, so nothing is kept of a test besides the tournament's
  until its first game is added.

  The tournament is named by its id: one there is not is refused as
  `AddTest.NoSuchTournament`, and one written as no id could be with the id's
  own code, as a team is. A team's id is read as it was sent: one with spaces
  about it is no team's. A forgotten account adds nothing, and is refused with
  `Account.Forgotten`.

  The tournament starts on 3 October 2026 and finishes on 5 October 2026. The
  test is between Australia and England, starts and finishes on the
  tournament's first day, is expected to have 1 match, each the best of 1,
  and is in no group, unless the scenario says otherwise. The scenarios run
  against Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the team "England"

  Rule: A sound test is added and kept

    Scenario: The test is one of the tournament's competitions
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament's competition "AUS v ENG" is a test

    Scenario: The answer is the test's id
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is answered with the id of the tournament's competition "AUS v ENG"

    Scenario: The test is between the teams it was asked to be
      Given the test's first team is to be "England"
      And the test's second team is to be "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament's competition "ENG v AUS" is a test

    Scenario: The test starts on the day it was asked to
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-05"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the test "AUS v ENG" starts on "2026-10-04"

    Scenario: The test finishes on the day it was asked to
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-05"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the test "AUS v ENG" finishes on "2026-10-05"

    Scenario: The test is expected to have the matches it was asked to
      Given the test is to be expected to have 21 matches
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the test "AUS v ENG" is expected to have 21 matches

    Scenario: Each of the test's matches is the best of what it was asked to be
      Given the test's matches are to be each the best of 2
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament's competition "AUS v ENG" is the best of 2

    Scenario: The test is in the group it was asked to be in
      Given the test is to be in the group "Group A"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the test "AUS v ENG" is in the group "Group A"

    Scenario: A group of nothing but spaces is no group
      Given the test is to be in the group "   "
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the test "AUS v ENG" is in no group

    Scenario: The test is given its slug by the tournament
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament's competition "AUS v ENG" has the slug "aus-v-eng"

    Scenario: A test asked to be played under handicap is
      Given the competition is to be played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament's competition "AUS v ENG" is played under handicap

    Scenario: The test begins with nothing done to it
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the competition "AUS v ENG" has had nothing done to it

    Scenario: Adding the test is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Adding the test is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Adding the test is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then one thing more is recorded of the tournament

  Rule: Each value must break none of its own rules

    Scenario: A test with no first team is refused
      Given the test is to have no first team
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddTest.FirstTeamMissing"

    Scenario: The rule a missing first team breaks is about the first team
      Given the test is to have no first team
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "AddTest.FirstTeamMissing"
      And that rule is about the test's first team

    Scenario: A test with no second team is refused
      Given the test is to have no second team
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddTest.SecondTeamMissing"

    Scenario: The rule a missing second team breaks is about the second team
      Given the test is to have no second team
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "AddTest.SecondTeamMissing"
      And that rule is about the test's second team

    Scenario: A team of nothing but spaces is not chosen
      Given the test's second team is to be written as "   "
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddTest.SecondTeamMissing"

    Scenario Outline: A day that cannot be read is refused
      Given the test is to <when> on "<day>"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ReadOnlyDate.Unreadable"

      Examples:
        | when   | day        |
        | start  | soon       |
        | finish | later      |
        | start  | 2026-02-30 |
        | finish | 2026-09-31 |

    Scenario: The rule a start that cannot be read breaks is about the start
      Given the test is to start on "soon"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "ReadOnlyDate.Unreadable"
      And that rule is about the day the test starts

    Scenario: The rule a finish that cannot be read breaks is about the finish
      Given the test is to finish on "later"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "ReadOnlyDate.Unreadable"
      And that rule is about the day the test finishes

    Scenario: Expected matches of none are refused
      Given the test is to be expected to have 0 matches
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ExpectedMatches.TooSmall"

    Scenario: The rule expected matches break is about the expected matches
      Given the test is to be expected to have 0 matches
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "ExpectedMatches.TooSmall"
      And that rule is about how many matches the test is expected to have

    Scenario: A best-of of none is refused
      Given the test's matches are to be each the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: The rule a best-of breaks is about the best-of
      Given the test's matches are to be each the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "BestOf.TooSmall"
      And that rule is about what each match is the best of

    Scenario: A group too long is refused
      Given the test is to be in a group of 255 characters
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TestGroup.TooLong"

    Scenario: The rule a group breaks is about the group
      Given the test is to be in a group of 255 characters
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "TestGroup.TooLong"
      And that rule is about the test's group

    Scenario: Every rule broken is named
      Given the test is to have no first team
      And the test is to be in a group of 255 characters
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the first rule broken is "AddTest.FirstTeamMissing"
      And the next rule broken is "TestGroup.TooLong"

    Scenario: A test that breaks a rule is not added
      Given the test is to have no first team
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament has no competitions

  Rule: What the tournament asks of its tests is the tournament's to refuse

    Scenario: A test between a team and itself is refused as the tournament refuses it
      Given the test's second team is to be "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.TestAgainstItself"

    Scenario: A test with an archived team is refused as the tournament refuses it
      Given "organiser@example.com" has archived the team "England"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Team.Archived"

    Scenario: A test with a team the tournament does not have is refused as the tournament refuses it
      Given the test's second team is to be one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: A team written as no team's id is refused
      Given the test's second team is to be written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Id.Malformed"

    Scenario: A team's id with spaces about it is refused
      Given the test's second team is to be "England" with spaces about its id
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Id.WrongKind"

    Scenario: A test that starts before the tournament is refused as the tournament refuses it
      Given the test is to start on "2026-10-02"
      And the test is to finish on "2026-10-03"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.TestStartsBeforeTournament"

    Scenario: A test that finishes after the tournament is refused as the tournament refuses it
      Given the test is to start on "2026-10-05"
      And the test is to finish on "2026-10-06"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.TestFinishesAfterTournament"

    Scenario: A test that finishes before it starts is refused as the tournament refuses it
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-03"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.TestFinishesBeforeStarts"

    Scenario: Adding a test to an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.Archived"

    Scenario: A test refused is not added
      Given the test's second team is to be "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then the tournament has no competitions

  Rule: Only a tournament played by teams has tests

    Scenario: Adding a test to a tournament not played by teams is refused as the tournament refuses it
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Tournament.NotPlayedByTeams"

  Rule: Only a tournament there is, named by its id, can have a test added

    Scenario: Adding a test to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "AddTest.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the test
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the test
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the test
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the test
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account adds nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the test
      Then it is refused with "Account.Forgotten"
