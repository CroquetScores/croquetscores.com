Feature: The administrator is told when the database cannot be reached

  When a request finds the database gone, the site answers the reader that it
  is unavailable, and the administrator is told by email. What answers the
  reader is said elsewhere (`database_unavailable.feature`); this is the
  telling.

  Every other email the site sends goes through the email queue, which is in
  the database and so is down with it. This one is written by the site's email
  writer and handed straight to whatever sends email. And how long ago the
  administrator was last told is kept in the running site's own memory, since
  that is the one place still there when the database is not.

  The administrator is told at most once in each interval the site is set to
  wait, counted from the moment the request that found the database gone was
  stamped with, rather than from whatever a clock says when the email goes. An
  interval either side of the last telling, not only after it: two requests
  stamped a moment apart can be told of out of order, and should tell once
  between them, and a request stamped far ahead must not keep every request
  after it quiet for as long as it is ahead.

  Whatever goes wrong with the telling is logged, and goes no further: the
  reader is owed the answer to what they asked, which is that it cannot be
  done just now, and not an account of an email that could not be sent. A try
  that failed counts as a try, since a mail server that is down as well would
  otherwise be asked again by every request while the database is down, which
  is when the site can least afford it. A request that was never stamped has
  no moment to count from, so it is logged and counts as nothing.

  Telling does not wait for the email to go, so that a mail provider that is
  slow or does not answer cannot hold up a reader the site is already unable
  to help. Whatever does wait for it, as the scenarios here do, waits for
  everything told so far to have been sent or to have failed; how long it is
  willing to wait is its own to say.

  These scenarios ask an example route, with the site's own stamping and
  placing laid over it, to tell the administrator of each request it is sent,
  as the site's answer to a failure will. They write with the site's email
  writer, offering English and German, and send with a stand-in that keeps
  what it is handed.

  Background:
    Given the site's administrator's email address is "administrator@example.com"
    And the site's emails are sent from "site@example.com"
    And the site waits 30 minutes between emails about the database

  Rule: The administrator is told of the request that found the database gone

    Scenario: The administrator is emailed
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then 1 email is sent to "administrator@example.com"

    Scenario: The email says the database cannot be reached
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" says the database cannot be reached

    Scenario: The email is from the site's own address
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" is from "site@example.com"

    Scenario: The email names the moment the request was stamped with
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" names the moment "2026-09-18T09:00:00.000Z"

    Scenario: The email says how long the site waits before telling again
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" names an interval of 30 minutes

    Scenario: The email is sent at the moment the request was stamped with
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" was sent at "2026-09-18T09:00:00.000Z"

  Rule: The email is written in English, as the website the request was served as

    The administrator reads what the site is written in, not whatever the
    reader who was turned away asked for. And the site is one server for every
    website, so the administrator is told as the site is called where the
    request found it out.

    Scenario: The email is in English
      Given a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the email sent to "administrator@example.com" is in English

    Scenario: The email calls the site what the website the request was served as calls it
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it was addressed to "gateballscores.com"
      When it tells the administrator
      Then the email sent to "administrator@example.com" calls the site "Gateball Scores"

  Rule: Nobody is told where the site has no administrator

    Scenario: No email is sent
      Given the site has no administrator
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then no email is sent

    Scenario: Nothing is logged
      Given the site has no administrator
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then nothing is logged

  Rule: The administrator is told at most once in each interval either side of the last telling

    Scenario: A second request within the interval does not tell again
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:29:59Z"
      When it tells the administrator
      Then 1 email is sent to "administrator@example.com"

    Scenario: A request a whole interval later tells again
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:30:00Z"
      When it tells the administrator
      Then 2 emails are sent to "administrator@example.com"

    Scenario: The interval is counted from the last telling, not the first request
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:20:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:30:00Z"
      When it tells the administrator
      Then 2 emails are sent to "administrator@example.com"

    Scenario: A request stamped a moment before the last telling does not tell again
      Given a request stamped at "2026-09-18T09:10:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then 1 email is sent to "administrator@example.com"

    Scenario: A request stamped an interval before a telling far ahead tells again
      Given a request stamped at "2026-09-18T10:00:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then 2 emails are sent to "administrator@example.com"

    Scenario: The interval is what the site is set to wait
      Given the site waits 5 minutes between emails about the database
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And a request stamped at "2026-09-18T09:05:00Z"
      When it tells the administrator
      Then 2 emails are sent to "administrator@example.com"

  Rule: What goes wrong with the telling is logged, and counts as a try

    Scenario: An email that cannot be sent is logged
      Given emails cannot be sent
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then an error is logged

    Scenario: An email that could not be sent is not tried again within the interval
      Given emails cannot be sent
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And emails can be sent again
      And a request stamped at "2026-09-18T09:10:00Z"
      When it tells the administrator
      Then no email is sent

    Scenario: An email that could not be sent is tried again an interval later
      Given emails cannot be sent
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And emails can be sent again
      And a request stamped at "2026-09-18T09:30:00Z"
      When it tells the administrator
      Then 1 email is sent to "administrator@example.com"

    Scenario: An email whose sender breaks down is logged
      Given the email sender breaks down
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then an error is logged

    Scenario: An email that cannot be written is logged
      Given the email writer has no languages to write in
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then an error is logged

    Scenario: An email that cannot be written is not sent
      Given the email writer has no languages to write in
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then no email is sent

    Scenario: A request placed on no website cannot be written for, and is logged
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it was never placed on a website
      When it tells the administrator
      Then an error is logged

    Scenario: A request placed on no website counts as a try
      Given a request stamped at "2026-09-18T09:00:00Z"
      And it was never placed on a website
      And it tells the administrator
      And a request stamped at "2026-09-18T09:10:00Z"
      When it tells the administrator
      Then no email is sent

  Rule: A request never stamped is logged, and counts as nothing

    Scenario: A request never stamped is logged
      Given a request that was never stamped
      When it tells the administrator
      Then an error is logged

    Scenario: A request never stamped is logged where the site has no administrator
      Given the site has no administrator
      And a request that was never stamped
      When it tells the administrator
      Then an error is logged

    Scenario: A request never stamped sends nothing
      Given a request that was never stamped
      When it tells the administrator
      Then no email is sent

    Scenario: A request never stamped does not keep the next one from telling
      Given a request that was never stamped
      And it tells the administrator
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then 1 email is sent to "administrator@example.com"

  Rule: Telling does not wait for the email to go

    Scenario: The request is done with while the email is held up
      Given emails are held up
      And a request stamped at "2026-09-18T09:00:00Z"
      When it tells the administrator
      Then the request is done with at once

    Scenario: Waiting for what was told does not end while an email is held up
      Given emails are held up
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      When what was told is waited for
      Then the wait has not ended

    Scenario: Waiting for what was told ends once the email has gone
      Given emails are held up
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      And emails are let go
      When what was told is waited for
      Then the wait has ended

    Scenario: Waiting for what was told ends once the email has failed
      Given emails cannot be sent
      And a request stamped at "2026-09-18T09:00:00Z"
      And it tells the administrator
      When what was told is waited for
      Then the wait has ended

    Scenario: Waiting when nothing was told ends at once
      When what was told is waited for
      Then the wait has ended
