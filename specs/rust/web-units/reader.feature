Feature: Who the reader of a request is

  The account menu asks who the reader is, so that it can offer the ways in
  or the account's own pages, and every page that is somebody's own asks
  before it shows anything. So every request says who its reader is: the
  account they are signed in to, if any, whether that account has a password,
  and whether it holds the Administrator role.

  The way of telling is given to the site rather than found by it. In life it
  reads the session cookie; a scenario with no database to keep sessions in
  hands in one of its own, and says with it that a reader is signed in without
  anybody having signed in. These scenarios are told by that one, which reads
  a cookie of the scenarios' own, and by ways of telling of their own where
  they need one to do something it does not.

  What is asked here is what the site keeps of the answer, and not what any
  page makes of it: that is asked of the running site, in `specs/web/`.

  Rule: The reader is who the way of telling says

    Scenario: A reader who is signed in to nothing is nobody
      Given the site is told who is reading by what the scenarios set
      When a reader asks for a page
      Then the reader is not signed in
      And the reader is signed in to no account
      And the reader is known
      And the reader has no password
      And the reader is not an administrator

    Scenario: A reader the scenarios sign in is signed in
      Given the site is told who is reading by what the scenarios set
      And the reader is signed in
      When a reader asks for a page
      Then the reader is signed in
      And the reader is signed in to the scenarios' own account
      And the reader is known
      And the reader has a password
      And the reader is not an administrator

    # What answers a failure with a page is laid outside the pages, and sees
    # the answer rather than the request, yet shows the account menu.
    Scenario: The answer says who was asking as well as the page
      Given the site is told who is reading by what the scenarios set
      And the reader is signed in
      When a reader asks for a page
      Then the answer says the reader is signed in to the scenarios' own account

    Scenario: A reader whose account has no password is said to have none
      Given the site is told who is reading by what the scenarios set
      And the reader is signed in
      And the reader's account is said to have no password
      When a reader asks for a page
      Then the reader is signed in to the scenarios' own account
      And the reader has no password

    Scenario: A reader the way of telling says is an administrator is one
      Given the site is told who is reading by a way of telling that says the reader is an administrator
      When a reader asks for a page
      Then the reader is an administrator

    # Where the site is put together with nothing to tell by, a cookie that
    # would have said somebody is signed in says nothing.
    Scenario: Where there is nothing to tell by, nobody is signed in
      Given the site is told who is reading by nothing
      And the reader is signed in
      When a reader asks for a page
      Then the reader is not signed in
      And the reader is known

  Rule: The reader is asked about once, as the request arrives

    In life, asking is reading a session from the database, so a page that
    asks twice must not ask the database twice.

    Scenario: A page that asks who its reader is twice has the way of telling asked once
      Given the site is told who is reading by a way of telling that counts how often it is asked
      When a reader asks for a page that asks who its reader is twice
      Then the way of telling was asked once

  Rule: What the way of telling says back to the browser is sent

    Reading a session is using one, so what reads it may want to say so back
    to the browser, as a session that is renewed each time it is used does.

    Scenario: What the way of telling says back is in the answer
      Given the site is told who is reading by a way of telling that says something back to the browser
      When a reader asks for a page
      Then the answer carries what the way of telling said back

    Scenario: What the way of telling says back is sent beside what the page says
      Given the site is told who is reading by a way of telling that says something back to the browser
      When a reader asks for a page that sets a cookie of its own
      Then the answer carries what the way of telling said back
      And the answer carries the page's own cookie

    # A browser keeps the last of two cookies of one name, so a page that
    # takes away the session it was asked in, as signing out does, has to be
    # read after the renewal of that session, as Fastify sends them.
    Scenario: What the page says is sent after what the way of telling says back
      Given the site is told who is reading by a way of telling that says something back to the browser
      When a reader asks for a page that takes away the session cookie
      Then the page's taking away of the session cookie comes last

  Rule: A database out of reach is not the same as nobody

    Sessions are in the database, so a database that cannot be reached leaves
    the site not knowing who is asking, which is not the same as nobody. The
    failure is answered as any other is; what is kept is that whatever answers
    it must not say either way.

    Scenario: A reader whose session cannot be read is not known
      Given the site is told who is reading by a way of telling that cannot reach the database
      When a reader asks for a page
      Then the page is not shown
      And the failure handed on is "Database.Unreachable"
      And the reader is not known
      And the reader is not signed in

    Scenario: A failure that is not the database leaves the reader known
      Given the site is told who is reading by a way of telling that fails
      When a reader asks for a page
      Then the page is not shown
      And the failure handed on is "Spec.Failed"
      And the reader is known
