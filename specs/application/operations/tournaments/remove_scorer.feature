@postgres
Feature: Taking somebody off a tournament's scorers

  A manager of a tournament can take any scorer off it, and the account they
  are signed in to is who did. Only the tournament's managers can, and an
  administrator, who is let through as one of them: anybody else, a scorer
  among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`), once the tournament
  is found and before the account named is read. The tournament is named by
  its id; one there is not is refused as `RemoveScorer.NoSuchTournament`.
  Nobody is taken off an archived tournament, which is refused as the
  tournament refuses it.

  The scorer taken off is named by their account's id, as a manager taken off
  is (`remove_manager.feature`), and one written as no account's id is
  refused. Taking off an account that does not score the tournament records
  nothing (`domain/tournaments/tournament/remove_scorer`).

  A forgotten account takes nobody off, and is refused with
  `Account.Forgotten`.

  These scenarios have the account named as the one for
  "someone@example.com" unless they say otherwise. They run against Postgres,
  with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "someone@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "someone@example.com" has been made a scorer of the tournament

  Rule: Somebody taken off the scorers no longer scores the tournament

    Scenario: The account taken off no longer scores the tournament
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then the account for "someone@example.com" does not score the tournament

    Scenario: The other scorers still score the tournament
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then the account for "other@example.com" scores the tournament

    Scenario: Taking a scorer off is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Taking a scorer off is recorded as done at the moment it was asked
      Given the moment "2026-09-27T08:30:00Z"
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then the last thing the tournament recorded happened at "2026-09-27T08:30:00.000Z"

    Scenario: Taking off an account that does not score records nothing
      Given "someone@example.com" has been taken off the scorers of the tournament
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then nothing more is recorded of the tournament

    Scenario: Taking a scorer made a manager off the scorers records nothing
      Given "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then nothing more is recorded of the tournament

    Scenario: Taking a scorer off emails nothing
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then nothing is queued to be sent

    Scenario: An account named as no account's id is refused
      Given the account named is written as "account/nothing"
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: An administrator is let through as a manager
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" takes the account named off the scorers of the tournament
      Then the account for "someone@example.com" does not score the tournament

    Scenario: A scorer cannot take themselves off
      When the reader signed in to the account for "someone@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament is refused
      Given "other@example.com" has an account, confirmed
      When the reader signed in to the account for "other@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament is refused before the account named is read
      Given "other@example.com" has an account, confirmed
      And the account named is written as "account/nothing"
      When the reader signed in to the account for "other@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who is refused takes nobody off
      When the reader signed in to the account for "someone@example.com" takes the account named off the scorers of the tournament
      Then the account for "someone@example.com" scores the tournament

  Rule: Nobody is taken off an archived tournament

    Scenario: Taking a scorer off an archived tournament is refused as the tournament refuses it
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Tournament.Archived"

    Scenario: A scorer of an archived tournament is still a scorer
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then the account for "someone@example.com" scores the tournament

  Rule: Only a tournament there is can have a scorer taken off

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "RemoveScorer.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" takes the account named off the scorers of the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only an account there is can ask for this

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" takes the account named off the scorers of the tournament
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account takes nobody off

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account takes the account named off the scorers of the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account takes nobody off
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account takes the account named off the scorers of the tournament
      Then the account for "someone@example.com" scores the tournament
