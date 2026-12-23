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
  a script (`cli/database_access.feature`), which keeps the
  switch where the site can read it without the database
  (`file_database_access.feature`), and is turned on by the same script.

  The administrator may also give words for readers
  (`cli/database_access.feature`), and the page says them in place of its usual
  sentence that the site is down for maintenance. They are put on the page as
  text, whatever is in them.

  The estimate is the minutes the script was given, counted from the moment it
  was turned off or from the moment it was last moved, and the page says how
  many remain, rounded up, so that a
  reader is never told "0 minutes" while the site is still down. Once the
  estimate has passed the page says it is taking longer than estimated and the
  site will be back soon, since a count of nothing is a promise nobody can
  keep. A program is told to ask again in five minutes, since by then the
  estimate is the administrator's to revise and asking more often only adds
  load to a site that is down. Nothing about where the database is or what is
  being done to it is told to the reader.

  Nobody is emailed about it. The administrator turned it off, and an email to
  say so is the outage email (`database_unavailable.feature`) sent about
  something the administrator did.

  The site's own stylesheet and scripts are still served, since they are files
  and not the database, so that the page is still the site's.

  These scenarios ask the running site, whose switch is set through its test
  control as the script would set it, for its home page and its API. What the
  database was or was not asked, and what happens where it cannot be reached
  as well, are in `specs/web-units/serving/maintenance.feature`, which can count the
  questions put to a database of its own and make it fail.

  Background:
    Given the server's clock reads "2026-10-13T10:00:00Z"

  Rule: A page asked for while access is off says the site is down for maintenance

    Scenario: A page says the site is unavailable
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the reader is told the site is unavailable

    Scenario: A page says it is for maintenance
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the page says the site is down for maintenance

    Scenario: A page says how many minutes are expected
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the page says the site is expected back in 30 minutes

    Scenario: A page does not say the server failed
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the page does not say the server failed

    Scenario: A page is still a page of the site
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the page has the site's header and footer

    @browser
    Scenario: A page's words are in the reader's language
      Given a browser that asks for "en-XA"
      And database access is turned off for 30 minutes
      When the page at "/" is opened
      Then every word in the page's content is in the test locale

    Scenario: A page of nothing but words is also the maintenance page
      Given database access is turned off for 30 minutes
      When the sign in page is requested
      Then the page says the site is down for maintenance

  Rule: The minutes remaining count down from when access was turned off

    The site's clock goes on running from the moment it was told the time, so
    where a count is read it is read half a minute past the minute it is about,
    and a few milliseconds either way cannot change it.

    Scenario: Ten minutes later the page says twenty
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:10:30Z"
      When the home page is asked for
      Then the page says the site is expected back in 20 minutes

    Scenario: A part of a minute counts as the minute
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:29:30Z"
      When the home page is asked for
      Then the page says the site is expected back in 1 minute

    Scenario: After the estimate the page says it is taking longer
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:31:00Z"
      When the home page is asked for
      Then the page says it is taking longer than expected

    Scenario: After the estimate the page gives no minutes
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:31:00Z"
      When the home page is asked for
      Then the page does not say how many minutes are expected

  Rule: A program is told by a code, and how long to wait

    Scenario: An API request says it is for maintenance
      Given database access is turned off for 30 minutes
      When the tournaments are asked for through the API
      Then the route answers that the site is unavailable
      And the answer says "Database.Maintenance"

    Scenario: The answer says how long to wait in seconds
      Given database access is turned off for 30 minutes
      When the tournaments are asked for through the API
      Then the answer says to wait 1800 seconds before asking again

    Scenario: The answer says the minutes expected
      Given database access is turned off for 30 minutes
      When the tournaments are asked for through the API
      Then the answer says 30 minutes are expected

    Scenario: After the estimate the answer says to try again in five minutes
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:31:00Z"
      When the tournaments are asked for through the API
      Then the answer says to wait 300 seconds before asking again

  Rule: The database is not used while access is off

    Scenario: A reader with a session is neither signed out nor told who they are
      Given "someone@example.com" has an account, confirmed
      And the reader holds a session as "someone@example.com"
      And database access is turned off for 30 minutes
      When the home page is asked for
      Then the answer does not take the session cookie away
      And the account menu does not offer the account's own pages

  Rule: The site's own files are still served

    Scenario: The stylesheet is served
      Given database access is turned off for 30 minutes
      When the site's stylesheet is asked for
      Then the stylesheet is served

  Rule: The health check is still answered

    The process is well and uses no database to say so, and a balancer or a
    monitor that was told otherwise for the whole of the maintenance would
    take it out of service or page somebody for what was done on purpose.

    Scenario: The health check says the site is well
      Given database access is turned off for 30 minutes
      When the site's health check is asked for
      Then the health check says the site is well

  Rule: The site works again the moment access is turned on

    Scenario: A page is answered once access is turned on
      Given database access is turned off for 30 minutes
      And database access is turned on
      When the home page is asked for
      Then the home page is answered

    Scenario: A page does not say it is for maintenance once access is turned on
      Given database access is turned off for 30 minutes
      And database access is turned on
      When the home page is asked for
      Then the page does not say the site is down for maintenance

    Scenario: The site is not restarted
      Given database access is turned off for 30 minutes
      And the home page is asked for
      And database access is turned on
      When the home page is asked for
      Then the home page is answered

  Rule: Moving the expected return changes what is said, counting from then

    The minutes are counted from the moment they are given, whether access is
    being turned off or the return moved (`cli/database_access.feature`), so a
    reader is told what the administrator last said.

    Scenario: The page says the minutes from now
      Given database access is turned off for 30 minutes
      And the expected return is moved to 45 minutes from now
      When the home page is asked for
      Then the page says the site is expected back in 45 minutes

    Scenario: The count goes on from when it was moved
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:20:00Z"
      And the expected return is moved to 45 minutes from now
      And the server's clock reads "2026-10-13T10:30:30Z"
      When the home page is asked for
      Then the page says the site is expected back in 35 minutes

    Scenario: Moving it after the first estimate has passed brings the count back
      Given database access is turned off for 30 minutes
      And the server's clock reads "2026-10-13T10:31:00Z"
      And the expected return is moved to 60 minutes from now
      When the home page is asked for
      Then the page says the site is expected back in 60 minutes

    Scenario: Moving it again says the last
      Given database access is turned off for 30 minutes
      And the expected return is moved to 45 minutes from now
      And the expected return is moved to 10 minutes from now
      When the home page is asked for
      Then the page says the site is expected back in 10 minutes

    Scenario: An API request is told how long to wait by the new minutes
      Given database access is turned off for 30 minutes
      And the expected return is moved to 45 minutes from now
      When the tournaments are asked for through the API
      Then the answer says to wait 2700 seconds before asking again

  Rule: Turning access off again says the new estimate

    Scenario: A second estimate replaces the first
      Given database access is turned off for 30 minutes
      And database access is turned off for 90 minutes
      When the home page is asked for
      Then the page says the site is expected back in 90 minutes

  Rule: Words for readers take the place of the usual sentence

    Scenario: A page tells the reader the words
      Given database access is turned off for 30 minutes with the words "Back after the move"
      When the home page is asked for
      Then the page tells the reader "Back after the move"

    Scenario: A page does not also say the usual sentence
      Given database access is turned off for 30 minutes with the words "Back after the move"
      When the home page is asked for
      Then the page does not say the site is down for maintenance

    Scenario: A page still says how many minutes are expected
      Given database access is turned off for 30 minutes with the words "Back after the move"
      When the home page is asked for
      Then the page says the site is expected back in 30 minutes

    Scenario: A page puts the words on as text
      Given database access is turned off for 30 minutes with the words "<b>Back</b>"
      When the home page is asked for
      Then the page does not hold the markup "<b>Back</b>"

    Scenario: A page without words says the usual sentence
      Given database access is turned off for 30 minutes
      When the home page is asked for
      Then the page says the site is down for maintenance

    Scenario: An API request is told the words
      Given database access is turned off for 30 minutes with the words "Back after the move"
      When the tournaments are asked for through the API
      Then the answer says the words are "Back after the move"

    Scenario: Moving the return keeps the words
      Given database access is turned off for 30 minutes with the words "Back after the move"
      And the expected return is moved to 45 minutes from now
      When the home page is asked for
      Then the page tells the reader "Back after the move"

    Scenario: Moving the return with words changes them
      Given database access is turned off for 30 minutes with the words "Back after the move"
      And the expected return is moved to 45 minutes from now with the words "Back tomorrow"
      When the home page is asked for
      Then the page tells the reader "Back tomorrow"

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

    Scenario: An administrator is answered
      Given the reader holds a session as "admin@example.com"
      And database access is turned off for 30 minutes
      When the status of database access is requested
      Then the route answers with the status of database access

    Scenario: Somebody who is not an administrator is told the site is unavailable
      Given the reader holds a session as "someone@example.com"
      And database access is turned off for 30 minutes
      When the status of database access is requested
      Then the route answers that the site is unavailable

    Scenario: Somebody who is not signed in is told the site is unavailable
      Given database access is turned off for 30 minutes
      When the status of database access is requested
      Then the route answers that the site is unavailable

    Scenario: An administrator is not let through to any other route
      Given the reader holds a session as "admin@example.com"
      And database access is turned off for 30 minutes
      When the tournaments are asked for through the API
      Then the route answers that the site is unavailable

