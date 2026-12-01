Feature: Hashing an account's password again

  A password's hash is made again when a better way of making it is to hand,
  which for an account brought over from the old site is the first time it
  signs in. That is an event of its own, holding the new hash, so that
  rebuilding the account from its stream gives the hash it has now.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: A password hashed again keeps its new hash

    Scenario: Hashing a password again records it
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And the account is rebuilt from the stream
      When its password is hashed again
      Then it has recorded 1 event
      And the first thing it recorded is its password being hashed again

    Scenario: What it recorded holds the new hash, and not the password
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And the account is rebuilt from the stream
      When its password "correct horse battery staple" is hashed again
      Then what it recorded does not contain "correct horse battery staple"

    Scenario: An account rebuilt after its password was hashed again has the new hash
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And its password was hashed again
      When the account is rebuilt from the stream
      Then the account's password hash is the one it was hashed again with

    Scenario: Hashing the password again does not change when somebody last chose it
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And the moment 1789815600000 milliseconds after the start of 1970
      And its password was hashed again
      When the account is rebuilt from the stream
      Then the account's password was set at "2026-09-19T10:00:00.000Z"

  Rule: A forgotten account's password cannot be hashed again

    A new hash would be something new kept of the person after forgetting was
    to have kept nothing more (`forget.feature`).

    Scenario: A forgotten account's password cannot be hashed again
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And it was forgotten
      And the account is rebuilt from the stream
      When its password is hashed again
      Then it is refused for breaking "Account.Forgotten"

    Scenario: A forgotten account's password hashed again records nothing
      Given the name "Sam Someone"
      And a stream where an account was brought over at "someone@example.com"
      And it was forgotten
      And the account is rebuilt from the stream
      When its password is hashed again
      Then it has recorded 0 events
