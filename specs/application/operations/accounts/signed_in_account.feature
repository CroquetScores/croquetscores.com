@postgres
Feature: What the site needs to know of an account on every page

  Every page has the account menu on it, so on every request from a reader who
  is signed in the site asks two things of their account: whether it has a
  password, since the pages that ask for one are not offered to an account
  with none (`account_menu.feature`), and whether it holds the Administrator
  role (`administrator.feature`).

  It used to ask the account's profile (`account_profile.feature`), which reads
  back every event the account has. Those include every time its owner signed
  in, so the home page cost more the longer a reader had been coming back, and
  the name and the email address were unsealed with the account's key only to
  be thrown away. This asks read models instead, and nothing personal is read.
  The profile is still what the account's own pages ask, since they show the
  name and the address.

  It is asked afresh on every request rather than kept with the session, so
  that a role taken away is gone from the next page.

  What it answers is what the profile would: an account that has been
  forgotten, or was never confirmed, is answered with nothing.

  The account is named by the session, so one that is no account's id is a
  mistake in whatever asked, and is refused.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's finding of signed in accounts
    And the moment "2026-09-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed

  Rule: It says whether the account has a password

    Scenario: An account confirmed with a password has one
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account has a password

    Scenario: An account confirmed with Google has none
      Given "google@example.com" has an account, confirmed with Google
      When the signed in account for "google@example.com" is asked for
      Then the signed in account has no password

    Scenario: An account confirmed with Google and given a password since has one
      Given "google@example.com" has an account, confirmed with Google
      And the password of the account for "google@example.com" is "correct horse battery staple"
      When the signed in account for "google@example.com" is asked for
      Then the signed in account has a password

  Rule: It says whether the account is an administrator

    Scenario: An account given the role is an administrator
      Given "someone@example.com" has been given the role "Administrator"
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account is an administrator

    Scenario: An account never given the role is not an administrator
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account is not an administrator

    Scenario: An account given another role is not an administrator
      Given "someone@example.com" has been given the role "AC World Ranking Officer"
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account is not an administrator

    Scenario: An account the role was taken from is not an administrator
      Given "someone@example.com" has been given the role "Administrator"
      And "someone@example.com" has had the role "Administrator" taken away
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account is not an administrator

    Scenario: Another account being an administrator does not make this one so
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has been given the role "Administrator"
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account is not an administrator

  Rule: An account that cannot be signed in to is answered with nothing

    Scenario: A forgotten account is answered with nothing
      Given the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the signed in account of that account is asked for
      Then there is no signed in account

    Scenario: An account not yet confirmed is answered with nothing
      Given "new@example.com" has an account, not confirmed
      When the signed in account for "new@example.com" is asked for
      Then there is no signed in account

    Scenario: An account never confirmed is answered with nothing, whatever name its events give it
      Given "new@example.com" has an account, not confirmed
      And the account for "new@example.com" is named "Sam Someone" in its events, without being confirmed
      When the signed in account for "new@example.com" is asked for
      Then there is no signed in account

    Scenario: An account the site has never heard of is answered with nothing
      When the signed in account of an account nobody has is asked for
      Then there is no signed in account

  Rule: It is answered without reading the account's events

    Scenario: It is answered while the events refuse to be read
      Given the events refuse to be read
      When the signed in account for "someone@example.com" is asked for
      Then the signed in account has a password

  Rule: What asks is the site, for an account

    Scenario: An account written as something that is not an account's id is refused
      When the signed in account written as "account/nothing" is asked for
      Then it is refused with "Id.Malformed"
