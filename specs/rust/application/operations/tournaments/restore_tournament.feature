@postgres
Feature: Restoring an archived tournament

  A manager of the tournament can restore it once it is archived, and the
  account they are signed in to is who restored it. The tournament is named by
  its id; one there is not is refused as `RestoreTournament.NoSuchTournament`.
  Only the tournament's managers can: anybody else, a scorer among them, is
  refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  What restoring does is the tournament's to say
  (`domain/tournaments/tournament/restore`). Restoring one that is not
  archived records nothing. A forgotten account restores nothing, and is
  refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A tournament restored is kept not archived

    Scenario: The tournament is kept not archived
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then the tournament is not archived

    Scenario: Restoring the tournament is recorded as done by whoever asked
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Restoring the tournament is recorded as done at the moment it was asked
      Given the tournament has been archived
      And the moment "2026-09-27T08:30:00Z"
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then the last thing the tournament recorded happened at "2026-09-27T08:30:00.000Z"

    Scenario: Restoring the tournament is recorded as done by whichever manager asked
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the tournament has been archived
      When the reader signed in to the account for "someone@example.com" restores the tournament
      Then the last thing the tournament recorded was caused by the account for "someone@example.com"

    Scenario: Restoring a tournament that is not archived records nothing
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is can be restored

    Scenario: Restoring a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then it is refused with "RestoreTournament.NoSuchTournament"

    Scenario: Restoring a tournament there is not keeps nothing
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then nothing is kept of the tournament asked about

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      And the tournament has been archived
      When the reader signed in to the account for "someone@example.com" restores the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the tournament has been archived
      When the reader signed in to the account for "scorer@example.com" restores the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who is refused restores nothing
      Given "someone@example.com" has an account, confirmed
      And the tournament has been archived
      When the reader signed in to the account for "someone@example.com" restores the tournament
      Then the tournament is archived

  Rule: A forgotten account restores nothing

    Scenario: A forgotten account is refused
      Given the tournament has been archived
      And the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account leaves the tournament archived
      Given the tournament has been archived
      And the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the tournament
      Then the tournament is archived

    Scenario: An account written as no account's id is refused
      Given the tournament has been archived
      When the reader signed in to the account written as "account/nothing" restores the tournament
      Then it is refused with "Id.Malformed"
