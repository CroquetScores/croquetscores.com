@postgres
Feature: The site says so when it cannot reach its database

  Everything the site knows is in its database: the events, what is read from
  them, the sessions, the email queue. When it cannot be reached — it is
  restarting, the network between has gone, the connections have run out —
  there is nothing a page can honestly show, and nothing a reader or a program
  could have done differently.

  That is not the server being built wrongly (`errors.feature`), and it is not
  the reader's mistake. It is the site being unable to answer just now, and it
  is said as that, with `Database.Unreachable`: the reader is told the site is
  unavailable and to try again later, and a program is told the same by code,
  so that it can wait and ask again rather than give up or report a fault in
  what it sent.

  Only the database being gone is the database being unreachable. A call to
  another service that fails while a request holds its connection is that
  service failing, and a request that is merely waiting for a connection
  because every one is busy is the site being busy: neither is the reader told
  the database is down, nor the administrator emailed that it is.

  Nothing about the database is told to the reader. What went wrong, and where
  the database is, is for whoever reads the log.

  The administrator is emailed, but not through the email queue, which is in
  the database and so is down with it. The email goes straight to whatever
  sends email, and how long ago the administrator was last told is kept in
  the running site's own memory, since there is nowhere else to keep it. At
  most one is sent in each stretch of time the site is set to wait, 30
  minutes where nobody has said otherwise
  (`DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES`). How that email is written
  and counted is `database_outage.feature`'s to say; how the setting is read is
  said here, as the TypeScript feature says it.

  Memory is a weaker place to count from than the database, and the
  difference is accepted. A site that is restarted forgets, so a restart in
  the middle of an outage may send one more; and where more than one copy of
  the site is running, each counts for itself and may send one. That is a few
  emails, and a count that needed the database could not be kept when it
  matters.

  Nothing stays unavailable. Each request asks for a connection afresh, so
  everything works again the moment the database answers, with nobody having
  to lift anything.

  Only what needs a route of its own is here: a failure inside a request, a
  write the database is lost part way through, and a slow mail provider. The
  rest is asked of the running site, in `specs/web/common/database-unavailable`.
  These scenarios have a database of their own, which the scenario can take
  down and bring back, and use the same example routes as `errors.feature`.
  That a request nobody handles is the server failing is said there too, and
  that a failure only the database's own is emailed in its own words is said
  in `error_report.feature`; both are kept here as well, since here they are
  what is not the database being down.

  Background:
    Given the application is built with the site's own events and read models

  Rule: Writing is refused as readily as reading

    The rest of this rule is in `specs/web/common/database-unavailable`.

    Scenario: A page that was part way through writing when the database went is refused whole
      Given an example page that writes twice to the database
      And the database goes after the first write
      When the example page is asked for
      Then the reader is told the site is unavailable
      And nothing the page wrote is there when the database is back

  Rule: How long the site waits is set in its configuration

    The rest of this rule is in `specs/web/common/database-unavailable`.

    Scenario Outline: A setting that is not a whole number of minutes stops the site starting
      Given the database unreachable email interval is "<setting>"
      When the configuration is loaded
      Then the configuration is refused
      And the configuration names the setting "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES"

      Examples:
        | setting |
        | 0       |
        | -5      |
        | 2.5     |
        | 5m      |
        | soon    |

  Rule: The reader is answered without waiting for the administrator to be told

    A mail provider that is slow, or does not answer, must not be what the
    reader waits on while the site is already unable to do what they asked.

    Scenario: A page is answered while the email is still being sent
      Given the site's administrator's email address is "administrator@example.com"
      And emails are held up
      And the database cannot be reached
      And an example page that reads from the database
      When the example page is asked for
      Then the reader is told the site is unavailable

  Rule: A failure that only looks like the database is not told as the database

    Scenario: A call to another service that fails inside a request is still the server failing
      Given an example page that fails reaching another service while it holds the database
      When the example page is asked for
      Then the page says the server failed
      And the page does not say the site is unavailable

    Scenario: It is told to the administrator as the site failing, not as the database being down
      Given the site's administrator's email address is "administrator@example.com"
      And an example page that fails reaching another service while it holds the database
      When the example page is asked for
      Then the email sent to "administrator@example.com" says the site failed
      And the email sent to "administrator@example.com" does not say the database cannot be reached

  Rule: A failure that is not the database is still the server failing

    The two must not be confused. Calling every failure "unavailable" would
    tell a reader to try again later about a fault that trying again will not
    mend, and would hide it from the administrator's own eye.

    Scenario: A request nobody handles is still the server failing while the database is up
      Given an example API route that sends the example command for the range it is given
      And an example range
      And it starts at 1
      And it ends at 5
      When the example range is sent to the example route
      Then the route answers that the server failed
      And the answer gives a reference to find it by

    Scenario: A query the database refuses is still the server failing
      Given an example page that asks the database for something that is not there
      When the example page is asked for
      Then the page says the server failed
      And the page does not say the site is unavailable

  Rule: A site whose every connection is busy says it is busy, and says how busy

    A request that waited for a connection and was given none is not an error
    in the site, and logging it as one buried the log under a hundred of them
    when a program scanned the public pages. It is answered as the site being
    unable to answer just now, as an unreachable database is, but it is told
    apart in the log, by a warning that says how many connections the pool
    holds, how many are free and how many requests are waiting, which is what
    whoever reads it needs to see whether the limit is too low or something is
    holding connections.

    The administrator is not emailed: the database is not down.

    Scenario: A request that waited for a connection is told the site is busy
      Given every connection to the database is in use
      When a page is asked for
      Then the site says it is unavailable
      And the answer says to try again later

    Scenario: A busy site is not logged as an unhandled error
      Given every connection to the database is in use
      When a page is asked for
      Then no unhandled error is logged

    Scenario: A busy site is logged as a warning
      Given every connection to the database is in use
      When a page is asked for
      Then a warning is logged that the connections were all in use

    Scenario: The warning says how many connections the pool holds
      Given every connection to the database is in use
      When a page is asked for
      Then the warning says how many connections the pool holds

    Scenario: The warning says how many are free
      Given every connection to the database is in use
      When a page is asked for
      Then the warning says how many connections are free

    Scenario: The warning says how many requests are waiting
      Given every connection to the database is in use
      When a page is asked for
      Then the warning says how many requests are waiting

    Scenario: The administrator is not told the database is down
      Given every connection to the database is in use
      When a page is asked for
      Then the administrator is not emailed
