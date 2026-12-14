@postgres
Feature: The Rust site, as it is deployed, sends its email, limits its pages and keeps its log

  Three things the TypeScript site does at run time are now done by the Rust
  site program as well (src/bin/site.rs): it sends the email queue every 10
  seconds while it is listening, it refuses an address that asks for more
  pages in a minute than the settings allow, and it keeps a copy of its log at
  Warn and worse in the database for an administrator to read. Each is
  specified on its own (`email_queue_sending.feature`,
  `postgres_email_queue.feature`, `page_rate_limit.feature`,
  `postgres_server_log.feature`), against parts put together by the scenarios
  themselves. Nothing yet says that the site program puts them together: each
  was taken out of the site and every scenario of `specs/rust/web` and of
  `specs/web` still passed.

  These scenarios are of the site as a process, known only by its address, as
  every scenario of `specs/rust/web` is. Every site the harness starts has the
  test control, and a site with the control never sends the queue, as the
  TypeScript site never does, because what it queued is what a scenario reads.
  So the scenarios of sending need a site started with no token, which the
  harness cannot start today: it waits for the control to answer before it
  says a site is up. "A site with no test control" is a site the harness
  starts with no token and waits on its health check for instead; it is the
  one new thing the harness needs. Such a site writes what it sends to files,
  since it is given no mail server, in the folder a site with no mail server
  writes them in: the folder a site can be told to write them in is read only
  by a site with the test control.

  The limit on pages is usually far above what the scenarios ask for, so that
  a run of them from one address is not refused; here a site is told a small
  allowance of its own (`site_told`).

  Rule: A site with no test control sends what is queued

    Scenario: The link to confirm a registration is sent
      Given a site with no test control
      And "someone@example.com" has registered on the register page
      When 11 seconds pass
      Then an email has been written to "someone@example.com"

    Scenario: What is sent is taken out of the queue
      Given a site with no test control
      And "someone@example.com" has registered on the register page
      When 11 seconds pass
      Then nothing is waiting in the email queue

    Scenario: Nothing is sent before the first 10 seconds are up
      Given a site with no test control
      And "someone@example.com" has registered on the register page
      Then no email has been written to "someone@example.com"

  Rule: A site with the test control does not send what is queued

    Scenario: What a registration queued is still queued
      Given "someone@example.com" has registered on the register page
      When 11 seconds pass
      Then the email queue holds an email to "someone@example.com"

  Rule: The site refuses an address that has asked for its allowance of pages

    Scenario: A page past the allowance is refused
      Given a site told it allows 2 page requests a minute
      And the home page has been asked for 2 times from one address
      When the home page is asked for from the same address
      Then the answer is that there have been too many requests

    Scenario: A page within the allowance is answered
      Given a site told it allows 2 page requests a minute
      And the home page has been asked for 1 time from one address
      When the home page is asked for from the same address
      Then the answer is the page

    Scenario: An address nothing answers is counted as a page
      Given a site told it allows 2 page requests a minute
      And a page that is not there has been asked for 2 times from one address
      When the home page is asked for from the same address
      Then the answer is that there have been too many requests

    Scenario: A reader who is signed in is not counted
      Given a site told it allows 2 page requests a minute
      And "someone@example.com" has an account, confirmed, with the password "another horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "another horse battery staple"
      And the home page has been asked for 2 times by the reader
      When the home page is asked for by the reader
      Then the answer is the page

  Rule: What the site logs at Warn and worse is kept in the database

    Scenario: A warning the site logs is kept
      Given a site
      When the register page is sent a form from another site
      And the site has had a second to keep its log
      Then the log kept in the database has an entry "Request failed"

    Scenario: The entry kept carries what the warning carried
      Given a site
      When the register page is sent a form from another site
      And the site has had a second to keep its log
      Then the newest entry kept carries the code "Request.CrossSite"

    Scenario: What the site logs as information is not kept
      Given a site
      When the home page is asked for
      And the site has had a second to keep its log
      Then the log kept in the database has no entry "incoming request"

    Scenario: A warning logged just before the site stops is kept
      Given a site told its own settings
      When the register page is sent a form from another site
      And the site is told to stop
      Then the log kept in the database has an entry "Request failed"
