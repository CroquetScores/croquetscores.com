@postgres
Feature: Restoring a tournament's archived team

  A manager of the tournament can restore one of its archived teams, and the
  account they are signed in to is who restored it. The tournament and the
  team are each named by their id. A tournament there is not is refused as
  `RestoreTeam.NoSuchTournament`, and what the tournament refuses, a team it
  does not have, any in an archived tournament, is the tournament's to
  refuse (`domain/tournaments/tournament/restore_team`). Only the
  tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A team restored has every player it had, which is the tournament's own
  doing and is said where the tournament is
  (`domain/tournaments/tournament/restore_team`), not again here. Restoring a
  team that is not archived records nothing.

  A forgotten account restores nothing, and is refused with
  `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has archived the team "Australia"

  Rule: A team restored is kept restored

    Scenario: The team is kept not archived
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then the team "Australia" is not archived

    Scenario: Restoring the team is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Restoring a team that is not archived is not refused
      Given "organiser@example.com" has restored the team "Australia"
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then it is not refused

    Scenario: Restoring a team that is not archived records nothing
      Given "organiser@example.com" has restored the team "Australia"
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then nothing more is recorded of the tournament

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Restoring a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Restoring a team in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then it is refused with "Tournament.Archived"

    Scenario: A team refused is still archived
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the team "Australia"
      Then the team "Australia" is archived

  Rule: Only a team in a tournament there is can be restored

    Scenario: Restoring a team in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then it is refused with "RestoreTeam.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the team "Australia"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the team "Australia"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" restores the team "Australia"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account restores nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the team "Australia"
      Then it is refused with "Account.Forgotten"
