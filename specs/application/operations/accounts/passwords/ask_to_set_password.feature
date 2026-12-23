@postgres
Feature: Asking for a link to set a password on an account that has none

  An account made by signing in with Google has no password
  (`sign_in_with_google.feature`). Its reader, signed in, can ask for one to be
  set, and is sent a link to do it at the account's own email address. It is
  asked for by the reader signed in, for the account they are signed in to:
  which account that is, is the web layer's to say, from the session.

  A link rather than setting the password straight away, because being signed
  in is not enough (`change_password.feature`, to come): a browser left signed in would
  otherwise let whoever picked it up give the account a password its owner
  does not know. Whoever asks has to read the account's mail as well.

  The email is its own, `Email.SetPassword`, saying the account has no
  password and that the link sets one, rather than the forgot password email,
  which says a password was forgotten. The link is the one that email carries
  all the same: a link to set a new password, working for an hour. That it is
  spent once it is used, and sets a password by the rules any password is set
  by, is setting a new password's to hold it to (`set_new_password.feature`,
  to come).

  An account that has a password already is refused with
  `AskToSetPassword.HasPassword`, and sent nothing: its reader changes it with
  the one it has (`change_password.feature`, to come), or asks for a way back in if they
  have forgotten it (`reset_password.feature`, to come). An account that has been
  forgotten is sent nothing, since there is nobody left to send it to, and
  nothing is counted against it, since a count of emails written to somebody
  forgotten is something kept about them. Neither is an account the store has
  never heard of, nor one whose address nobody has confirmed: the link would
  give an account a password before anybody had shown its address is theirs.

  Asking counts toward how often the address may be written to, with the
  emails registering, the forgot password page and the new confirmation link
  page send, since all of them fill the same inbox: at most 3 an hour. Past
  the limit nothing is sent, and asking answers as it always does. An asking
  sent twice — because an answer was lost on its way back — carries the same
  request id both times, and the second sends nothing more.

  Nothing about the account changes until the link is used.

  The website asked from is the one the email is written from and its link
  points to, so one that is not the site's is refused, as it is when
  registering, and nothing is sent. The account is named by the session, so
  one that is no account's id is a mistake in whatever asked, and is refused.

  These scenarios run against Postgres, with the application's event store and
  read models, and read what was sent out of the email queue.

  Background:
    Given the application's asking to set a password
    And the application's setting of new passwords
    And the application's registering
    And the moment "2026-09-19T10:00:00Z"

  Rule: Asking sends a link to set a password to the account's own address

    Scenario: Asking sends the email for setting a password
      Given "someone@example.com" has an account, confirmed with Google
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the email "Email.SetPassword" is queued for "someone@example.com"

    Scenario: The email carries a link
      Given "someone@example.com" has an account, confirmed with Google
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the email queued for "someone@example.com" carries a link

    Scenario: The link works for an hour
      Given "someone@example.com" has an account, confirmed with Google
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the email queued for "someone@example.com" stops working at "2026-09-19T11:00:00Z"

    Scenario: The link sets a password
      Given "someone@example.com" has an account, confirmed with Google
      And setting a password has been asked for by the reader signed in to the account for "someone@example.com"
      And the link emailed to "someone@example.com" is taken out of it
      When the new password "a different long password" is set with that link
      Then "a different long password" is the password of the account for "someone@example.com"

    Scenario: Asking changes nothing about the account
      Given "someone@example.com" has an account, confirmed with Google
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the account for "someone@example.com" has no password

  Rule: An account that has a password is refused, and sent nothing

    "Has an account, confirmed" is an account confirmed with a password, as
    confirming an address gives one.

    Scenario: An account with a password is refused
      Given "someone@example.com" has an account, confirmed
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then it is refused with "AskToSetPassword.HasPassword"

    Scenario: An account with a password is sent nothing
      Given "someone@example.com" has an account, confirmed
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then nothing is queued to be sent

  Rule: A forgotten account is sent nothing

    Scenario: A forgotten account is sent nothing
      Given "someone@example.com" has an account, confirmed with Google
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When setting a password is asked for by the reader signed in to that account
      Then nothing is queued to be sent

    Scenario: A forgotten account has nothing counted against it
      Given "someone@example.com" has an account, confirmed with Google
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When setting a password is asked for by the reader signed in to that account
      Then nothing has been counted as written to that account

  Rule: An account nobody can be signed in to is sent nothing

    Scenario: An account the store has never heard of is sent nothing
      When setting a password is asked for by the reader signed in to an account nobody has
      Then nothing is queued to be sent

    Scenario: An account the store has never heard of is answered as any asking is
      When setting a password is asked for by the reader signed in to an account nobody has
      Then it is not refused

    Scenario: An account the store has never heard of has nothing counted against it
      When setting a password is asked for by the reader signed in to an account nobody has
      Then nothing has been counted as written to that account

    Scenario: An account not yet confirmed is sent nothing
      Given "someone@example.com" has an account, not confirmed
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then nothing is queued to be sent

  Rule: An address is sent at most 3 emails an hour

    Scenario: An account sent 3 emails in the last hour is sent nothing more
      Given "someone@example.com" has an account, confirmed with Google
      And "someone@example.com" has been registered 3 times in the last hour
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then nothing more is queued for "someone@example.com"

    Scenario: Asking counts toward the limit
      Given "someone@example.com" has an account, confirmed with Google
      And setting a password has been asked for by the reader signed in to the account for "someone@example.com" 3 times
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then 3 emails are queued for "someone@example.com"

    Scenario: An hour later, the link is sent again
      Given "someone@example.com" has an account, confirmed with Google
      And "someone@example.com" has been registered 3 times in the last hour
      And an hour and a minute have passed
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the email "Email.SetPassword" is queued for "someone@example.com"

  Rule: An asking sent twice sends one email

    Scenario: The same asking sent twice queues one email
      Given "someone@example.com" has an account, confirmed with Google
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      And the same asking to set a password is sent again
      Then one email is queued for "someone@example.com"

  Rule: Asking from a website that is not the site's, or for no account's id, is refused

    Scenario: Asking from another website is refused
      Given "someone@example.com" has an account, confirmed with Google
      And the asking is from "example.com"
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then it is refused with "Website.Unknown"

    Scenario: Asking from another website sends nothing
      Given "someone@example.com" has an account, confirmed with Google
      And the asking is from "example.com"
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then nothing is queued to be sent

    Scenario: Asking for something that is not an account's id is refused
      When setting a password is asked for by the reader signed in to the account written as "account/nothing"
      Then it is refused with "Id.Malformed"

    Scenario: An asking made with no request id is refused where it is made
      When an asking to set a password is made with no request id
      Then making it is refused with "AskToSetPassword.RequestIdMissing"

  Rule: A request id is a retry only of an asking to set a password

    The request id is whatever the address the form was sent to says, so the
    id of another kind of request can be carried as easily as the form's own.
    Taken for a retry, it would be answered as though the asking had been done
    when nothing had. So what is remembered is the id together with the kind of
    request it came with, and only the same request sent again finds it.

    Scenario: An asking carrying the request id of a registration is sent its link
      Given "someone@example.com" has an account, confirmed with Google
      And a registration for "someone.else@example.com" is sent an email
      And the next asking carries the request id of that registration
      When setting a password is asked for by the reader signed in to the account for "someone@example.com"
      Then the email "Email.SetPassword" is queued for "someone@example.com"
