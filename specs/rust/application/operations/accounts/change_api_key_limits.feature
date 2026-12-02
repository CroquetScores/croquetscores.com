@postgres
Feature: Changing the limits a key carries

  A key carries limits of its own, a number of requests a minute and a day, so
  that one partner's can be raised without any code changing and without
  anybody else's changing with it. Only an administrator changes them: a key's
  maker is not the one to say how much of the site's work they may use.

  The key is named by its id, which the account's list carries, and is found
  wherever it is kept, since the administrator asking is not the account it
  belongs to.

  A key that does not work, never made, revoked, or of a forgotten account, is
  no such key, and a key's id that is not one is refused on the way in.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's changing of the limits of API keys
    And the moment "2026-11-19T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And the account for "admin@example.com" is called "Ann Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"
    And the key's label is given as "CroquetUniverse"
    And the key may read
    And the reader signed in to the account for "someone@example.com" has made a key
    And that key's new limits are 120 requests a minute
    And that key's new limits are 20000 requests a day

  Rule: An administrator changes the limits of one key

    Scenario: The limit a minute is changed
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 120 requests a minute

    Scenario: The limit a day is changed
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 20000 requests a day

    Scenario: Another key keeps its limits
      Given the key's label is given as "Inter-Counties"
      And the reader signed in to the account for "someone@example.com" has made a key
      When the reader signed in to the account for "admin@example.com" changes the first key's limits
      And the keys of the account for "someone@example.com" are listed
      Then the second key may make 60 requests a minute

    Scenario: The key as it is presented carries the new limits
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      And that key is presented
      Then the key may make 120 requests a minute

    Scenario: Changing the limits is recorded on the account
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then the last thing the account for "someone@example.com" recorded is the limits of a key being changed

    Scenario: Changing the limits is recorded as done by the administrator
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then the last thing the account for "someone@example.com" recorded was caused by the account for "admin@example.com"

  Rule: Limits that are what the key has records nothing

    Scenario: The same limits are not recorded
      Given that key's new limits are 60 requests a minute
      And that key's new limits are 10000 requests a day
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then the account for "someone@example.com" has recorded no change of the limits of a key

  Rule: The limits must be whole numbers above nothing

    Scenario Outline: Limits that break a rule are refused for it
      Given that key's new limits are <minute> requests a minute
      And that key's new limits are <day> requests a day
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | minute | day   | code                     |
        | 0      | 10000 | ApiKeyLimits.NoneAMinute |
        | 60     | 0     | ApiKeyLimits.NoneADay    |

    Scenario: A limit that is not a whole number is refused
      Given that key's new limit a minute is 1.5
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ApiKeyLimits.NoneAMinute"

    Scenario: Limits that break a rule change nothing
      Given that key's new limits are 0 requests a minute
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 60 requests a minute

    Scenario: A key's id that is not one is refused for it
      When the reader signed in to the account for "admin@example.com" changes the limits of the key written as "a-key"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Id.WrongKind"

  Rule: Only an administrator changes them

    Scenario: A reader who is not an administrator is refused
      When the reader signed in to the account for "someone@example.com" changes that key's limits
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: A reader who is not an administrator is refused before any key is looked for
      When the reader signed in to the account for "someone@example.com" changes the limits of a key that was never made
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: A refused change leaves the limits as they were
      When the reader signed in to the account for "someone@example.com" changes that key's limits
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 60 requests a minute

  Rule: Only a key that works is changed

    Scenario: A key that was never made is not found
      When the reader signed in to the account for "admin@example.com" changes the limits of a key that was never made
      Then it is refused with "ChangeApiKeyLimits.NoSuchApiKey"

    Scenario: A key that has been revoked is not found
      Given that key has been revoked
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then it is refused with "ChangeApiKeyLimits.NoSuchApiKey"

    Scenario: A key of a forgotten account is not found
      Given the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" changes that key's limits
      Then it is refused with "ChangeApiKeyLimits.NoSuchApiKey"
