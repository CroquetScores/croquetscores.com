Feature: Changing the limits of a key of an account

  A key carries limits of its own, so that one can be raised without any other
  changing (`ChangeApiKeyLimits.feature`). They are changed by an
  administrator, who is who the event is caused by, as a role is caused by
  whoever gave it. Whether that account may is not the account's to know.

  The limits a key has already record nothing, because nothing happened. A key
  the account never made is refused with `Account.NoSuchApiKey`, and a
  forgotten account is refused with `Account.Forgotten`.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1795082400000 milliseconds after the start of 1970

  Rule: New limits are recorded, and are the key's

    Scenario: Changing the limits records them
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then it has recorded 1 event
      And the first thing it recorded is the limits of a key being changed

    Scenario: What changing the limits recorded says them
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then the limits being changed say 120 requests a minute
      And the limits being changed say 20000 requests a day

    Scenario: Changing the limits is caused by whoever changed them
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then the limits being changed were caused by whoever changed them

    Scenario: The key has the new limits at once
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then the account's key is allowed 120 requests a minute

    Scenario: An account rebuilt after the limits were changed has them
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      And the limits of the key were changed
      When the account is rebuilt from the stream
      Then the account's key is allowed 20000 requests a day

  Rule: The limits a key has already record nothing

    Scenario: The same limits record nothing
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And the account is rebuilt from the stream
      Given the key is to be allowed 60 requests a minute
      And the key is to be allowed 10000 requests a day
      When the limits of the key are changed
      Then it has recorded 0 events

  Rule: Only a key the account made is found

    Scenario: A key never made is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then it is refused for breaking "Account.NoSuchApiKey"

    Scenario: A forgotten account is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And a key labelled "CroquetUniverse" was made
      And it was forgotten
      And the account is rebuilt from the stream
      Given the key is to be allowed 120 requests a minute
      And the key is to be allowed 20000 requests a day
      When the limits of the key are changed
      Then it is refused for breaking "Account.Forgotten"
