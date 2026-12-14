Feature: Linking a Google account to an account

  An account can be linked to a Google account, so that signing in with Google
  signs in to it. It is linked by the subject Google knows that account by,
  which never changes and is never given to another Google account, and not
  by the email address, which can change hands where a subject cannot
  (`SETUP.md` §7.6). Whether a Google sign-in should be linked to an account
  at all is the application's to decide (`SignInWithGoogle.feature`); this is
  what linking does once it has been decided.

  Linking is an event of its own, stamped with the moment it was asked for,
  and says the subject. An account is linked to one Google account: linking it
  again to the same one records nothing, and linking it to another is refused,
  so that a second Google account cannot be added to somebody's account by
  whoever holds its email address for a while.

  Only a confirmed account is linked. An account whose address has not been
  confirmed has nobody behind it yet, and one that has been forgotten has
  nobody behind it any more. Signing in with the Google account a forgotten
  account had does not find it, and gets a new account instead
  (`SignInWithGoogle.feature`).

  This is the old site's behaviour, held to the same scenarios in the same words, except that a
  step carries one thing (a moment is said in milliseconds, and what an account is given beside
  its address, a name or a hash or a reference, is said on its own), and except the scenarios
  "Linking the Google account linked already is not refused after linking another was" and "An
  account can be rebuilt after linking another Google account was refused", which are the port's
  own and have no counterpart in the old site's specs: they hold the step definitions to
  forgetting a refusal once something is asked after it. The port has to keep the same and
  refuse the same, since what it keeps is read by the old site after a rollback. A character
  that cannot be seen is written \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970

  Rule: Linking records the Google account, once

    Scenario: Linking records that a Google account was linked
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then it has recorded 1 event
      And the first thing it recorded is a Google account being linked

    Scenario: What linking recorded says the subject
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then its Google account being linked says the subject "google-subject-1"

    Scenario: A linked account is linked to that Google account
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then the account is linked to the Google account "google-subject-1"

    Scenario: An account rebuilt from its stream is linked as linking left it
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      When the account is rebuilt from the stream
      Then the account is linked to the Google account "google-subject-1"

    Scenario: An account never linked is linked to no Google account
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      When the account is rebuilt from the stream
      Then the account is linked to no Google account

    Scenario: Linking the same Google account again records nothing
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then it has recorded 0 events

    Scenario: Linking the same Google account again is not refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then it is not refused

  Rule: An account is linked to one Google account

    Scenario: Linking another Google account is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-2" is linked to the account
      Then it is refused for breaking "Account.GoogleAccountAlreadyLinked"

    Scenario: A refused linking leaves the first Google account linked
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-2" is linked to the account
      Then the account is linked to the Google account "google-subject-1"

    Scenario: Linking the Google account linked already is not refused after linking another was
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-2" is linked to the account
      And the Google account "google-subject-1" is linked to the account
      Then it is not refused

    Scenario: An account can be rebuilt after linking another Google account was refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And the Google account "google-subject-1" was linked to it
      And the account is rebuilt from the stream
      When the Google account "google-subject-2" is linked to the account
      And the account is rebuilt from the stream
      Then it is not refused

  Rule: Only a confirmed account that is not forgotten is linked

    Scenario: An account not yet confirmed is refused
      Given a stream where an account was registered at "someone@example.com"
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then it is refused for breaking "Account.NotConfirmed"

    Scenario: A forgotten account is refused
      Given a stream where an account was registered at "someone@example.com"
      And its email address was confirmed as "Sam Someone"
      And it was forgotten
      And the account is rebuilt from the stream
      When the Google account "google-subject-1" is linked to the account
      Then it is refused for breaking "Account.Forgotten"
