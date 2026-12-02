@postgres
Feature: Signing in with an email address and a password

  Signing in is asked for with an email address and a password, by nobody
  signed in, and answers with the account signed in to. Holding the session
  that follows is the web layer's; this says only whose it is.

  A wrong password, an address with no account, and an account that has been
  forgotten are refused alike, with `SignIn.Failed`, and take as long: the
  password is checked against a hash whether or not the address has an account,
  since checking is slow on purpose and an answer that came back sooner for an
  address with none would say so.

  Nothing is said here about an account whose email address is not confirmed,
  because no such account has a password to be given: an account is given its
  password by whoever confirms its address (`confirm_email_address.feature`), so
  an unconfirmed one refuses every password alike, as an address with no
  account does. `Account.NotConfirmed` stays the account's own refusal, for
  whatever reaches it another way.

  An account confirmed with no password, as signing in with Google leaves one
  (`sign_in_with_google.feature`), refuses every password alike too, with
  `SignIn.Failed`. A password is checked against a hash for it all the same,
  so that it takes as long as an account with a password does, and how long
  signing in took does not say which accounts sign in only with Google.

  Signing in is recorded on the account, as an event of its own. And an
  account imported from the old site has its password hashed again today's way
  the first time it signs in, since that is the first time the password is to
  hand; from then on it is an account like any other.

  These scenarios run against Postgres, with the application's event store and
  read models, and a password hasher.

  Background:
    Given the application's signing in
    And the moment "2026-09-19T10:00:00Z"

  Rule: The right password for a confirmed account signs in to it

    Scenario: The right password signs in to the account
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: The email address is found in any case
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "Someone@Example.com" with the password "correct horse battery staple" is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: Signing in is recorded on the account
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then the last thing the account for "someone@example.com" recorded is its signing in

    Scenario: A password typed with spaces around it signs in
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "someone@example.com" with the password "  correct horse battery staple  " is sent
      Then it is answered with the account for "someone@example.com"

  Rule: A wrong password and an unknown email address are refused alike

    Scenario: A wrong password is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "someone@example.com" with the password "not the right password" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: An email address with no account is refused the same
      When signing in as "nobody@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: A password is checked for an email address with no account
      When signing in as "nobody@example.com" with the password "correct horse battery staple" is sent
      Then a password was checked against a hash

    Scenario: A refused signing in records nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      When signing in as "someone@example.com" with the password "not the right password" is sent
      Then the account for "someone@example.com" has recorded 3 events

    Scenario: A forgotten account is refused like an address with none
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the account for "someone@example.com" has been forgotten
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: An account with no password is refused the same
      Given "someone@example.com" has an account, confirmed with Google
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: A password is checked for an account with no password
      Given "someone@example.com" has an account, confirmed with Google
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then a password was checked against a hash

  Rule: An account is signed in to as it is once it is held

    The password is checked before the account is held, so that guesses do not
    keep it from its owner, and the account is read again once it is. What
    became of it while the password was checked is what is answered: an account
    forgotten meanwhile, or moved to another address, is refused as an address
    with no account is, and one whose password changed meanwhile is checked
    again against the new one.

    Scenario: An account forgotten while its password is checked is refused like an address with none
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the account for "someone@example.com" is forgotten while a password is checked
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: An account moved while its password is checked is refused at its old address
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the account for "someone@example.com" is moved to "someone@example.org" while a password is checked
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

    Scenario: A password changed while it is checked is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password of the account for "someone@example.com" is changed to "another correct horse" while a password is checked
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is refused with "SignIn.Failed"

  Rule: An account imported from the old site is hashed again today's way when it signs in

    Scenario: An account brought over signs in with its old password
      Given the old site's password for "someone@example.com" was "correct horse battery staple"
      And "someone@example.com" has an account brought over from the old site
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: An imported account that signs in no longer has the old site's hash
      Given the old site's password for "someone@example.com" was "correct horse battery staple"
      And "someone@example.com" has an account brought over from the old site
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then the account for "someone@example.com" no longer has the old site's hash of its password

    Scenario: An imported account's password still signs in once hashed again
      Given the old site's password for "someone@example.com" was "correct horse battery staple"
      And "someone@example.com" has an account brought over from the old site
      And signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: A wrong password leaves an imported account's password as it was
      Given the old site's password for "someone@example.com" was "correct horse battery staple"
      And "someone@example.com" has an account brought over from the old site
      When signing in as "someone@example.com" with the password "not the right password" is sent
      Then the account for "someone@example.com" still has the old site's hash of its password

  Rule: Signings in to the same account at once take turns with it

    Signing in is recorded on the account, as an event kept at the version the
    account was read at. Two signings in to one account at once that each read
    it before either kept anything would each keep an event at the same
    version, and the second would be refused for it, which the reader sees as
    the site failing. Signings in with Google already take turns with the
    account (`sign_in_with_google.feature`); a signing in with a password takes
    its turn with them and with every other signing in, rather than going round
    them.

    These are sent for real at once, each in a transaction of its own, and
    several of them, so that they meet rather than happening to arrive one
    after another.

    Scenario: Signings in with a password at once are each answered with the account
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And 5 signings in as "someone@example.com" with the password "correct horse battery staple"
      When they are sent at once
      Then each of them is answered with the account for "someone@example.com"

    Scenario: Signings in with a password and with Google at once are each answered with the account
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And 3 signings in as "someone@example.com" with the password "correct horse battery staple"
      And 3 signings in with Google
      When they are sent at once
      Then each of them is answered with the account for "someone@example.com"
