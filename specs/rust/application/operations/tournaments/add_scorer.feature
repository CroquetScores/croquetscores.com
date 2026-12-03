@postgres
Feature: Making somebody a scorer of a tournament

  A manager of a tournament can make somebody a scorer of it, and the account
  they are signed in to is who did. Only the tournament's managers can:
  anybody else, a scorer among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`). The tournament is
  named by its id; one there is not is refused as `AddScorer.NoSuchTournament`.

  Whoever is made a scorer is named by their email address, taken as it is
  when somebody is made a manager (`add_manager.feature`): one that breaks an
  email address's rules is refused with `Request.Invalid` and the first rule
  it breaks, and an address with no confirmed account is refused as
  `AddScorer.NoSuchAccount`, however it came to have none. Nor does anybody
  who may not make a scorer of the tournament, or a manager of one that is
  archived, learn anything of the address: each is refused for that before
  the address is looked at. What the tournament does with a new scorer — a
  manager is not made one, and a scorer made one again records nothing — is
  the tournament's to say (`domain/tournaments/tournament/add_scorer`).

  A scorer enters scores, which the features about games say; what a scorer
  cannot do is anything else to the tournament
  (`domain/tournaments/tournament/only_managers.feature`). Nothing is emailed:
  being made a scorer changes what the account can do, and nothing about how
  it is reached.

  A forgotten account makes nobody a scorer, and is refused with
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

  Rule: Somebody made a scorer scores the tournament

    Scenario: The account made a scorer scores the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the account for "someone@example.com" scores the tournament

    Scenario: The account made a scorer does not manage the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the account for "someone@example.com" does not manage the tournament

    Scenario: A scorer made cannot change the tournament
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" archives the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: Making a scorer is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Making a scorer is recorded as done at the moment it was asked
      Given the moment "2026-09-27T08:30:00Z"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the last thing the tournament recorded happened at "2026-09-27T08:30:00.000Z"

    Scenario: An email address typed in capitals names the same account
      Given the address typed is "SOMEONE@EXAMPLE.COM"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the account for "someone@example.com" scores the tournament

    Scenario: Making a scorer of a scorer records nothing
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then nothing more is recorded of the tournament

    Scenario: Making a scorer emails nothing
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then nothing is queued to be sent

  Rule: Only an address with a confirmed account can be made a scorer

    Scenario: An address nobody has registered is refused
      Given the address typed is "nobody@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "AddScorer.NoSuchAccount"

    Scenario: An address waiting to be confirmed is refused the same way
      Given "waiting@example.com" has an account, not confirmed
      And the address typed is "waiting@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "AddScorer.NoSuchAccount"

    Scenario: An address whose account is forgotten is refused the same way
      Given the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "AddScorer.NoSuchAccount"

    Scenario: An address whose account is forgotten just after it is found is refused the same way
      Given the account for "someone@example.com" is forgotten just after it is found by its address
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "AddScorer.NoSuchAccount"

    Scenario: An address that is not one is refused for it
      Given the address typed is "someone"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Request.Invalid"
      And the first rule broken is "EmailAddress.NoAt"

    Scenario: An address that is not one is refused for the field it was typed in
      Given the address typed is "someone"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Request.Invalid"
      And it is broken for the email address

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: Making a manager a scorer is refused as the tournament refuses it
      Given the address typed is "organiser@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.AlreadyAManager"

    Scenario: A manager refused as a scorer is still a manager
      Given the address typed is "organiser@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then the account for "organiser@example.com" manages the tournament

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "other@example.com" has an account, confirmed
      When the reader signed in to the account for "other@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer cannot make another scorer
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "other@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament learns nothing of an address
      Given "other@example.com" has an account, confirmed
      And the address typed is "nobody@example.com"
      When the reader signed in to the account for "other@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who is refused makes nobody a scorer
      Given "other@example.com" has an account, confirmed
      When the reader signed in to the account for "other@example.com" makes the address typed a scorer of the tournament
      Then the account for "someone@example.com" does not score the tournament

  Rule: An archived tournament is given no scorer

    Scenario: A manager of an archived tournament is refused as the tournament refuses it
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.Archived"

    Scenario: A manager of an archived tournament learns nothing of an address
      Given the tournament has been archived
      And the address typed is "nobody@example.com"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Tournament.Archived"

  Rule: Only a tournament there is can be given a scorer

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "AddScorer.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" makes the address typed a scorer of the tournament
      Then it is refused with "Id.Malformed"

  Rule: Only an account there is can ask for this

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" makes the address typed a scorer of the tournament
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account makes nobody a scorer

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account makes the address typed a scorer of the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account makes nobody a scorer
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account makes the address typed a scorer of the tournament
      Then the account for "someone@example.com" does not score the tournament

