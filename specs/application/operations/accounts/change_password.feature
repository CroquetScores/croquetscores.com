@postgres
Feature: Changing a password with the one the account has now

  A reader signed in to an account can change its password, by giving the one
  it has now and a new one, typed twice. It is asked for by the reader signed
  in, for the account they are signed in to: which account that is, is the web
  layer's to say, from the session. A reader who does not know the password
  the account has now, or whose account has none because they have only ever
  signed in with Google, sets one by the way back in instead
  (`set_new_password.feature`).

  The new password's rules are the command's own, and asked on the way in, as
  every command's are: the rules setting a password asks, since it is the same
  password. Every password the command carries is trimmed, as it is wherever
  one is made from what a command carries, so that the password the account
  has now is checked as it was kept.

  The password the account has now is checked before anything else is asked
  about the new one. One that is not the account's is refused with
  `ChangePassword.WrongPassword`, as is every password given for an account that
  has none, and costs the breached password check nothing: a reader guessing at
  the password would otherwise have the site ask another site about every guess.
  How often a wrong one may be given is held to the limits signing in is held
  to, and is the page's to count, as it is for signing in
  (`change_password.feature`, the web layer's). It is checked as signing in
  checks it, so an account brought over by the import, still holding the hash it
  had there, changes its password with the one it had there (`sign_in.feature`).

  Whether the new password has been breached is asked only once the one the
  account has now has matched, and with nothing held open while it is asked,
  for the reason setting a password gives: a transaction held open across a
  request to another site holds a database connection doing nothing.

  Every link to set a password that was made before the password was changed
  is spent by it, as it is by setting one: a link still sitting in an inbox
  would be a way to change it again, and a reader changes their password most
  often because somebody else might have it. Made strictly before, as setting
  one says, because a link asked for in the moment the password changed cannot
  be told apart from one asked for just after.

  The account's email address is sent an email saying the password was
  changed, so that an owner who did not change it finds out. What it says is
  the email writer's. A change that is refused sends nothing.

  A change carries no request id. Sent again after it was kept, because its
  answer was lost, it gives a password the account no longer has, and is
  refused as a wrong one: the reader who changed it knows the new one, and
  signs in with it.

  Changing the password answers with the account, so that whoever asked can
  end every other session that account has, keeping the one it was asked
  from. Ending them is the web layer's, and is specified with the page
  (`change_password.feature`, the web layer's).

  The website asked from is the one the email is written from, so one that is
  not the site's is refused, and nothing is changed. The account is named by
  the session, so one that is no account's id is a mistake in whatever asked,
  and is refused.

  These scenarios run against Postgres, with the application's event store and
  read models, a password hasher, and a breached password check the scenario
  can fill; and with asking for a way back in and setting a new password stood
  up beside changing one, as they are in the application, for the links a
  change spends.

  Background:
    Given the application's asking for a way back in
    And the application's setting of new passwords
    And the application's changing of passwords
    And the moment "2026-09-19T10:00:00Z"

  Rule: The right password and a sound new one change it

    Scenario: The account keeps the new password
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "staple battery horse correct" is the password of the account for "someone@example.com"

    Scenario: The old password is no longer the account's
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "correct horse battery staple" is not the password of the account for "someone@example.com"

    Scenario: The account keeps a hash, and not the password
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then nothing kept for the account for "someone@example.com" contains "staple battery horse correct"

    Scenario: Passwords typed with spaces around them are taken without them
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "  correct horse battery staple  "
      And the new password is given as "  staple battery horse correct  "
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "staple battery horse correct" is the password of the account for "someone@example.com"

    Scenario: An account brought over by the import changes its password with the one it had there
      Given the imported password for "someone@example.com" was "correct horse battery staple"
      And "someone@example.com" has an account brought over by the import
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "staple battery horse correct" is the password of the account for "someone@example.com"

    Scenario: Changing it answers with the account
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is answered with the account for "someone@example.com"

  Rule: The account's email address is told

    Scenario: A new password known to have been breached emails nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And "staple battery horse correct" is known to have been breached
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then nothing is queued to be sent

    Scenario: An email saying the password was changed is queued for the account's address
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then the email "Email.PasswordChanged" is queued for "someone@example.com"

    # Changing the password revokes every key the account has (the domain's
    # set_new_password.feature), and an app using one stops working. The page
    # changed on goes to the profile, which says nothing, so the email says it.
    Scenario: An account whose keys were revoked is emailed that they were
      Given the application's creating of API keys
      And "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And "someone@example.com" has made a key labelled "Scoreboard"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then the email "Email.PasswordChangedKeysRevoked" is queued for "someone@example.com"

    Scenario: An account whose keys were revoked is not emailed the one that says nothing of them
      Given the application's creating of API keys
      And "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And "someone@example.com" has made a key labelled "Scoreboard"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then the email "Email.PasswordChanged" is not queued for "someone@example.com"

  Rule: Changing the password spends every link to set one made before it

    Scenario: A link to set a password asked for before the change no longer works
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And a way back in is asked for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      And a minute has passed
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      And the reader signed in to the account for "someone@example.com" has changed its password
      When the new password "a different long password" is set with that link
      Then it is refused with "Link.NoLongerWorks"

  Rule: A password that is not the account's is refused, and asks nothing more

    Scenario: A wrong password is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "not the right password"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "ChangePassword.WrongPassword"

    Scenario: A wrong password changes nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "not the right password"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "correct horse battery staple" is the password of the account for "someone@example.com"

    Scenario: A wrong password asks nothing about the new one
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "not the right password"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then nothing was asked of the breached password check

    Scenario: A wrong password emails nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "not the right password"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then nothing is queued to be sent

    Scenario: Any password is refused for an account with no password
      Given "someone@example.com" has an account, confirmed with Google
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "ChangePassword.WrongPassword"

    Scenario: An account with no password is left without one
      Given "someone@example.com" has an account, confirmed with Google
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then the account for "someone@example.com" has no password

    Scenario: A forgotten account is refused as a wrong password is
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to that account changes its password
      Then it is refused with "ChangePassword.WrongPassword"

    Scenario: An account not yet confirmed is refused as a wrong password is
      Given "someone@example.com" has an account, not confirmed
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "ChangePassword.WrongPassword"

    Scenario: A password changed elsewhere while the new one is asked about is not replaced
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password of the account for "someone@example.com" is changed to "another correct horse" while the new one is asked about
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "ChangePassword.WrongPassword"

    Scenario: A change sent again once it was kept is refused as a wrong password
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      And the reader signed in to the account for "someone@example.com" has changed its password
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "ChangePassword.WrongPassword"

  Rule: The new password must break none of its own rules

    Scenario Outline: A new password that breaks a rule is refused for it
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "<password>"
      And the new password is confirmed as "<confirmation>"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | password                     | confirmation                 | code                         |
        | too short                    | too short                    | Password.TooShort            |
        | staple battery horse correct | staple battery horse corerct | Password.ConfirmationDiffers |

    Scenario: A new password known to have been breached is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And "staple battery horse correct" is known to have been breached
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Password.Breached"

    Scenario: A breached new password typed with spaces around it is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And "staple battery horse correct" is known to have been breached
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "  staple battery horse correct  "
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Password.Breached"

    Scenario: A new password that breaks a rule changes nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "too short"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "correct horse battery staple" is the password of the account for "someone@example.com"

  Rule: Asking from a website that is not the site's, or for no account's id, is refused

    Scenario: Changing from another website is refused
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the asking is from "example.com"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then it is refused with "Website.Unknown"

    Scenario: Changing from another website emails nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the asking is from "example.com"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then nothing is queued to be sent

    Scenario: Changing from another website changes nothing
      Given "someone@example.com" has an account, confirmed
      And the password of the account for "someone@example.com" is "correct horse battery staple"
      And the asking is from "example.com"
      And the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account for "someone@example.com" changes its password
      Then "correct horse battery staple" is the password of the account for "someone@example.com"

    Scenario: Changing the password of something that is not an account's id is refused
      Given the password the account has now is given as "correct horse battery staple"
      And the new password is given as "staple battery horse correct"
      When the reader signed in to the account written as "account/nothing" changes its password
      Then it is refused with "Id.Malformed"
