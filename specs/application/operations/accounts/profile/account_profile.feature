@postgres
Feature: What an account is called, and where it is reached

  The account's own pages show a reader signed in what their account is
  called and the email address it is reached at: the profile shows both, and
  changing the name starts from the name the account has now. This is how
  they ask. It is asked for the account the reader is signed in to, which is
  the web layer's to say, from the session, and it changes nothing.

  It answers with the name and the address as the account has them now, after
  every change made to them, and with whether the account has a password. An
  account made by signing in with Google has none
  (`sign_in_with_google.feature`), and the pages that ask for the password the
  account has now are neither offered to it nor there for it
  (`profile.feature`, `account_menu.feature`). It answers too with whether the
  account holds the Administrator role, which an app asking for the account's
  tournaments is told (`my_tournaments.feature`). What every page asks of the
  account is not asked here (`signed_in_account.feature`). An account with
  nothing to show answers with nothing: one that has been forgotten, whose
  name and address are gone, and one that has never been confirmed, which has
  no name yet and cannot be signed in to, whatever its events say. The pages
  treat an answer of nothing as nobody signed in.

  The account is named by the session, so one that is no account's id is a
  mistake in whatever asked, and is refused.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's finding of profiles
    And the moment "2026-09-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"

  Rule: An account is answered with what it is called and where it is reached

    Scenario: The profile says what the account is called
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the name "Sam Someone"

    Scenario: The profile says where the account is reached
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the email address "someone@example.com"

    Scenario: The profile says the name the account was changed to
      Given the account for "someone@example.com" is called "Samantha Someone"
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the name "Samantha Someone"

    Scenario: The profile says the address the account was moved to
      Given the account for "someone@example.com" is moved to "sam@example.org"
      When the profile of the account for "sam@example.org" is asked for
      Then the profile says the email address "sam@example.org"

  Rule: The profile says whether the account has a password

    Scenario: The profile says an account given a password has one
      Given "google@example.com" has an account, confirmed with Google
      And the password of the account for "google@example.com" is "correct horse battery staple"
      When the profile of the account for "google@example.com" is asked for
      Then the profile says the account has a password

    Scenario: The profile says an account with no password has none
      Given "google@example.com" has an account, confirmed with Google
      When the profile of the account for "google@example.com" is asked for
      Then the profile says the account has no password

  Rule: The profile says whether the account is an administrator

    Scenario: The profile says an account given the role is an administrator
      Given "someone@example.com" has been given the role "Administrator"
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the account is an administrator

    Scenario: The profile says an account never given the role is not an administrator
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the account is not an administrator

    Scenario: The profile says an account given another role is not an administrator
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the account is not an administrator

    Scenario: The profile says an account the role was taken from is not an administrator
      Given "someone@example.com" has been given the role "Administrator"
      And "someone@example.com" has had the role "Administrator" taken away
      When the profile of the account for "someone@example.com" is asked for
      Then the profile says the account is not an administrator

  Rule: An account with nothing to show is answered with nothing

    Scenario: A forgotten account has no profile
      Given the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the profile of that account is asked for
      Then there is no profile

    Scenario: An account not yet confirmed has no profile
      Given "new@example.com" has an account, not confirmed
      When the profile of the account for "new@example.com" is asked for
      Then there is no profile

    Scenario: An account never confirmed has no profile, whatever name its events give it
      Given "new@example.com" has an account, not confirmed
      And the account for "new@example.com" is named "Sam Someone" in its events, without being confirmed
      When the profile of the account for "new@example.com" is asked for
      Then there is no profile

    Scenario: An account the store has never heard of has no profile
      When the profile of an account nobody has is asked for
      Then there is no profile

  Rule: What asks is the site, for an account

    Scenario: An account written as something that is not an account's id is refused
      When the profile of the account written as "account/nothing" is asked for
      Then it is refused with "Id.Malformed"
