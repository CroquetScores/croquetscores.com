@postgres
Feature: Archiving a tournament

  A manager of the tournament can archive it, and the account they are signed
  in to is who archived it. The tournament is named by its id; one there is
  not is refused as `ArchiveTournament.NoSuchTournament`. Only the
  tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  What archiving does is the tournament's to say
  (`domain/tournaments/tournament/archive`): it is kept, and set aside.
  Archiving one that is archived records nothing. A forgotten account archives
  nothing, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the sport "ac"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A tournament archived is kept archived

    Scenario: The tournament is kept archived
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then the tournament is archived

    Scenario: Archiving the tournament is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Archiving the tournament is recorded as done at the moment it was asked
      Given the moment "2026-09-27T08:30:00Z"
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then the last thing the tournament recorded happened at "2026-09-27T08:30:00.000Z"

    Scenario: Archiving the tournament is recorded as done by whichever manager asked
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "someone@example.com" archives the tournament
      Then the last thing the tournament recorded was caused by the account for "someone@example.com"

    Scenario: An archived tournament is still found where it was
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then the tournament is found at "2026/ac/spring-open"

    Scenario: Archiving an archived tournament records nothing
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then nothing more is recorded of the tournament

  Rule: Only a tournament there is can be archived

    Scenario: Archiving a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then it is refused with "ArchiveTournament.NoSuchTournament"

    Scenario: Archiving a tournament there is not keeps nothing
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then nothing is kept of the tournament asked about

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" archives the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who is refused archives nothing
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the tournament
      Then the tournament is not archived

  Rule: A forgotten account archives nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account leaves the tournament as it was
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the tournament
      Then the tournament is not archived

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" archives the tournament
      Then it is refused with "Id.Malformed"
