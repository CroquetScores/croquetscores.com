@postgres
Feature: Archiving a tournament's competition

  A manager of the tournament can archive one of its competitions, of
  whatever kind, and the account they are signed in to is who archived it.
  The tournament and the competition are each named by their id. A
  tournament there is not is refused as `ArchiveCompetition.NoSuchTournament`,
  and a competition written as no id could be with the id's own code. What
  the tournament refuses, a competition it does not have, a knockout whose
  losers a knockout in use takes, anything in an archived tournament, is the
  tournament's to refuse
  (`domain/tournaments/tournament/archive_competition`). Only the
  tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A block, a knockout or a Swiss is archived whether or not it has games,
  which are kept with it. A test with any match started is not: it is
  refused with `Tournament.TestHasGamesInUse`. What has been played in a test
  is not the tournament's to know, so the application asks its games
  (`games.feature`). An archived game counts for nothing. An archived
  competition is renamed with a number after its name, so that the name is
  free again. Archiving a competition that is archived records nothing.

  A forgotten account archives nothing, and is refused with
  `Account.Forgotten`.

  Adding players, entering them, teams, tests and their games are not yet
  operations of their own, so the scenarios make them as the tournament's
  manager would. They run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"

  Rule: A competition archived is kept archived

    Scenario: The competition is kept archived
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then the tournament's competition "Block A (1)" is archived

    Scenario: The tournament's other competitions are not archived
      Given "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then the tournament's competition "Block B" is not archived

    Scenario: Archiving the competition is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Archiving the competition is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Archiving the competition is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then one thing more is recorded of the tournament

    Scenario: Archiving an archived competition is not refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A (1)"
      Then it is not refused

    Scenario: Archiving an archived competition records nothing
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A (1)"
      Then nothing more is recorded of the tournament

  Rule: A block, a knockout or a Swiss is archived with its games

    Scenario: A block with a game is archived
      Given the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then the tournament's competition "Block A (1)" is archived

    Scenario: A knockout is archived
      Given "organiser@example.com" has added the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Main Event"
      Then the tournament's competition "Main Event (1)" is archived

    Scenario: A Swiss is archived
      Given "organiser@example.com" has added the Swiss "Swiss A"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Swiss A"
      Then the tournament's competition "Swiss A (1)" is archived

  Rule: A test with a match started is not archived

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the team has the player "Pat Player"
      And the tournament has the team "England"
      And the team has the player "Kim Keeper"
      And the tournament has a test between its teams

    Scenario: A test with no games is archived
      When the reader signed in to the account for "organiser@example.com" archives the competition "AUS v ENG"
      Then the tournament's competition "AUS v ENG (1)" is archived

    Scenario: A test with a game is refused as the tournament refuses it
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the competition "AUS v ENG"
      Then it is refused with "Tournament.TestHasGamesInUse"

    Scenario: A test refused is not archived
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the competition "AUS v ENG"
      Then the tournament's competition "AUS v ENG" is not archived

    Scenario: A test whose only game is archived is archived
      Given "Pat Player" has beaten "Kim Keeper" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the competition "AUS v ENG"
      Then the tournament's competition "AUS v ENG (1)" is archived

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Archiving a knockout whose losers a knockout takes is refused as the tournament refuses it
      Given "organiser@example.com" has added the knockout "Main Event"
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Plate"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Main Event"
      Then it is refused with "Tournament.KnockoutHasLosersKnockoutsInUse"

    Scenario: Archiving a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: Archiving a competition in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then it is refused with "Tournament.Archived"

  Rule: Only a competition named by its id, in a tournament there is, can be archived

    Scenario: Archiving a competition in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then it is refused with "ArchiveCompetition.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the competition "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the competition "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" archives the competition "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" archives the competition "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account archives nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the competition "Block A"
      Then it is refused with "Account.Forgotten"
