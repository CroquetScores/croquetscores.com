@postgres
Feature: Forgetting an account, asked for and then confirmed

  A reader signed in to an account can have it forgotten: its name and email
  address replaced for good, by rewriting the events that hold them and the
  Google account linked to it, with every one of its events kept and its key
  kept (`domain/accounts/account/forget/forget.feature`). It cannot be undone,
  so it is asked for twice over.

  The first asking is signed in, and sends a link to the account's own email
  address, which works for 15 minutes. So whoever asks has to be able to read
  the account's email as well as be signed in to it. The second is following
  that link, signed in to the same account, and saying so.

  The link is short because what it does cannot be undone, and one that sat in
  an inbox for days would be a way to forget the account for whoever came
  across it. It is made for forgetting and nothing else: a link the site made
  for anything else forgets nothing, however it is sent. And it works only for
  the account it was sent for, and only for a reader signed in to that account:
  followed signed in as somebody else, it forgets nothing.

  Every refusal is `Link.NoLongerWorks`, whether the link has expired, was
  altered, was made for something else, or names another account than the
  reader's. There is nothing to be had for any of them — a new link is asked
  for from the account, not traded for an old one — so there is nothing to
  tell them apart for.

  Forgetting answers with the account forgotten, so that whoever asked can end
  every session it has: the account can no longer be signed in to at all, and
  a browser still holding a session for it should not look as though it were.

  The site's last administrator is not forgotten, and is refused with
  `ForgetAccount.LastAdministrator`, since nobody could then give the role
  again. The administrators are held while forgetting is judged, so that the
  last two forgetting themselves at once take turns, and one is left.

  The account is named by the session, so one that is no account's id is a
  mistake in whatever asked, and is refused, as is asking from a website that
  is not the site's. Asking for an account the store has never heard of, or one
  forgotten already, sends nothing.

  These scenarios run against Postgres, with the application's event store and
  read models, and read the link out of the email the email queue holds.

  Background:
    Given the application's forgetting of accounts
    And the moment "2026-09-19T10:00:00Z"
    And "someone@example.com" has an account, confirmed

  Rule: Asking sends a link to the account's own address, and forgets nothing

    Scenario: Asking sends a link to confirm forgetting
      When the reader signed in to the account for "someone@example.com" asks to forget it
      Then the email "Email.ConfirmForgetting" is queued for "someone@example.com"

    Scenario: The link works for 15 minutes
      When the reader signed in to the account for "someone@example.com" asks to forget it
      Then the email queued for "someone@example.com" stops working at "2026-09-19T10:15:00Z"

    Scenario: Asking forgets nothing
      When the reader signed in to the account for "someone@example.com" asks to forget it
      Then there is an account for "someone@example.com"

    Scenario: Asking for an account forgotten already sends nothing
      Given the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to that account asks to forget it
      Then it is not refused
      And nothing is queued to be sent

    Scenario: Asking for an account the store has never heard of sends nothing
      When the reader signed in to an account nobody has asks to forget it
      Then it is not refused
      And nothing is queued to be sent

    Scenario: Asking for an account written as something that is not an account's id is refused
      When the reader signed in to the account written as "account/nothing" asks to forget it
      Then it is refused with "Id.Malformed"

    Scenario: Asking from a website that is not the site's is refused
      Given the asking is from "example.net"
      When the reader signed in to the account for "someone@example.com" asks to forget it
      Then it is refused with "Website.Unknown"

  Rule: Confirming with the link, signed in to its account, forgets it

    Scenario: The account is forgotten
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then there is no account for "someone@example.com"

    Scenario: Forgetting answers with the account forgotten
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      And the account for "someone@example.com" is taken hold of
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then it is answered with that account

    Scenario: An account written as something that is not an account's id is refused
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account written as "account/nothing" forgets it with that link
      Then it is refused with "Id.Malformed"

  Rule: The link works once, for 15 minutes, and for its own account signed in

    Scenario: A link a minute short of 15 minutes old forgets the account
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      And the moment "2026-09-19T10:14:00Z"
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then there is no account for "someone@example.com"

    Scenario: A link a minute over 15 minutes old is refused
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      And the moment "2026-09-19T10:16:00Z"
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link followed signed in to another account is refused
      Given "other@example.com" has an account, confirmed
      And the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "other@example.com" forgets it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link followed signed in to another account forgets neither
      Given "other@example.com" has an account, confirmed
      And the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "other@example.com" forgets it with that link
      Then there is an account for "someone@example.com"

    Scenario: A link altered forgets nothing
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link in that email is altered
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link to confirm an address forgets nothing
      Given a link to confirm the email address, sent to "someone@example.com"
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then it is refused with "Link.NoLongerWorks"

    Scenario: A link used once does not work again
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      And the account for "someone@example.com" is taken hold of
      And the reader signed in to that account has forgotten it with that link
      When the reader signed in to that account forgets it with that link
      Then it is refused with "Link.NoLongerWorks"

  Rule: The site's last administrator cannot be forgotten

    Background:
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"

    Scenario: The last administrator is refused
      Given the reader signed in to the account for "admin@example.com" has asked to forget it
      And the link emailed to "admin@example.com" is taken out of it
      When the reader signed in to the account for "admin@example.com" forgets it with that link
      Then it is refused with "ForgetAccount.LastAdministrator"

    Scenario: The last administrator is not forgotten
      Given the reader signed in to the account for "admin@example.com" has asked to forget it
      And the link emailed to "admin@example.com" is taken out of it
      When the reader signed in to the account for "admin@example.com" forgets it with that link
      Then there is an account for "admin@example.com"

    Scenario: An administrator who is not the last is forgotten
      Given "someone@example.com" has been given the role "Administrator"
      And the reader signed in to the account for "admin@example.com" has asked to forget it
      And the link emailed to "admin@example.com" is taken out of it
      When the reader signed in to the account for "admin@example.com" forgets it with that link
      Then there is no account for "admin@example.com"

    Scenario: An account that is no administrator is forgotten while there is one
      Given the reader signed in to the account for "someone@example.com" has asked to forget it
      And the link emailed to "someone@example.com" is taken out of it
      When the reader signed in to the account for "someone@example.com" forgets it with that link
      Then there is no account for "someone@example.com"

    Scenario: Of the last two forgetting at once, one is refused
      Given "someone@example.com" has been given the role "Administrator"
      And the reader signed in to the account for "admin@example.com" is to forget it
      And the reader signed in to the account for "someone@example.com" is to forget it
      When the two forgettings are sent at once
      Then one of them is refused with "ForgetAccount.LastAdministrator"

    Scenario: Of the last two forgetting at once, one is left
      Given "someone@example.com" has been given the role "Administrator"
      And the reader signed in to the account for "admin@example.com" is to forget it
      And the reader signed in to the account for "someone@example.com" is to forget it
      When the two forgettings are sent at once
      Then 1 of "admin@example.com" and "someone@example.com" has an account
