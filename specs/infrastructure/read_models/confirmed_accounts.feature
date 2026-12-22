@postgres
Feature: The accounts somebody has shown are theirs

  Every page asks whether the account of the reader signed in has a password
  (`signed_in_account.feature`), and cannot replay the account's events to find
  out, since they include every time its owner signed in. So a read model keeps
  the answer: a row for each account that is confirmed, saying whether it has a
  password.

  An account has a row once it is confirmed, or if it was brought over by the
  import, which confirmed it already. One not yet confirmed has none, and one
  that is forgotten has had its row taken away. The names of accounts are not
  asked instead (`read_models/account_names.feature`), since an account's events can name it
  without its having been confirmed.

  Only that there is a password is kept, and never its hash. Which roles an
  account holds is not kept here either, since that is kept already
  (`read_models/accounts_by_role.feature`).

  The row says when it was last changed, as every read model's does, and never
  later than now. A password chosen in place of another changes nothing the row
  says, so it does not move the moment.

  It is made again from the events, emptied and then handed each account's
  events in turn, and projecting the same events twice changes nothing.

  Background:
    Given the moment "2026-09-19T10:00:00Z"
    And an account for "someone@example.com" is registered

  Rule: A confirmed account is found, with whether it has a password

    Scenario: An account confirmed with a password is found with one
      Given the account for "someone@example.com" confirms its address with a password
      When the account for "someone@example.com" is looked for among those confirmed
      Then it is found with a password

    Scenario: An account confirmed with no password is found with none
      Given the account for "someone@example.com" confirms its address with no password
      When the account for "someone@example.com" is looked for among those confirmed
      Then it is found with no password

    Scenario: An account given its first password is found with one
      Given the account for "someone@example.com" confirms its address with no password
      And the account for "someone@example.com" is given a password
      When the account for "someone@example.com" is looked for among those confirmed
      Then it is found with a password

    Scenario: An account brought over by the import is found with a password
      Given an account for "old@example.com" is brought over by the import
      When the account for "old@example.com" is looked for among those confirmed
      Then it is found with a password

  Rule: An account that is not confirmed, or is forgotten, is not found

    Scenario: An account that is not confirmed is not found
      When the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed

    Scenario: A forgotten account is not found
      Given the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed

    Scenario: A forgotten account leaves another account found
      Given the account for "someone@example.com" confirms its address
      And an account for "other@example.com" is registered
      And the account for "other@example.com" confirms its address with a password
      And the account for "someone@example.com" is forgotten
      When the account for "other@example.com" is looked for among those confirmed
      Then it is found with a password

  Rule: The row says when it was last changed

    Scenario: Confirming an account gives the row its moment
      Given the account for "someone@example.com" confirms its address
      Then the confirmed row of the account for "someone@example.com" was last changed at "2026-09-19T10:00:00Z"

    Scenario: A first password moves the row's moment
      Given the account for "someone@example.com" confirms its address with no password
      And the moment "2026-09-20T10:00:00Z"
      And the account for "someone@example.com" is given a password
      Then the confirmed row of the account for "someone@example.com" was last changed at "2026-09-20T10:00:00Z"

    Scenario: A password chosen in place of another leaves the row's moment
      Given the account for "someone@example.com" confirms its address with a password
      And the moment "2026-09-20T10:00:00Z"
      And the account for "someone@example.com" is given a password
      Then the confirmed row of the account for "someone@example.com" was last changed at "2026-09-19T10:00:00Z"

    Scenario: An account confirmed at a moment yet to come was last changed no later than now
      Given the moment "2999-01-01T00:00:00Z"
      And the account for "someone@example.com" confirms its address
      Then the confirmed row of the account for "someone@example.com" was last changed no later than now

  Rule: Projecting the same events twice changes nothing, and a rebuild makes the same table

    Scenario: Events projected twice leave the same rows
      Given the account for "someone@example.com" confirms its address with no password
      And the account for "someone@example.com" is given a password
      And the rows of the table of confirmed accounts are noted
      When its events are projected into the table of confirmed accounts again
      Then the rows of the table of confirmed accounts are as they were noted

    Scenario: A rebuild handed no events finds no account
      Given the account for "someone@example.com" confirms its address
      When the read model of confirmed accounts is rebuilt from no events
      And the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed

    Scenario: Making it again gives the same rows
      Given the account for "someone@example.com" confirms its address with no password
      And the account for "someone@example.com" is given a password
      And the rows of the table of confirmed accounts are noted
      When the read model of confirmed accounts is rebuilt from the events
      Then the rows of the table of confirmed accounts are as they were noted

    Scenario: A forgotten account is not brought back by making it again
      Given the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the read model of confirmed accounts is rebuilt from the events
      And the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed

  Rule: The migration that makes the table fills it from the events

    Were it left empty until the read models were next made again, every
    administrator would lose their pages, and everybody their password's, from
    the moment the release was put up. What it needs of an event is not sealed,
    so the migration can read it: that there is a password, and not what it is.

    Scenario: The migration makes the rows the events do
      Given the account for "someone@example.com" confirms its address with no password
      And the account for "someone@example.com" is given a password
      And an account for "old@example.com" is brought over by the import
      And an account for "google@example.com" is registered
      And the account for "google@example.com" confirms its address with no password
      And the rows of the table of confirmed accounts are noted
      When the table of confirmed accounts is made again by its migration
      Then the rows of the table of confirmed accounts are as they were noted

    Scenario: The migration makes no row for an account that is not confirmed
      When the table of confirmed accounts is made again by its migration
      And the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed

    Scenario: The migration makes no row for a forgotten account
      Given the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the table of confirmed accounts is made again by its migration
      And the account for "someone@example.com" is looked for among those confirmed
      Then it is not found among those confirmed
