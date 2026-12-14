@postgres
Feature: Creating a key an app can use in place of a password

  A reader signed in to an account can make a key for it, so that an app can
  act for them without ever being given their password. A key is the way in
  for those who signed in with Google as well, who have no password to give.
  It is asked for by the reader signed in, for the account they are signed in
  to, and for no other: which account that is, is the web layer's to say, from
  the session.

  A key is a long random secret, and the site keeps only a hash of it. The
  key itself is in the answer to the one request that made it and nowhere
  after, so a reader who did not write it down makes another, and nothing the
  site holds can be turned back into a way in.

  A key is given a label by whoever makes it, so that they can tell their keys
  apart, such as the app it is for. It is what they typed, so it is kept as
  personal to the account, and forgetting the account takes it out
  (`account_keys.feature`).

  A key may only read or may read and write, and may be limited to one
  tournament, so that a captain or manager can give an app a key that can do
  nothing else. It carries limits of its own, a number of requests a minute and
  a day, so that a limit can be raised for one key alone and no other
  (`change_api_key_limits.feature`). Making a key gives it the usual limits.

  The account is named by the session, so one that is no account's id is a
  mistake in whatever asked, and is refused; and one the store has never heard
  of, a session outliving what it named, is refused with `Account.NotFound`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's creating of API keys
    And the moment "2026-11-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"
    And the key's label is given as "CroquetUniverse"
    And the key may read

  Rule: A key is made, and shown once

    Scenario: The answer carries a key
      When the reader signed in to the account for "someone@example.com" makes a key
      Then the answer carries a key

    Scenario: The account lists the key
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the account has 1 key

    Scenario: The list does not carry the key
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the list does not carry the key that was made

    Scenario: The list names the key by the id the answer carried
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is the one that was made

    Scenario: Nothing kept holds the key
      When the reader signed in to the account for "someone@example.com" makes a key
      Then nothing kept for the account for "someone@example.com" holds the key that was made

    Scenario: Making a key is recorded on the account
      When the reader signed in to the account for "someone@example.com" makes a key
      Then the last thing the account for "someone@example.com" recorded is a key being made

    Scenario: Making a key emails nothing
      When the reader signed in to the account for "someone@example.com" makes a key
      Then nothing is queued to be sent

    Scenario: Two keys made are two keys
      Given the reader signed in to the account for "someone@example.com" has made a key
      And the key's label is given as "Inter-Counties"
      When the reader signed in to the account for "someone@example.com" makes a key
      Then the second key made is not the first

    Scenario: A key of one account is not listed for another
      Given "another@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "another@example.com" are listed
      Then the account has no keys

  Rule: A key says what it is for

    Scenario: A key is called what its maker called it
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is labelled "CroquetUniverse"

    Scenario: A label typed with spaces around it is kept without them
      Given the key's label is given as "  CroquetUniverse  "
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is labelled "CroquetUniverse"

    Scenario: A key that may read may read
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may read

    Scenario: A key that may read may not write
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may not write

    Scenario: A key that may read and write may read
      Given the key may read and write
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may read

    Scenario: A key that may read and write may write
      Given the key may read and write
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may write

    Scenario: A key is not limited to a tournament unless it is said
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is not limited to a tournament

    Scenario: A key can be limited to one tournament
      Given the key is for a tournament
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is limited to that tournament

    Scenario: A key is given the usual limit a minute
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 60 requests a minute

    Scenario: A key is given the usual limit a day
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key may make 10000 requests a day

    Scenario: A key says when it was made
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key was made at "2026-11-19T10:00:00Z"

    Scenario: A key is not revoked when it is made
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the first key is not revoked

  Rule: The label, the scope and the tournament must break none of their own rules

    Scenario: A label of nothing is refused
      Given the key's label is given as "   "
      When the reader signed in to the account for "someone@example.com" makes a key
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ApiKeyLabel.Missing"

    Scenario: A label that is too long is refused
      Given the key's label is given as one 61 letters long
      When the reader signed in to the account for "someone@example.com" makes a key
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ApiKeyLabel.TooLong"

    Scenario: A label of the most letters is kept
      Given the key's label is given as one 60 letters long
      When the reader signed in to the account for "someone@example.com" makes a key
      Then the answer carries a key

    Scenario: A scope that is not known is refused
      Given the key's scope is given as "everything"
      When the reader signed in to the account for "someone@example.com" makes a key
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ApiKeyScope.Unknown"

    Scenario: A tournament that is not an id is refused
      Given the key is for the tournament written as "spring-open"
      When the reader signed in to the account for "someone@example.com" makes a key
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Id.WrongKind"

    Scenario: A refused key is not recorded
      Given the key's scope is given as "everything"
      When the reader signed in to the account for "someone@example.com" makes a key
      And the keys of the account for "someone@example.com" are listed
      Then the account has no keys

  Rule: Only an account in use is given a key

    Scenario: An account that is not confirmed is refused
      Given "new@example.com" has an account, not confirmed
      When the reader signed in to the account for "new@example.com" makes a key
      Then it is refused with "Account.NotConfirmed"

    Scenario: An account that has been forgotten is refused
      Given the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to that account makes a key
      Then it is refused with "Account.Forgotten"

    Scenario: An account the store has never heard of is refused
      When the reader signed in to an account nobody has makes a key
      Then it is refused with "Account.NotFound"

    Scenario: An account written as something that is not an account's id is refused
      When the reader signed in to the account written as "account/nothing" makes a key
      Then it is refused with "Id.Malformed"
