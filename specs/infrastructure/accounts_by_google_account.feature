@postgres
Feature: Accounts by their Google account

  Signing in with Google finds the account a Google account is linked to here
  (`sign_in_with_google.feature` says what is found and when). It is kept as
  Google accounts are linked and accounts forgotten, since nothing can replay
  every account's events to find out. A Google account is linked to one
  account at a time: a forgotten account's row is deleted, which frees its
  Google account to be linked to another, and linking it to a second while the
  first holds it is refused here, where the table would otherwise break its
  own key and fail the whole request with it.

  The Google account is never kept as the subject Google knows it by, but as a
  keyed hash of it, so that the table says nothing to anybody without the key.

  The hash is made with the key email addresses are hashed with, of the subject
  with "google-subject:" before it, so that no subject hashes to the same as any
  address. It is the hash the TypeScript site makes, so that each finds the
  Google accounts the other linked; the scenario below holds it to a value
  worked out apart from either.

  Rule: A Google account is kept as a keyed hash of its subject

    Scenario: The subject is kept as the keyed hash both sites make
      Given the accounts by Google account read model, with the key "a key"
      When an account is linked to the Google account "google-subject-1"
      Then the Google account is kept as "83d269de73d01a715a100d8c329d48731469f0788bfb0b98825f05384a582488"

    Scenario: The subject itself is not kept
      Given the accounts by Google account read model, with the key "a key"
      When an account is linked to the Google account "google-subject-1"
      Then nothing the read model keeps contains "google-subject-1"

  Rule: A linked Google account finds its account

    Scenario: A linked Google account is found
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      When the Google account "google-subject-1" is looked for
      Then it is found

    Scenario: A Google account linked to nothing finds nothing
      Given an account for "someone@example.com" is registered
      When the Google account "google-subject-1" is looked for
      Then nothing is found

  Rule: A forgotten account's Google account is found no more, and may be linked again

    Scenario: A forgotten account's Google account finds nothing
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      And the account for "someone@example.com" is forgotten
      When the Google account "google-subject-1" is looked for
      Then nothing is found

    Scenario: A forgotten account's Google account is linked to another account
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      And the account for "someone@example.com" is forgotten
      And another account for "sam@example.org" is registered
      And the account for "sam@example.org" confirms its address
      When the Google account "google-subject-1" is linked to the account
      Then it is not refused

  Rule: A Google account is linked to one account at a time

    Scenario: Linking a Google account to a second account is refused
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      And another account for "sam@example.org" is registered
      And the account for "sam@example.org" confirms its address
      When the Google account "google-subject-1" is linked to the account
      Then it is refused with "AccountsByGoogleAccount.LinkedElsewhere"

    Scenario: A linking projected twice is still found
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      When its linking is projected again
      And the Google account "google-subject-1" is looked for
      Then it is found

  Rule: The read model is made again from the events

    A rebuild empties the table first, so that it holds what the events it is
    handed say and nothing it held before.

    Scenario: A rebuild handed no events finds nothing
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      When the Google read model is rebuilt from no events
      And the Google account "google-subject-1" is looked for
      Then nothing is found

    Scenario: A Google account linked before the rebuild is found after it
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      When the Google read model is rebuilt from the events
      And the Google account "google-subject-1" is looked for
      Then it is found

    Scenario: A forgotten account's Google account is not found after the rebuild
      Given an account for "someone@example.com" is registered
      And the account for "someone@example.com" confirms its address
      And the Google account "google-subject-1" is linked to the account
      And the account for "someone@example.com" is forgotten
      When the Google read model is rebuilt from the events
      And the Google account "google-subject-1" is looked for
      Then nothing is found
