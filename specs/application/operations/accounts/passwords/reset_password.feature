@postgres
Feature: Asking for a way back in to an account

  A reader who cannot sign in gives the email address they registered with,
  and is answered the same whoever it belongs to: which addresses have
  accounts must not be found out by asking. So nothing here answers anything.
  What differs is only what is sent to the address, which only its owner
  reads:

    - an address with a confirmed account is sent a link to set a new
      password, which works for an hour;
    - an address whose account is registered and not confirmed is sent the
      link to confirm it again, because an account waiting to be confirmed has
      no password to replace: its password is given by whoever confirms the
      address (`confirm_email_address.feature`), and until then there is nothing
      to set anew;
    - an address with no account is sent a link to register instead, since
      whoever asked has no account to get back into and may have meant to make
      one.

  A forgotten account is an address with no account: it is not found by its
  old address, and its reader is sent the same as anybody else's. One
  forgotten just after it was found is one too, as it would have been had it
  been looked for a moment later.

  Nothing in the answer says which it was, and the work is the same shape
  whichever it is: an account is looked up and loaded, counted, linked to, and
  one email queued and counted, an address with no account having an account
  nobody has to stand in for its own. What is left to tell them apart is
  reading an account's events where it has some, and queuing nothing for an
  address that has been sent the link to register as often as it may be.

  The address's own rules are asked on the way in, as every command's are. An
  address that is not one cannot be emailed at all, and whoever typed it is
  owed the chance to fix it — which says nothing about who has an account,
  since the rules are the same for every address ever typed.

  An account is sent at most 3 emails an hour, counted together with the ones
  registering, the new confirmation link page and asking to set a password
  send, since all of them fill the same inbox. An address with no account is
  counted too, by the keyed hash it is found by rather than by the address
  itself, so that nothing kept holds an address anybody could read; and what
  was counted by the address before it had an account still counts once it
  has one, since it is the same inbox. Past the limit nothing is sent, and the
  asking answers exactly as it always does: a limit that said it had been
  reached would say the address was worth asking about.

  The link to register is held to less: an address is sent it at most twice a
  day, and 10 times in all.

  An asking sent twice — because an answer was lost on its way back — carries
  the same request id both times, and the second finds the first and answers
  as it did, sending nothing more.

  The website asked from is the one the email is written from and its link
  points to, so one that is not the site's is refused, as it is when
  registering, whoever the address belongs to, and nothing is sent.

  These scenarios run against Postgres, with the application's event store and
  read models, and read what was sent out of the email queue.

  Background:
    Given the application's asking for a way back in
    And the application's registering
    And the moment "2026-09-19T10:00:00Z"

  Rule: A confirmed account is sent a link to set a new password

    Scenario: A confirmed account is sent a link to set a new password
      Given "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the email "Email.SetNewPassword" is queued for "someone@example.com"

    Scenario: The email carries a link
      Given "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the email queued for "someone@example.com" carries a link

    Scenario: The link works for an hour
      Given "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the email queued for "someone@example.com" stops working at "2026-09-19T11:00:00Z"

    Scenario: The link goes to the address the account holds
      Given "Someone@Example.com" has an account, confirmed
      When a way back in is asked for "SOMEONE@example.com"
      Then the email "Email.SetNewPassword" is queued for "Someone@Example.com"

    Scenario: Nothing about the account changes
      Given "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the account for "someone@example.com" has recorded 2 events

  Rule: An account that is not confirmed is sent the link to confirm it

    Scenario: An unconfirmed account is sent the link to confirm it again
      Given "someone@example.com" has an account, not confirmed
      When a way back in is asked for "someone@example.com"
      Then the email "Email.ConfirmAddressAgain" is queued for "someone@example.com"

    Scenario: It is sent no link to set a password
      Given "someone@example.com" has an account, not confirmed
      When a way back in is asked for "someone@example.com"
      Then nothing of the kind "Email.SetNewPassword" is queued

  Rule: An address with no account is sent a link to register

    Scenario: An address nobody has registered is sent a link to register
      When a way back in is asked for "nobody@example.com"
      Then the email "Email.RegisterInstead" is queued for "nobody@example.com"

    Scenario: An account forgotten just after it is found is sent a link to register
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" is forgotten just after it is found by its address
      When a way back in is asked for "someone@example.com"
      Then the email "Email.RegisterInstead" is queued for "someone@example.com"

    Scenario: An account forgotten just after it is found is sent no link to set a password
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" is forgotten just after it is found by its address
      When a way back in is asked for "someone@example.com"
      Then nothing of the kind "Email.SetNewPassword" is queued

    Scenario: A forgotten account's address is sent the same
      Given "someone@example.com" has an account, confirmed
      And the account for "someone@example.com" has been forgotten
      When a way back in is asked for "someone@example.com"
      Then the email "Email.RegisterInstead" is queued for "someone@example.com"

  Rule: An address that breaks its own rules is refused with it

    Scenario Outline: An address that is not one is refused
      When a way back in is asked for "<address>"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | address             | code                  |
        |                     | EmailAddress.Missing  |
        | someone.example.com | EmailAddress.NoAt     |
        | someone@example     | EmailAddress.NoDomain |

    Scenario: An address that is not one is sent nothing
      When a way back in is asked for "someone.example.com"
      Then nothing is queued to be sent

  Rule: Asking from a website that is not the site's is refused whoever the address belongs to

    Scenario: Asking from another website for an address with an account is refused
      Given "someone@example.com" has an account, confirmed
      And the asking is from "example.com"
      When a way back in is asked for "someone@example.com"
      Then it is refused with "Website.Unknown"

    Scenario: Asking from another website for an address with no account is refused the same
      Given the asking is from "example.com"
      When a way back in is asked for "nobody@example.com"
      Then it is refused with "Website.Unknown"

    Scenario: Asking from another website sends nothing
      Given "someone@example.com" has an account, confirmed
      And the asking is from "example.com"
      When a way back in is asked for "someone@example.com"
      Then nothing is queued to be sent

  Rule: An address is sent at most 3 emails an hour

    Scenario: An account sent 3 emails in the last hour is sent nothing more
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been registered 3 times in the last hour
      When a way back in is asked for "someone@example.com"
      Then nothing more is queued for "someone@example.com"

    Scenario: Asking counts toward the limit
      Given "someone@example.com" has an account, confirmed
      And a way back in has been asked for "someone@example.com" 3 times
      When a way back in is asked for "someone@example.com"
      Then 3 emails are queued for "someone@example.com"

    Scenario: Past the limit, asking answers as it always does
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been registered 3 times in the last hour
      When a way back in is asked for "someone@example.com"
      And a way back in is asked for "nobody@example.com"
      Then the two askings answer the same

    Scenario: An address with no account is held to the limit too
      Given "nobody@example.com" has been written to 3 times in the last hour
      When a way back in is asked for "nobody@example.com"
      Then nothing more is queued for "nobody@example.com"

    Scenario: An address written another way counts toward the same limit
      Given "nobody@example.com" has been written to 3 times in the last hour
      When a way back in is asked for "  NOBODY@Example.com  "
      Then nothing more is queued to be sent, to any address

    Scenario: What was counted by an address before it had an account still counts
      Given "someone@example.com" has been written to 3 times in the last hour
      And "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then nothing more is queued for "someone@example.com"

    Scenario: An hour later, a way back in is sent again
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been registered 3 times in the last hour
      And an hour and a minute have passed
      When a way back in is asked for "someone@example.com"
      Then the email "Email.SetNewPassword" is queued for "someone@example.com"

  Rule: An address with no account is sent the link to register at most twice a day, and 10 times in all

    The hourly limit alone lets an address be sent 72 emails a day, and the
    person who reads them may never have asked: anybody can type an address
    that is not theirs. The link to register says the same thing every time
    and does not stop working, so a second is for the first having been lost,
    and more than a few tell their reader nothing. Emails nobody asked for are
    marked as spam, which harms the delivery of every email the site sends.

    The day is the 24 hours before the asking, and not a day of the calendar.
    The 10 are counted over all the time there has been, so an address that
    has had them is never sent another; its owner can still register. Both
    limits are over all the websites together, since they fill the same inbox.
    Only the link to register is held to them: whoever registers after being
    sent it has an account, and is sent what an account is sent.

    Scenario Outline: The first asking is sent a link to register
      Given the asking is from "<website>"
      When a way back in is asked for "nobody@example.com"
      Then the email "Email.RegisterInstead" is queued for "nobody@example.com"

      Examples:
        | website            |
        | croquetscores.com  |
        | gateballscores.com |

    Scenario: A second asking the same day is sent it again
      Given a way back in is asked for "nobody@example.com"
      When a way back in is asked for "nobody@example.com"
      Then 2 emails are queued for "nobody@example.com"

    Scenario Outline: A third asking the same day is sent nothing
      Given the asking is from "<website>"
      And a way back in has been asked for "nobody@example.com" 2 times
      And 23 hours have passed
      When a way back in is asked for "nobody@example.com"
      Then 2 emails are queued for "nobody@example.com"

      Examples:
        | website            |
        | croquetscores.com  |
        | gateballscores.com |

    Scenario: Askings from one website count on the other
      Given the asking is from "gateballscores.com"
      And a way back in has been asked for "nobody@example.com" 2 times
      And the asking is from "croquetscores.com"
      When a way back in is asked for "nobody@example.com"
      Then 2 emails are queued for "nobody@example.com"

    Scenario: The address written another way counts as the same address
      Given "nobody@example.com" has been written to 2 times in the last hour
      When a way back in is asked for "NOBODY@Example.com"
      Then nothing more is queued to be sent, to any address

    Scenario: Another address is still sent its own
      Given a way back in has been asked for "nobody@example.com" 2 times
      When a way back in is asked for "nobody.else@example.com"
      Then the email "Email.RegisterInstead" is queued for "nobody.else@example.com"

    Scenario: Past the day's limit, asking answers as it always does
      Given a way back in has been asked for "nobody@example.com" 2 times
      When a way back in is asked for "nobody@example.com"
      Then the two askings answer the same

    Scenario: More than a day later, the link to register is sent again
      Given a way back in has been asked for "nobody@example.com" 2 times
      And 25 hours have passed
      When a way back in is asked for "nobody@example.com"
      Then 3 emails are queued for "nobody@example.com"

    Scenario: An address sent it 9 times is sent it a tenth
      Given "nobody@example.com" has been written to 9 times in the last hour
      And 1000 hours have passed
      When a way back in is asked for "nobody@example.com"
      Then the email "Email.RegisterInstead" is queued for "nobody@example.com"

    Scenario: An address sent it 10 times is never sent it again
      Given "nobody@example.com" has been written to 10 times in the last hour
      And 1000 hours have passed
      When a way back in is asked for "nobody@example.com"
      Then nothing more is queued for "nobody@example.com"

    Scenario: Whoever registers after 2 in a day is sent a link to set a new password
      Given "someone@example.com" has been written to 2 times in the last hour
      And "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the email "Email.SetNewPassword" is queued for "someone@example.com"

    Scenario: Whoever registers after 10 in all is sent a link to set a new password
      Given "someone@example.com" has been written to 10 times in the last hour
      And 1000 hours have passed
      And "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      Then the email "Email.SetNewPassword" is queued for "someone@example.com"

  Rule: An asking sent twice sends one email

    Scenario: The same asking sent twice queues one email
      Given "someone@example.com" has an account, confirmed
      When a way back in is asked for "someone@example.com"
      And the same asking is sent again
      Then one email is queued for "someone@example.com"

    Scenario: An asking made with no request id is refused where it is made
      When an asking for a way back in is made with no request id
      Then making it is refused with "ResetPassword.RequestIdMissing"

  Rule: A request id is a retry only of an asking for a way back in

    The request id is whatever the address the form was sent to says, so the
    id of another kind of request can be carried as easily as the form's own.
    Taken for a retry, it would be answered as though the asking had been done
    when nothing had. So what is remembered is the id together with the kind of
    request it came with, and only the same request sent again finds it.

    Scenario: An asking carrying the request id of a registration is sent its link
      Given "someone@example.com" has an account, confirmed
      And a registration for "someone.else@example.com" is sent an email
      And the next asking carries the request id of that registration
      When a way back in is asked for "someone@example.com"
      Then the email "Email.SetNewPassword" is queued for "someone@example.com"
