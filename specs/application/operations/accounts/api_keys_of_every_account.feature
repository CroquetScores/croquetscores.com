@postgres
Feature: An administrator lists the keys that work, of every account

  An administrator changes the limits of one partner's key without any code
  changing (`change_api_key_limits.feature`), and to do that has to see which keys
  there are and whose. Each is listed with the name of the account it belongs
  to, what it is called, what it may do and the limits it carries, and never
  with the key itself, which the site does not keep.

  Only an administrator can ask, so that nobody else learns by asking which
  keys there are or whose. A key revoked works for nobody and is not listed,
  and neither are the keys of an account that has been forgotten: where the
  keys that work are found, their rows are taken out, and the account is
  asked again besides.

  The keys are listed in the order they were made, and those made at one moment
  in the order of their ids, so that the list is the same however often it is
  asked.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's listing of every account's API keys
    And the moment "2026-11-19T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And the account for "admin@example.com" is called "Ann Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"
    And "another@example.com" has an account, confirmed
    And the account for "another@example.com" is called "Alex Another"
    And the key's label is given as "CroquetUniverse"
    And the key may read

  Rule: Only an administrator can list them

    Scenario: A reader who is not an administrator is refused
      When the reader signed in to the account for "someone@example.com" lists the keys of every account
      Then it is refused with "Account.NotAnAdministrator"

  Rule: Every key that works is listed with whose it is

    Scenario: A key is listed
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then 1 key is listed of every account

    Scenario: A key is listed by its id
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account is the one that was made

    Scenario: A key is listed by its label
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account is labelled "CroquetUniverse"

    Scenario: A key is listed with the name of its account
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account belongs to "Sam Someone"

    Scenario: A key is listed with what it may do
      Given the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account may write

    Scenario: A key is listed with its limit a minute
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account may make 60 requests a minute

    Scenario: A key is listed with its limit a day
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account may make 10000 requests a day

    Scenario: A key is listed with when it was made
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account was made at "2026-11-19T10:00:00Z"

    Scenario: A key whose limits were changed is listed with the new limits
      Given the reader signed in to the account for "someone@example.com" has made a key
      And that key's new limits are 120 requests a minute
      And that key's new limits are 20000 requests a day
      And that key's limits have been changed
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account may make 120 requests a minute

    Scenario: The keys of different accounts are listed in the order they were made
      Given the reader signed in to the account for "someone@example.com" has made a key
      And a minute has passed
      And the reader signed in to the account for "another@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account belongs to "Sam Someone"
      And the second key of every account belongs to "Alex Another"

    Scenario: The keys made first are listed first, whichever account made them
      Given the reader signed in to the account for "another@example.com" has made a key
      And a minute has passed
      And the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the first key of every account belongs to "Alex Another"
      And the second key of every account belongs to "Sam Someone"

    Scenario: Keys made at one moment are listed in the order of their ids
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the reader signed in to the account for "another@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then the keys of every account are listed in the order of their ids

  Rule: A key that works for nobody is not listed

    Scenario: A key revoked is not listed
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the reader signed in to the account for "someone@example.com" has revoked that key
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then 0 keys are listed of every account

    Scenario: The keys of an account forgotten are not listed
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" lists the keys of every account
      Then 0 keys are listed of every account
