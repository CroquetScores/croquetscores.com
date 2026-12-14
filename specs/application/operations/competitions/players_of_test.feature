@postgres
Feature: The players of a test, as its tournament's managers and scorers list them

  A manager or a scorer lists a test's players to choose who won a game in it
  and who lost. A test has no players entered in it: its players are its
  teams' (`domain/tournaments/competition/test_games`). So the application
  answers with the test's two teams, the first first, each with its id, its
  name and its short name, and with the players of each who are in use, in
  the team's order (`add_team_player.feature`). An archived player plays no
  game, so they are not answered. Each player is answered with their id and
  their name.

  The test is named by its id within its tournament. A competition the
  tournament does not have is refused with `Tournament.NoSuchCompetition`, and
  one that is not a test, which has no teams to answer, with
  `Tournament.NotATest`. A tournament there is not is refused as
  `PlayersOfTest.NoSuchTournament`. Its players are listed to enter its
  scores, which an archived tournament and an archived test have none of, so
  an archived tournament is refused with `Tournament.Archived` and an archived
  test with `Tournament.CompetitionArchived`, as entering a score in either
  is.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers and scorers can ask, since a scorer
  enters a test's scores as a manager does: anybody else is refused with
  `Tournament.NotAManagerOrScorer`.

  Who asks is asked of the tournament before the test is looked for, and
  whether the tournament is archived before the test's id is read, so that a
  reader with no part in the tournament learns nothing of which competitions
  it has. An id written as no id could be is refused with `Id.Malformed`, and
  an archived competition is refused as archived whether it is a test or not.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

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
    And "organiser@example.com" has added the player "Kim Keeper" to the team
    And "organiser@example.com" has added the test

  Rule: The test's two teams are answered, the first first

    Scenario: The first team answered is the test's first team
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the first team of the test answered is "Australia"

    Scenario: The second team answered is the test's second team
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the second team of the test answered is "England"

    Scenario: A team is answered with its id
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Australia" is answered with its id

    Scenario: A team is answered with its short name
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Australia" is answered known for short as "AUS"

    Scenario: A team not in the test is not answered
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Scotland" is not answered

    Scenario: The teams are answered as the test has them, not as the tournament orders them
      Given the test's first team is to be "Scotland"
      And the test's second team is to be "Australia"
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "SCO v AUS"
      Then the first team of the test answered is "Scotland"

  Rule: Each team is answered with its players in use, in the team's order

    Scenario: A team is answered with a player of its own
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "England" is answered with the player "Chris Third"

    Scenario: A player is answered with their id
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "England" is answered with the id of its player "Chris Third"

    Scenario: A team is not answered with another team's player
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Australia" is not answered with the player "Chris Third"

    Scenario: A team's players are answered in the team's order
      Given the team looked at is "Australia"
      And "organiser@example.com" has moved the team's player "Alex Another" up
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the first player of the test's team "Australia" answered is "Alex Another"

    Scenario: The player after a team's first is answered after them
      Given the team looked at is "Australia"
      And "organiser@example.com" has moved the team's player "Alex Another" up
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the second player of the test's team "Australia" answered is "Sam Someone"

    Scenario: An archived player is not answered
      Given the team looked at is "Australia"
      And "organiser@example.com" has archived the team's player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Australia" is not answered with the player "Alex Another"

    Scenario: The players in use of a team with an archived player are answered
      Given the team looked at is "Australia"
      And "organiser@example.com" has archived the team's player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "Australia" is answered with the player "Sam Someone"

    Scenario: A player added after the test was added is answered
      Given the team looked at is "England"
      And "organiser@example.com" has added the player "Pat Fourth" to the team
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "England" is answered with the player "Pat Fourth"

  Rule: Only a manager or a scorer of a tournament there is can list the players of a test it has

    Scenario: A scorer of the tournament is answered
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" lists the players of the test "AUS v ENG"
      Then the test's team "England" is answered with the player "Chris Third"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in the tournament is refused before the test is looked for
      Given "someone@example.com" has an account, confirmed
      And the competition asked about is one the tournament does not have
      When the reader signed in to the account for "someone@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: A competition that is not a test is refused
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "Block A"
      Then it is refused with "Tournament.NotATest"

    Scenario: A test written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "PlayersOfTest.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" lists the players of the test "AUS v ENG"
      Then it is refused with "Id.Malformed"

    Scenario: A reader with no part in the tournament is refused before the test's id is read
      Given "someone@example.com" has an account, confirmed
      And the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "someone@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.NotAManagerOrScorer"

  Rule: Only a test in use, in a tournament in use, has its players listed

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before the test is looked for
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before the test's id is read
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived test is refused
      Given "organiser@example.com" has archived the competition "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "AUS v ENG (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived competition that is not a test is refused as archived
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the players of the test "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: A scorer of an archived tournament is refused as its manager is
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "scorer@example.com" lists the players of the test "AUS v ENG"
      Then it is refused with "Tournament.Archived"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the players of the test "AUS v ENG"
      Then it is refused with "Account.Forgotten"
