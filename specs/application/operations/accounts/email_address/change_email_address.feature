@postgres
Feature: Moving an account to another email address, asked for and then confirmed

  A reader signed in to an account can move it to another email address. It is
  asked for by the reader signed in, for the account they are signed in to,
  with the password the account has now, and it takes effect only once
  whoever reads mail at the new address has said so. Which account the reader
  is signed in to is the web layer's to say, from the session.

  The password is asked for because being signed in is not enough: a browser
  left signed in would otherwise let whoever picked it up move the account to
  an address of their own, and with it the way back in. It is checked as
  signing in checks it (`sign_in.feature`), before anything is sent, and one
  that is not the account's is refused with `ChangeEmailAddress.WrongPassword`.
  So is every password given for an account that has none, because its reader
  has only ever signed in with Google: they set one by the way back in first
  (`set_new_password.feature`).

  The new address's rules are the command's own, and asked on the way in: the
  rules registering asks (`register_account.feature`). The address the account
  has already, however it is written, is refused with
  `ChangeEmailAddress.Unchanged`, since there is nowhere to move it.

  An account is only moved to an address its owner has shown they can read, as
  an account is only confirmed at one (`confirm_email_address.feature`): an
  address mistyped, or somebody else's, must not become the account's, and
  with it every way back in to it. So asking sends a link to the new address,
  and moves nothing.

  Asking answers the same whoever the new address belongs to, and never says
  whether it has an account: which addresses have accounts must not be found
  out by asking to move to them, any more than by registering. An address that
  has an account already is sent an email saying so, in place of a link. An
  address whose account has been forgotten has none, and is sent a link as any
  other would be.

  Asking writes to an address the reader typed, which need not be theirs, so
  the new address is held to the limit every other email the site writes to
  somebody is held to (`reset_password.feature`): at most 3 an hour, counted by
  the address and by its account between them, since an address is counted by
  its keyed hash before it has an account and by the account after, and both
  are the one inbox.
  Otherwise a reader who knows their own password could have the site fill
  anybody's inbox. Past the limit nothing is sent, and asking answers as it
  always does.

  The link works for 24 hours, as a link to confirm an address does, and once.
  It is made for moving this account to this address and nothing else, and
  says so where it cannot be changed: a link the site made for anything else
  moves nothing, however it is sent. It works only for the account it was sent
  for, and only for a reader signed in to that account. Every refusal of it is
  `Link.NoLongerWorks`, whatever the reason, as forgetting's are
  (`forget_account.feature`): there is nothing to be had for any of them.

  What a link is worth is asked before it is used, so that the page it opens
  can say which address the account will move to without moving it.

  An address may have been given to another account between the asking and
  the confirming, by somebody registering it. Confirming then is refused with
  `ChangeEmailAddress.Taken`, and nothing moves. Saying so tells nobody
  anything they could not find out: whoever confirms has shown they read mail
  at that address, and the account there is theirs to know about.

  Once moved, the account is found by its new address and not its old, and
  the old one is free to be registered again. The old address is sent an email
  saying the account has moved, and to where, so that an owner who did not
  move it finds out while they can still read mail for the account.

  The account is named by the session, so one that is no account's id is a
  mistake in whatever asked, and is refused, as is a website that is not the
  site's, since what is written is written from it.

  These scenarios run against Postgres, with the application's event store and
  read models and a password hasher, and read the link out of the email the
  email queue holds.

  Background:
    Given the application's changing of email addresses
    And the moment "2026-09-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed
    And the password of the account for "someone@example.com" is "correct horse battery staple"
    And the password the account has now is given as "correct horse battery staple"

  Rule: Asking with the right password sends a link to the new address, and moves nothing

    Scenario: Asking sends a link to confirm the new address
      Given the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.ConfirmNewEmailAddress" is queued for "sam@example.org"

    Scenario: The link works for 24 hours
      Given the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email queued for "sam@example.org" stops working at "2026-09-20T10:00:00Z"

    Scenario: Asking moves nothing
      Given the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then there is an account for "someone@example.com"

    Scenario: Asking sends nothing to the account's own address
      Given the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing is queued for "someone@example.com"

  Rule: An address that has an account already is told so, and asking answers the same

    Scenario: Asking to move to an address with an account is answered as any other
      Given "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is not refused

    Scenario: The address is sent an email saying it has an account already
      Given "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.AlreadyHasAnAccount" is queued for "sam@example.org"

    Scenario: The address is sent no link
      Given "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.ConfirmNewEmailAddress" is not queued for "sam@example.org"

    Scenario: The address is told at the address as its account has it
      Given "Sam@Example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.AlreadyHasAnAccount" is queued for "Sam@Example.org"

    Scenario: What the address is told goes with its account when that is forgotten
      Given "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the account for "sam@example.org" has been forgotten
      Then nothing is queued for "sam@example.org"

    Scenario: An address whose account is not yet confirmed is told it has an account
      Given "sam@example.org" has an account, not confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.AlreadyHasAnAccount" is queued for "sam@example.org"

    Scenario: An address whose account was forgotten is sent a link
      Given "sam@example.org" has an account, confirmed
      And the account for "sam@example.org" has been forgotten
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.ConfirmNewEmailAddress" is queued for "sam@example.org"

    Scenario: An address whose account is forgotten just after it is found is sent a link
      Given "sam@example.org" has an account, confirmed
      And the account for "sam@example.org" is forgotten just after it is found by its address
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.ConfirmNewEmailAddress" is queued for "sam@example.org"

  Rule: The new address is sent at most 3 emails an hour

    Scenario: An address with no account written to 3 times in the last hour is sent nothing more
      Given "sam@example.org" has been written to 3 times in the last hour
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing more is queued for "sam@example.org"

    Scenario: An address with an account sent 3 emails in the last hour is sent nothing more
      Given "sam@example.org" has an account, confirmed
      And "sam@example.org" has been registered 3 times in the last hour
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing more is queued for "sam@example.org"

    Scenario: An address written to before its account was made counts against it
      Given "sam@example.org" has been written to 3 times in the last hour
      And "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing more is queued for "sam@example.org"

    Scenario: Each asking counts toward the limit
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it 3 times
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then 3 emails are queued for "sam@example.org"

    Scenario: Telling an address it has an account already counts toward the limit
      Given "sam@example.org" has an account, confirmed
      And the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it 3 times
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then 3 emails are queued for "sam@example.org"

    Scenario: Past the limit, asking answers as it always does
      Given "sam@example.org" has been written to 3 times in the last hour
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is not refused

  Rule: A password that is not the account's is refused, and sends nothing

    Scenario: A wrong password is refused
      Given the password the account has now is given as "not the right password"
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is refused with "ChangeEmailAddress.WrongPassword"

    Scenario: A wrong password sends nothing
      Given the password the account has now is given as "not the right password"
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing is queued to be sent

    Scenario: A password typed with spaces around it is the password
      Given the password the account has now is given as "  correct horse battery staple  "
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then the email "Email.ConfirmNewEmailAddress" is queued for "sam@example.org"

    Scenario: Any password is refused for an account with no password
      Given "google@example.com" has an account, confirmed with Google
      And the new address is given as "sam@example.org"
      When the reader signed in to the account for "google@example.com" asks to move it
      Then it is refused with "ChangeEmailAddress.WrongPassword"

    Scenario: A forgotten account is refused as a wrong password is
      Given the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      And the new address is given as "sam@example.org"
      When the reader signed in to that account asks to move it
      Then it is refused with "ChangeEmailAddress.WrongPassword"

    Scenario: An account the store has never heard of is refused as a wrong password is
      Given the new address is given as "sam@example.org"
      When the reader signed in to an account nobody has asks to move it
      Then it is refused with "ChangeEmailAddress.WrongPassword"

  Rule: The new address must break none of its own rules, and must not be the account's own

    Scenario: An address that breaks a rule is refused for it
      Given the new address is given as "sam@example"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is refused with "Request.Invalid"
      And the first rule broken is "EmailAddress.NoDomain"

    Scenario Outline: The account's own address is refused, however it is written
      Given the new address is given as "<address>"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is refused with "ChangeEmailAddress.Unchanged"

      Examples:
        | address                 |
        | someone@example.com     |
        | Someone@Example.com     |
        |   someone@example.com   |

    Scenario: A refused address sends nothing
      Given the new address is given as "sam@example"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then nothing is queued to be sent

  Rule: What asks is the site, for an account

    Scenario: An account written as something that is not an account's id is refused
      Given the new address is given as "sam@example.org"
      When the reader signed in to the account written as "account/nothing" asks to move it
      Then it is refused with "Id.Malformed"

    Scenario: Asking from a website that is not the site's is refused
      Given the new address is given as "sam@example.org"
      And the asking is from "example.net"
      When the reader signed in to the account for "someone@example.com" asks to move it
      Then it is refused with "Website.Unknown"

    Scenario: Moving with an account written as something that is not an account's id is refused
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account written as "account/nothing" moves it with that link
      Then it is refused with "Id.Malformed"

    Scenario: Moving from a website that is not the site's is refused
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And the asking is from "example.net"
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "Website.Unknown"

    Scenario: Asking what a link is worth with an account written as something that is not an account's id is refused
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account written as "account/nothing" asks what that moving link is worth
      Then it is refused with "Id.Malformed"

  Rule: What a link is worth is said without moving anything

    Scenario: A link that works says the address it moves to
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that moving link is worth
      Then it is worth moving to "sam@example.org"

    Scenario: Asking what a link is worth moves nothing
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" asks what that moving link is worth
      Then there is an account for "someone@example.com"

    Scenario: A link that does not work is worth nothing
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And 25 hours have passed
      When the reader signed in to the account for "someone@example.com" asks what that moving link is worth
      Then it is worth nothing

    Scenario: A link is worth nothing to a reader signed in to another account
      Given "other@example.com" has an account, confirmed
      And the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "other@example.com" asks what that moving link is worth
      Then it is worth nothing

  Rule: Confirming with the link, signed in to its account, moves it

    Scenario: The account is found by its new address
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then there is an account for "sam@example.org"

    Scenario: The account is no longer found by its old address
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then there is no account for "someone@example.com"

    Scenario: It is the same account at the new address
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to that account moves it with that link
      Then the account for "sam@example.org" is that account

    Scenario: Moving answers with the account moved
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to that account moves it with that link
      Then it is answered with that account

    Scenario: The account signs in at its new address with the password it had
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then "correct horse battery staple" is the password of the account for "sam@example.org"

    Scenario: The old address is sent an email saying the account has moved
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then the email "Email.EmailAddressChanged" is queued for "someone@example.com"

    Scenario: The old address can be registered again
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And the reader signed in to that account has moved it with that link
      When a registration for "someone@example.com" is sent
      Then the account for "someone@example.com" is not that account

  Rule: A link works once, for 24 hours, for its own account, and for nothing else

    Scenario: A link used after 23 hours still works
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And 23 hours have passed
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then there is an account for "sam@example.org"

    Scenario: A link used after 25 hours no longer works
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And 25 hours have passed
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link does not work twice
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And the reader signed in to that account has moved it with that link
      When the reader signed in to that account moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link asked for before another move no longer works after it
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And the new address is given as "sam@example.net"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.net" is taken out of it
      And the reader signed in to that account has moved it with that link
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to that account moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link used signed in to another account no longer works
      Given "other@example.com" has an account, confirmed
      And the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "other@example.com" moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link used signed in to another account moves neither
      Given "other@example.com" has an account, confirmed
      And the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      When the reader signed in to the account for "other@example.com" moves it with that link
      Then there is no account for "sam@example.org"

    Scenario: A link to confirm an email address moves nothing
      Given a link to confirm the email address, sent to "someone@example.com"
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link made for something else moves nothing, even carrying a move's reference
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And a link to confirm forgetting, carrying what the link emailed to "sam@example.org" carries
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link that is no link moves nothing
      Given the link in hand is "not a link"
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link is no longer worth anything once its account is forgotten
      Given the account for "someone@example.com" is taken hold of
      And the new address is given as "sam@example.org"
      And the reader signed in to that account has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to that account moves it with that link
      Then it is refused with "Link.NoLongerWorks"

  Rule: An address given to another account meanwhile is not moved to

    Scenario: Confirming is refused when the address has been registered since
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And "sam@example.org" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then it is refused with "ChangeEmailAddress.Taken"

    Scenario: Nothing moves when the address has been registered since
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And "sam@example.org" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then there is an account for "someone@example.com"

    Scenario: Nothing is written to the old address when the address has been registered since
      Given the new address is given as "sam@example.org"
      And the reader signed in to the account for "someone@example.com" has asked to move it
      And the link emailed to "sam@example.org" is taken out of it
      And "sam@example.org" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves it with that link
      Then nothing is queued for "someone@example.com"
