@postgres
Feature: The competitions of a tournament, as its managers and scorers list them

  A manager lists a tournament's competitions to put them in order, archive
  them and restore them, so a manager is answered with every competition the
  tournament has, archived ones among them, in the tournament's order: those
  in use first, lowest first, then the archived
  (`domain/tournaments/tournament/competitions`). Each is answered with its
  id, its name, its kind, a block, a knockout, a Swiss or a test, its slug,
  which is where it is found under the tournament, and whether it is
  archived.

  Each is answered with how it is played and counted as well: whether it is
  played under handicap, allows drawn results, and counts towards the world
  rankings, the most hoops a game is played to, and whether it is played as
  Advantage Golf Croquet, so that the competition dialog and the test dialog
  begin on what it is.

  Each is answered with its shape too, so that a manager can change it
  starting from what it is: what each match of a block, a Swiss or a test is
  the best of, the rounds a block is played in and the tie break it goes by,
  and how many places a knockout's draw has and what each of its rounds is
  the best of, the first round first. A knockout that takes the losers of
  another's round is answered with that knockout and round, and as not having
  its players set by hand, since they are the losers it takes.

  A test is answered with its two teams, the first first, each by its name
  and its short name, the days it starts and finishes, how many matches it
  is expected to have, and its group, if any, so that the Tests tab can say
  who meets whom, when and how. Each is answered with whether it has any
  match started, as the games say (`games.feature`), since a test that has
  keeps its teams, so that the test dialog shows them as they are rather
  than offering to change them. An archived game counts for nothing.

  A scorer lists them to find the one whose scores they are entering. An
  archived competition is set aside, and there are no scores to enter in it,
  so a scorer is answered with the competitions in use alone, in the same
  order and with the same about each.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers, an administrator, who may do whatever
  a manager may, and its scorers can ask, since nobody else has anything to do
  with its competitions: anybody else is refused with
  `Tournament.NotAManager`. A tournament there is not is refused as
  `CompetitionsOfTournament.NoSuchTournament`, and one written as no id could
  be with the id's own code. An archived tournament is answered as it was,
  since reading it is not changing it.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`,
  as it is when it asks to change the tournament.

  Players, entries, teams' players and games are not yet operations of their
  own, so the scenarios make them as the tournament's manager would. They
  run against Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every competition is answered, in the tournament's order

    Scenario: A tournament with no competitions is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then no competitions are answered

    Scenario: Every competition is answered
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered
      And the competition "Block B" is answered

    Scenario: The first competition is the lowest in the tournament's order
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has moved the competition "Block B" up
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the first competition answered is "Block B"

    Scenario: An archived competition is answered after those in use
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the first competition answered is "Block B"

    Scenario: A competition is answered with its id
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered with its id

    Scenario: An archived competition is answered as archived
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A (1)" is answered as archived

    Scenario: A competition not archived is answered as not archived
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not archived

    Scenario: A competition is answered with its slug
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered with the slug "block-a"

    Scenario Outline: A competition is answered with its kind
      Given "organiser@example.com" has added the <kind> "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Final Stage" is answered as a <kind>

      Examples:
        | kind     |
        | block    |
        | knockout |
        | Swiss    |

    Scenario: An archived tournament's competitions are answered
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not archived

  Rule: Every competition is answered with its shape

    Scenario: A block is answered with what each match is the best of
      Given the block is to be the best of 3
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as the best of 3

    Scenario: A block is answered with the rounds it is played in
      Given the block is to be played in 2 rounds
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as played in 2 rounds

    Scenario: A block is answered with the tie break it goes by
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as going by the tie break "who-beat-who"

    Scenario: A Swiss is answered with what each match is the best of
      Given the Swiss is to be the best of 3
      And "organiser@example.com" has added the Swiss "Swiss A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Swiss A" is answered as the best of 3

    Scenario: A knockout is answered with its places
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the knockout "Main Event" is answered with 8 places

    Scenario: A knockout is answered with what each round is the best of
      Given its second round is to be the best of 3
      And "organiser@example.com" has added the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the second round of the knockout "Main Event" is answered as the best of 3

    Scenario: A knockout is answered as having its players set by hand
      Given "organiser@example.com" has added the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the knockout "Main Event" is answered as having its players set by hand

    Scenario: A knockout is answered as taking nobody's losers
      Given "organiser@example.com" has added the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the knockout "Main Event" is answered as taking nobody's losers

    Scenario: A losers knockout is answered with the round whose losers it takes
      Given "organiser@example.com" has added the knockout "Main Event"
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Plate"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the knockout "Plate" is answered as taking the losers of the first round of "Main Event"

    Scenario: A losers knockout is answered as not having its players set by hand
      Given "organiser@example.com" has added the knockout "Main Event"
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Plate"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the knockout "Plate" is answered as not having its players set by hand

  Rule: Every competition is answered with how it is played and counted

    Scenario: A competition added without saying is answered as not played under handicap
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not played under handicap

    Scenario: A competition played under handicap is answered as such
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as played under handicap

    Scenario: A competition added without saying is answered as not allowing drawn results
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not allowing drawn results

    Scenario: A competition allowing drawn results is answered as such
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as allowing drawn results

    Scenario: A competition counting towards the world rankings is answered as such
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as counting towards the world rankings

    Scenario: A competition not counting towards the world rankings is answered as such
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not counting towards the world rankings

    Scenario: A competition is answered with the most hoops a game is played to
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as played to at most 26 hoops

    Scenario: A competition played to no most hoops is answered as such
      Given the competition is to be played to no most hoops
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as played to no most hoops

  Rule: Every competition is answered with whether it is Advantage

    Scenario: A competition added without saying is answered as not Advantage
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as not Advantage

    Scenario: A competition played as Advantage is answered as such
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "Block A" is answered as Advantage

  Rule: A test is answered with its teams and its days

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"

    Scenario: A test is answered as a test
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "AUS v ENG" is answered as a test

    Scenario: A test is answered with its first team
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the first team "Australia"

    Scenario: A test is answered with its second team
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the second team "England"

    Scenario: A test is answered with its first team's short name
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the first team's short name "AUS"

    Scenario: A test is answered with its second team's short name
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the second team's short name "ENG"

    Scenario: A test is answered with its first team's id
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the id of the first team "Australia"

    Scenario: A test is answered with its second team's id
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered with the id of the second team "England"

    Scenario: A test is answered with the day it starts
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-05"
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered starting on "2026-10-04"

    Scenario: A test is answered with the day it finishes
      Given the test is to start on "2026-10-04"
      And the test is to finish on "2026-10-05"
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered finishing on "2026-10-05"

    Scenario: A test is answered with the matches it is expected to have
      Given the test is to be expected to have 21 matches
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered expected to have 21 matches

    Scenario: A test is answered with what each match is the best of
      Given the test's matches are to be each the best of 3
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "AUS v ENG" is answered as the best of 3

    Scenario: A test is answered with its group
      Given the test is to be in the group "Group A"
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered in the group "Group A"

    Scenario: A test in no group is answered in none
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered in no group

    Scenario: A test with no games is answered as having none
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered as having no games

    Scenario: A test with a game is answered as having games
      Given "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered as having games

    Scenario: A test whose only game is archived is answered as having none
      Given "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the test "AUS v ENG" is answered as having no games

    Scenario: A test is answered with the slug it was added with
      Given "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then the competition "AUS v ENG" is answered with the slug "aus-v-eng"

  Rule: A scorer is answered the competitions in use alone

    Background:
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And "organiser@example.com" has added the block "Block A"

    Scenario: A scorer is answered a competition in use
      When the reader signed in to the account for "scorer@example.com" lists the competitions
      Then the competition "Block A" is answered as not archived

    Scenario: A scorer is not answered an archived competition
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "scorer@example.com" lists the competitions
      Then no competitions are answered

    Scenario: A scorer is answered the competitions in the tournament's order
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has moved the competition "Block B" up
      When the reader signed in to the account for "scorer@example.com" lists the competitions
      Then the first competition answered is "Block B"

  Rule: An administrator is answered every competition, as a manager is

    An administrator may do whatever a manager may, to every tournament, so is
    answered as a manager is, archived competitions among them.

    Background:
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      And "organiser@example.com" has added the block "Block A"

    Scenario: An administrator is answered a competition in use
      When the reader signed in to the account for "admin@example.com" lists the competitions
      Then the competition "Block A" is answered as not archived

    Scenario: An administrator is answered an archived competition
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "admin@example.com" lists the competitions
      Then the competition "Block A (1)" is answered as archived

  Rule: Only a manager or a scorer of a tournament there is can list them

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then it is refused with "CompetitionsOfTournament.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the competitions
      Then it is refused with "Id.Malformed"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the competitions
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" lists the competitions
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the competitions
      Then it is refused with "Account.Forgotten"
