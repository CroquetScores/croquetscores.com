@postgres
Feature: Signing in with Google

  Signing in with Google is asked for with what Google has said about the
  reader: the subject it knows them by, their email address, whether it has
  verified that address, and their name. What Google said has been checked to
  be Google's by the time it gets here; this is what the site does with it. It
  answers with the account signed in to, as signing in with a password does
  (`sign_in.feature`), and holding the session that follows is the web layer's.

  A Google account already linked to an account signs in to that account, and
  is found by its subject alone, whatever email address it carries now.

  One not yet linked is matched by its email address. This is the decision
  `docs/SETUP.md` §7.6 asks to be made in the open, and it is made this way: an
  email address Google has verified belongs to the reader as surely as one
  they followed a link from, which is all confirming an address or setting a
  new password asks of them. So an account at that address is linked to the
  Google account and signed in to, keeping the name and the password it had.
  An account at that address not yet confirmed is confirmed by it, called
  what Google calls the reader, and left with no password. An address Google has not verified proves
  nothing, and is refused before anything is looked up. An account already
  linked to another Google account is refused rather than linked again or
  taken over (`link_google_account.feature`).

  An address with no account gets one, confirmed, called what Google calls the
  reader, and linked, with no password. The reader signs in with Google, and one
  who wants to sign in with a password as well has a link sent to set one
  (`set_password.feature`, the web layer's). An account that has been forgotten
  is not there to be found, so its address gets a new account, as registering it
  again would.

  An account is called something, and a reader who registers with Google is
  called what Google calls them. Google does not always say, and where it
  does not and a name is needed — for a new account, or one being confirmed —
  the reader is refused rather than given a name they did not choose. Where
  the account already has a name, Google's is not needed and not asked for.

  These scenarios run against Postgres, with the application's event store and
  read models, and a password hasher, and with signing in with a password
  stood up beside signing in with Google, as it is in the application.

  Background:
    Given the application's signing in with Google
    And the moment "2026-09-19T10:00:00Z"

  Rule: A Google account already linked signs in to its account

    Scenario: A linked Google account signs in to its account
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: A linked Google account is found whatever email address it now carries
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "sam@example.org"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: Signing in with Google is recorded on the account
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the last thing the account for "someone@example.com" recorded is its signing in

  Rule: A Google account not yet linked is linked to the account at its verified email address

    Scenario: The account at the email address is signed in to
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: The account at the email address is linked to the Google account
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to the Google account "google-subject-1"

    Scenario: The email address is found in any case
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "Someone@Example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: The account keeps the name it had
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" is called "Sam Someone"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Samantha Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is called "Sam Someone"

    Scenario: The account keeps the password it had
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And signing in with Google has been sent
      When signing in as "someone@example.com" with the password "correct horse battery staple" is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: An account not yet confirmed is confirmed
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is confirmed

    Scenario: An account not yet confirmed is left with no password
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" has no password

    Scenario: An account not yet confirmed is called what Google calls the reader
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is called "Sam Someone"

    Scenario: An account not yet confirmed is linked to the Google account
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to the Google account "google-subject-1"

  Rule: An email address Google has not verified is refused

    Scenario: An unverified email address with an account is refused
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has not verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is refused with "SignInWithGoogle.EmailAddressNotVerified"

    Scenario: An unverified email address links nothing
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has not verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to no Google account

    Scenario: An unverified email address with no account makes none
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has not verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then "someone@example.com" has no account

  Rule: An account linked to another Google account is not linked again

    Scenario: A second Google account for the same email address is refused
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-2"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is refused with "SignInWithGoogle.LinkedToAnother"

    Scenario: The first Google account stays linked
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And Google knows the reader as "google-subject-2"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to the Google account "google-subject-1"

  Rule: A Google account that gives no name is refused where a name is needed

    Scenario: No name with no account is refused
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google gives no name
      When signing in with Google is sent
      Then it is refused with "SignInWithGoogle.NameMissing"

    Scenario: No name with no account makes none
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google gives no name
      When signing in with Google is sent
      Then "someone@example.com" has no account

    Scenario: No name for an account not yet confirmed is refused
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google gives no name
      When signing in with Google is sent
      Then it is refused with "SignInWithGoogle.NameMissing"

    Scenario: No name leaves an account not yet confirmed as it was
      Given "someone@example.com" has an account, not confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google gives no name
      When signing in with Google is sent
      Then the account for "someone@example.com" is not confirmed

    Scenario: No name for a confirmed account signs in to it
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google gives no name
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

  Rule: An email address with no account gets one

    Scenario: The reader is signed in to a new account
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: The new account is confirmed
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is confirmed

    Scenario: The new account is called what Google calls the reader
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is called "Sam Someone"

    Scenario: The new account is linked to the Google account
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to the Google account "google-subject-1"

    Scenario: The new account has no password
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" has no password

    Scenario: Nothing is emailed about the new account
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then nothing is queued to be sent

    Scenario: A forgotten account's email address gets a new account
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" has been forgotten
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with a new account for "someone@example.com"

    Scenario: A Google account linked to a forgotten account gets a new account
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And the account for "someone@example.com" has been forgotten
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with a new account for "someone@example.com"

  Rule: A second signing in that looked before the first had linked signs in too

    Two first signings in with the same Google account can arrive together, as
    a double click sends them. Both look for the Google account before either
    has linked it, and neither finds it. The first links it to the account at
    its email address, making the account if there was none. The second then
    finds that account linked to the Google account it is signing in with,
    which is not another Google account, so it signs in rather than being
    refused.

    Scenario: A second signing in that looked too early is answered with the account
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And signing in with Google has been sent
      And the next signing in with Google looks for its Google account before it is linked
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

  Rule: A second signing in that looked too early, at another address, signs in to the account linked

    A signing in that looked for its Google account before another had linked
    it may carry an email address that has since become another account's: the
    reader changed their address with Google in between. Once it holds the
    account at that address it looks again, finds the Google account linked to
    the first, and signs in to that one, as it would have had it looked a
    moment later, rather than linking the Google account to a second account.

    Scenario: A signing in that looked too early is answered with the account its Google account is linked to
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And "sam@example.org" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "sam@example.org"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And the next signing in with Google looks for its Google account before it is linked
      When signing in with Google is sent
      Then it is answered with the account for "someone@example.com"

    Scenario: A signing in that looked too early links nothing to the account at its address
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And "sam@example.org" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "sam@example.org"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And the next signing in with Google looks for its Google account before it is linked
      When signing in with Google is sent
      Then the account for "sam@example.org" is linked to no Google account

  Rule: Signings in with the same Google account at once all sign in

    The rule above stands where the second of two signings in stands. This is
    the two, or more, run for real, each in a transaction of its own. Where the
    account at the email address is already there, none of them makes it, so
    nothing makes the later ones wait: each loads the account as it was before
    any had linked it, and all but the first would find it changed under them
    when they came to keep what they did, and be refused for it. So whoever
    finds the account at the address holds it until they are done, as whoever
    makes one does, and the next finds it linked.

    Scenario: Signings in at once to an account already there are each answered with it
      Given "someone@example.com" has an account, confirmed
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And 5 signings in with Google
      When they are sent at once
      Then each of them is answered with the account for "someone@example.com"

    Scenario: Signings in at once for an address with no account are each answered with the one account made
      Given Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      And 5 signings in with Google
      When they are sent at once
      Then each of them is answered with the account for "someone@example.com"

  Rule: A Google account whose account is forgotten while it waits gets a new account

    A signing in with a Google account already linked finds the account, and
    then holds it and reads it. If the account is forgotten in between, by its
    owner having it forgotten at that moment, the account it reads is
    forgotten. Found a moment later, the Google account would have been linked
    to nothing, and a Google account linked to a forgotten account gets a new
    account. So this one does too, rather than the reader seeing the site
    fail.

    Scenario: A Google account whose account is forgotten while it waits is answered with a new account
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And the next signing in with Google finds its account before it is forgotten
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then it is answered with a new account for "someone@example.com"

    Scenario: The new account is linked to the Google account whose account was forgotten while it waited
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" was linked to the Google account "google-subject-1"
      And the next signing in with Google finds its account before it is forgotten
      And Google knows the reader as "google-subject-1"
      And Google gives the email address "someone@example.com"
      And Google has verified the email address
      And Google calls the reader "Sam Someone"
      When signing in with Google is sent
      Then the account for "someone@example.com" is linked to the Google account "google-subject-1"
