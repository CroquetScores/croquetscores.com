@postgres
Feature: Making somebody a manager of a tournament

  A manager of a tournament can make somebody else one, and the account they
  are signed in to is who did. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`). The tournament is
  named by its id; one there is not is refused as
  `AddManager.NoSuchTournament`.

  Whoever is made a manager is named by their email address, since that is
  what the manager asking knows of them. It is taken as an email address is
  wherever one is typed, and one that breaks an email address's rules is
  refused with `Request.Invalid` and the first rule it breaks. An address with
  no confirmed account is refused as `AddManager.NoSuchAccount`, whether
  nobody has registered it, it is waiting to be confirmed, or its account has
  been forgotten, so that the manager learns no more about somebody else's
  address than that it cannot be made a manager. Nor does anybody who may not
  make a manager of the tournament, or a manager of one that is archived:
  each is refused for that before the address is looked at, whatever it is.
  What the tournament does
  with a new manager — a scorer made one is no longer a scorer, and a manager
  made one again records nothing — is the tournament's to say
  (`domain/tournaments/tournament/add_manager`).

  Nothing is emailed: being made a manager changes what the account can do,
  and nothing about how it is reached.

  A forgotten account makes nobody a manager, and is refused with
  `Account.Forgotten`.

  These scenarios have the address typed as "someone@example.com" unless they
  say otherwise. They run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "someone@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Somebody made a manager manages the tournament

    Scenario: The account made a manager manages the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then the account for "someone@example.com" manages the tournament

    Scenario: A manager made can change the tournament
      Given "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "someone@example.com" archives the tournament
      Then the tournament is archived

    Scenario: Making a manager is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Making a manager is recorded as done at the moment it was asked
      Given the moment "2026-09-27T08:30:00Z"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then the last thing the tournament recorded happened at "2026-09-27T08:30:00.000Z"

    Scenario: An email address typed in capitals names the same account
      Given the address typed is "SOMEONE@EXAMPLE.COM"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then the account for "someone@example.com" manages the tournament

    Scenario: A scorer made a manager is no longer a scorer
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then the account for "someone@example.com" does not score the tournament

    Scenario: Making a manager of a manager records nothing
      Given "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then nothing more is recorded of the tournament

    Scenario: Making a manager emails nothing
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then nothing is queued to be sent

  Rule: Only an address with a confirmed account can be made a manager

    Scenario: An address nobody has registered is refused
      Given the address typed is "nobody@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "AddManager.NoSuchAccount"

    Scenario: An address waiting to be confirmed is refused the same way
      Given "waiting@example.com" has an account, not confirmed
      And the address typed is "waiting@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "AddManager.NoSuchAccount"

    Scenario: An address whose account is forgotten is refused the same way
      Given the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "AddManager.NoSuchAccount"

    Scenario: An address whose account is forgotten just after it is found is refused the same way
      Given the account for "someone@example.com" is forgotten just after it is found by its address
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "AddManager.NoSuchAccount"

    Scenario: An address that is not one is refused for it
      Given the address typed is "someone"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Request.Invalid"
      And the first rule broken is "EmailAddress.NoAt"

    Scenario: An address that is not one is refused for the field it was typed in
      Given the address typed is "someone"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Request.Invalid"
      And it is broken for the email address

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "other@example.com" has an account, confirmed
      When the reader signed in to the account for "other@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer cannot make themselves a manager
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament learns nothing of an address
      Given "other@example.com" has an account, confirmed
      And the address typed is "nobody@example.com"
      When the reader signed in to the account for "other@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who is refused makes nobody a manager
      Given "other@example.com" has an account, confirmed
      When the reader signed in to the account for "other@example.com" makes the address typed a manager of the tournament
      Then the account for "someone@example.com" does not manage the tournament

  Rule: An archived tournament is given no manager

    Scenario: A manager of an archived tournament is refused as the tournament refuses it
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Tournament.Archived"

    Scenario: A manager of an archived tournament learns nothing of an address
      Given the tournament has been archived
      And the address typed is "nobody@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Tournament.Archived"

  Rule: Only a tournament there is can be given a manager

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "AddManager.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a manager of the tournament
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account makes nobody a manager

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account makes the address typed a manager of the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account makes nobody a manager
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account makes the address typed a manager of the tournament
      Then the account for "someone@example.com" does not manage the tournament

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" makes the address typed a manager of the tournament
      Then it is refused with "Id.Malformed"
