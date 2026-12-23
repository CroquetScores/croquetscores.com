@postgres
Feature: Knowing who a key belongs to

  An app sends a key with each request, and the site works out from it which
  account is acting, what the key may do, and what limits it carries. This is
  the whole of how a key is told from any other string: it is hashed and the
  hash is looked up, so nothing is compared that could be read back as a key.

  A key that is not known, one that has been revoked, and one whose account is
  forgotten are all answered with nothing, and look the same to the one asking,
  since which of them it was is what must not be said.

  A key says who made it and what it may do, and the account's own roles are
  not the key's: a key of an administrator's account acts as that account and
  is limited by the key's own scope and tournament.

  A key is text by its type, so there is no key that is not text to refuse.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's identifying of API keys
    And the moment "2026-11-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"
    And the key's label is given as "CroquetUniverse"
    And the key may read

  Rule: A key made is known

    Scenario: A key is known to its account
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key belongs to the account for "someone@example.com"

    Scenario: A key says it may read
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may read

    Scenario: A key that may only read may not write
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may not write

    Scenario: A key that may read and write may write
      Given the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may write

    Scenario: A key says which tournament it is limited to
      Given the key is for a tournament
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key is limited to that tournament

    Scenario: A key limited to no tournament says so
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key is not limited to a tournament

    Scenario: A key says its limit a minute
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may make 60 requests a minute

    Scenario: A key says its limit a day
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may make 10000 requests a day

    Scenario: A key is told from another key of the same account
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the key's label is given as "Inter-Counties"
      And the reader signed in to the account for "someone@example.com" has made a key
      When the first key is presented
      Then the key is the first key

    Scenario: A key of an administrator's account acts only as the key may
      Given "someone@example.com" has been given the role "Administrator"
      And the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented
      Then the key may not write

  Rule: What is not a key made, or no longer one, is known to nobody

    Scenario: A string that was never a key is known to nobody
      Given the reader signed in to the account for "someone@example.com" has made a key
      When the key "not-a-key-anybody-made" is presented
      Then the key is known to nobody

    Scenario: A key that was changed by a letter is known to nobody
      Given the reader signed in to the account for "someone@example.com" has made a key
      When that key is presented with its last letter changed
      Then the key is known to nobody

    Scenario: A key that has been revoked is known to nobody
      Given the reader signed in to the account for "someone@example.com" has made a key
      And that key has been revoked
      When that key is presented
      Then the key is known to nobody

    Scenario: A key of a forgotten account is known to nobody
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the account for "someone@example.com" has been forgotten
      When that key is presented
      Then the key is known to nobody

  Rule: A key is known of the read model, and the events are asked nothing

    The kept events are what the read model is made of, and a key that was
    also asked of them could be told something the read model does not, so
    that the key and the rest of the site disagreed. So the events are taken
    away once the key is made, and the key is still known.

    Scenario: A key is known with the events gone
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the kept events are gone
      When that key is presented
      Then the key belongs to the account for "someone@example.com"

    Scenario: What a key may do is known with the events gone
      Given the key may read and write
      And the reader signed in to the account for "someone@example.com" has made a key
      And the kept events are gone
      When that key is presented
      Then the key may write

    Scenario: The limits a key was changed to are known with the events gone
      Given the reader signed in to the account for "someone@example.com" has made a key
      And that key's new limits are 120 requests a minute
      And that key's new limits are 20000 requests a day
      And that key's limits have been changed
      And the kept events are gone
      When that key is presented
      Then the key may make 120 requests a minute
