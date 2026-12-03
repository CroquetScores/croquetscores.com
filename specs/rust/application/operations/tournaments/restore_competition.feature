@postgres
Feature: Restoring a tournament's archived competition

  A manager of the tournament can restore one of its archived competitions,
  of whatever kind, and the account they are signed in to is who restored it.
  The tournament and the competition are each named by their id. A
  tournament there is not is refused as `RestoreCompetition.NoSuchTournament`,
  and a competition written as no id could be with the id's own code. What
  the tournament refuses, a competition it does not have, a test against a
  team that is archived, a losers knockout whose knockout is archived,
  anything in an archived tournament, is the tournament's to refuse
  (`domain/tournaments/tournament/restore_competition`). A competition
  restored keeps the name it was given when it was archived. Restoring one
  that is not archived records nothing. Only the tournament's managers can:
  anybody else, a scorer among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A forgotten account restores nothing, and is refused with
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
    And "organiser@example.com" has archived the competition "Block A"

  Rule: A competition restored is kept not archived

    Scenario: The competition is kept not archived
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then the tournament's competition "Block A (1)" is not archived

    Scenario: Restoring the competition is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Restoring the competition is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Restoring the competition is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then one thing more is recorded of the tournament

    Scenario: Restoring a competition that is not archived is not refused
      Given "organiser@example.com" has restored the competition "Block A (1)"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is not refused

    Scenario: Restoring a competition that is not archived records nothing
      Given "organiser@example.com" has restored the competition "Block A (1)"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then nothing more is recorded of the tournament

  Rule: A losers knockout restored is brought into step with its knockout

    Games decided while it was archived were not carried to it, so restoring it
    puts in the losers it missed, as adding a game would have
    (`add_game.feature`). Every other losers knockout in use taking the losers
    of the same knockout is brought into step with it at the same time, and
    one still archived is left until it is restored in turn. Restoring one that
    is not archived records nothing, of the tournament or of any knockout.

    Background:
      Given the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And the tournament has the player "Chris Third"
      And the tournament has the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Main Event"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Plate"
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Bowl"
      And "organiser@example.com" has archived the competition "Plate"
      And the competition looked at is "Main Event"
      And "Sam Someone" has beaten "Alex Another" in the competition

    Scenario: Restoring it puts in the loser of a match decided while it was archived
      When the reader signed in to the account for "organiser@example.com" restores the competition "Plate (1)"
      Then the competition "Plate (1)" has "Alex Another" in its first place

    Scenario: Another losers knockout in use taking the same losers is brought into step
      When the reader signed in to the account for "organiser@example.com" restores the competition "Plate (1)"
      Then the competition "Bowl" has "Alex Another" in its first place

    Scenario: Restoring a losers knockout that is not archived brings nothing into step
      When the reader signed in to the account for "organiser@example.com" restores the competition "Bowl"
      Then the competition "Bowl" has nobody in its first place

    Scenario: A losers knockout still archived is left as it is
      Given "organiser@example.com" has archived the competition "Bowl"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Plate (1)"
      Then the competition "Bowl (1)" has nobody in its first place

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Restoring a losers knockout whose knockout is archived is refused as the tournament refuses it
      Given "organiser@example.com" has added the knockout "Main Event"
      And the losers knockout is to take the losers of "Main Event"
      And "organiser@example.com" has added the losers knockout "Plate"
      And "organiser@example.com" has archived the competition "Plate"
      And "organiser@example.com" has archived the competition "Main Event"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Plate (1)"
      Then it is refused with "Tournament.LosersKnockoutSourceArchived"

    Scenario: Restoring a test against an archived team is refused as the tournament refuses it
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the tournament has the team "Australia"
      And the tournament has the team "England"
      And the tournament has a test between its teams
      And the competition is archived
      And "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" restores the competition "AUS v ENG (1)"
      Then it is refused with "Team.Archived"

    Scenario: Restoring a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: Restoring a competition in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is refused with "Tournament.Archived"

    Scenario: A competition refused is not restored
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then the tournament's competition "Block A (1)" is archived

  Rule: Only a competition named by its id, in a tournament there is, can be restored

    Scenario: Restoring a competition in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is refused with "RestoreCompetition.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the competition "Block A (1)"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the competition "Block A (1)"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" restores the competition "Block A (1)"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" restores the competition "Block A (1)"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account restores nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the competition "Block A (1)"
      Then it is refused with "Account.Forgotten"
