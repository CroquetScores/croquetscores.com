@postgres
Feature: The site says so when its database access is turned off for maintenance

  Some maintenance cannot be done with the site using its database: a
  migration that rewrites a table, a restore, a move to another server. The
  site is then to be unavailable on purpose, for a stretch of time somebody
  has estimated, and it is to say so rather than be found failing.

  That is the site being unavailable as it is when its database cannot be
  reached (`database_unavailable.feature`), except that nobody has to guess. It
  is said by the same page and answered with the same status, with what is
  known added to it: that it is for maintenance, and about how many minutes
  until the site is back. A program is told by a code of its own,
  `Database.Maintenance`, so that it can tell a stretch somebody planned from
  an outage nobody did, and is told how long to wait by the same header.

  The site does not use its database at all while access is off: not to read a
  page, not to look up a session, not to record that a request was handled. The
  one exception is the page where an administrator turns access on again, and
  what it asks of the site, where the session is looked up so that only an
  administrator is let through (`database_status.feature`). It is turned off by
  a script (`cli/database_access.feature`), which keeps the switch where the
  site can read it without the database (`file_database_access.feature`), and
  is turned on by the same script.

  The administrator may also give words for readers, and the page says them in
  place of its usual sentence that the site is down for maintenance. They are
  put on the page as text, whatever is in them.

  The estimate is the minutes the script was given, counted from the moment it
  was turned off or from the moment it was last moved, and the page says how
  many remain, rounded up, so that a reader is never told "0 minutes" while
  the site is still down. Once the estimate has passed the page says it is
  taking longer than estimated and the site will be back soon, since a count
  of nothing is a promise nobody can keep. A program is told to ask again in
  five minutes, since by then the estimate is the administrator's to revise
  and asking more often only adds load to a site that is down. Nothing about
  where the database is or what is being done to it is told to the reader.

  Nobody is emailed about it. The administrator turned it off, and an email to
  say so is the outage email (`database_outage.feature`) sent about something
  the administrator did.

  The site's own stylesheet and scripts are still served, since they are files
  and not the database, so that the page is still the site's.

  Only what cannot be asked of a running site is here: what the database was
  asked, which the database itself tells, and what happens where it cannot be
  reached. The rest is in `specs/web/common/maintenance`. These scenarios use
  the same example routes as `errors.feature`. What answers a page that could
  not reach its database while access is on is the answer to a failure, which
  is `errors.feature`'s to say; here it is only seen not to be maintenance.

  Background:
    Given the application is built with the site's own events and read models
    And the server's clock reads "2026-10-13T10:00:00Z"

  Rule: A program is told by a code, and how long to wait

    Scenario: A command is not accepted
      Given a validator registered for the example command
      And a handler registered for the example command
      And database access is turned off for 30 minutes
      And an example API route that sends the example command for the range it is given
      And an example range
      And it starts at 1
      And it ends at 5
      When the example range is sent to the example route
      Then the route answers that the site is unavailable
      And the answer says "Database.Maintenance"

  Rule: The database is not used while access is off

    Scenario: A page asks the database nothing
      Given database access is turned off for 30 minutes
      And an example page that reads from the database
      When the example page is asked for
      Then the database was asked nothing

    Scenario: A reader with a session is not looked up
      Given "someone@example.com" has an account, confirmed
      And the reader is signed in as "someone@example.com"
      And database access is turned off for 30 minutes
      And an example page that reads from the database
      When the example page is asked for
      Then the database was asked nothing

    Scenario: No request is recorded as handled
      Given a validator registered for the example command
      And a handler registered for the example command
      And database access is turned off for 30 minutes
      And an example API route that sends the example command for the range it is given
      And an example range
      And it starts at 1
      And it ends at 5
      When the example range is sent to the example route
      Then no request is recorded as handled

    Scenario: Nobody is emailed
      Given database access is turned off for 30 minutes
      And the database cannot be reached
      And an example page that reads from the database
      When the example page is asked for
      Then no email is sent to the administrator

  Rule: An administrator is let through to turn access on again

    The page where an administrator turns access on again, and what it asks of
    the site, are the one place a session is looked up while access is off, so
    that the only way to turn access on is not the script on the machine the
    site runs on (`database_status.feature`). Nobody else is let through, and
    nobody is where the database cannot say who is asking.

    Background:
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      And "someone@example.com" has an account, confirmed
      And the route for the status of database access

    Scenario: An administrator is told the site is unavailable where the database cannot say who they are
      Given the reader is signed in as "admin@example.com"
      And database access is turned off for 30 minutes
      And the database cannot be reached
      When the route for the status of database access is asked for
      Then the route answers that the site is unavailable

  Rule: Maintenance is not the database being down

    Scenario: A database that cannot be reached says so when access is on
      Given database access is turned on
      And the database cannot be reached
      And an example page that reads from the database
      When the example page is asked for
      Then the page does not say the site is down for maintenance

    Scenario: Access off is maintenance whether or not the database can be reached
      Given database access is turned off for 30 minutes
      And the database cannot be reached
      And an example page that reads from the database
      When the example page is asked for
      Then the page says the site is down for maintenance
