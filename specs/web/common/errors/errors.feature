Feature: What a failed request is answered with is decided in one place

  Of what a failed request is answered with, this is what a reader or a
  program meets on the running site: a page that is not there, an address of
  the API that is not there, and a body the server cannot read. How a request
  that breaks a rule or fails inside the application is answered is in
  `specs/web-units/serving/errors.feature`, which mounts routes of its own to break.

  Rule: An error page is kept for nobody but the reader it was made for

    An error page wears the same shell as any other page of the site, and the
    shell carries whether the reader is signed in: the account menu opens either
    on the ways in or on the reader's own pages. A cache between the site and
    its readers that kept one would hand the next reader a page saying they are
    somebody. Every other page the site sends says who it is for in its headers;
    these were the ones that did not, and a page nobody thinks of as personal is
    where a mistake like that survives longest.

    Scenario: A page that is not there is kept for the one reader only
      When a page that is not there is asked for
      Then the answer is kept for the one reader only

    Scenario: A page that is not there says what it varies by
      When a page that is not there is asked for
      Then the answer says it varies by the reader's cookies
      And the answer says it varies by the languages the browser asks for

  Rule: A failed API request is kept by nobody

    The API answers to a bearer token or to the session cookie, so what it says
    can be about whoever is asking, and a failure can be too: a refusal names
    the rules the caller's own request broke. None of them is personal yet,
    which is why this is decided now rather than when one is, in the same way
    the error pages were. An error page is kept for the one reader because a
    browser going back to it is worth something; nothing is worth keeping about
    a failure a program asked for, which it asks again for when it wants to
    know. So a failed API request is kept by nobody, the reader included.

    Scenario: An API address that is not there is kept by nobody
      When an API address that is not there is asked for
      Then the answer is kept by nobody

    Scenario: An API request the server could not read is kept by nobody
      When something that cannot be read is sent to an API route
      Then the answer is kept by nobody

  Rule: A body the server cannot read is the caller's mistake, and is not logged as a warning

    The site is asked for addresses it has never had, by programs that send a
    body saying it is JSON and then send none. The server refuses these itself,
    before any route runs, and answers them as unreadable. That is the
    caller's mistake, in the same way a request that breaks a rule is, and a
    warning is for what somebody should look at. A scanner sending a few dozen
    in a few minutes buried the two warnings in a day's log that were worth
    reading, which is the cost of logging them as one.

    It is still logged, as information, so that it is there to be found when it
    is wanted. A failure that is not the caller's reading is not touched by
    this: a reader sent back from Google to an address that did not send them
    is still a warning, because somebody should know.

    Scenario: An empty body that says it is JSON is answered as unreadable
      When an empty body that says it is JSON is sent to an API route
      Then the route answers that it could not be read

    Scenario: An empty body that says it is JSON is not logged as a warning
      When an empty body that says it is JSON is sent to an API route
      Then nothing is logged as a warning

    Scenario: A body that is not JSON is not logged as a warning
      When something that cannot be read is sent to an API route
      Then nothing is logged as a warning

  Rule: An address holding a null character is not there

    A null character is written in an address as "%00", and the site reads it
    back as the character itself. The database refuses any text holding one,
    so an address with one in it, handed to the database to find what it
    names, failed as the server failing: a page of something going wrong for
    whoever asked, and an error in the log for whoever reads it. Programs that
    scan sites send them to see what breaks. No page of the site has one in
    its address, so what is there is nothing, and it is said before any route
    is asked, so that no route has to remember to.

    The query of an address is held to the same rule, since a route that
    searches hands what it was asked to the database in the same way.

    Scenario: A tournament's address holding a null character is not there
      When a tournament's address holding a null character is asked for
      Then the answer is that nothing is there
      And the page does not say the server failed

    Scenario: A tournament's address holding a null character is not logged as a warning
      When a tournament's address holding a null character is asked for
      Then nothing is logged as a warning

    Scenario: An address whose query holds a null character is not there
      When the home page is asked for with "%00" in its query
      Then the answer is that nothing is there

    Scenario: An address of no page holding a null character is answered with the page that says so
      When an address of no page holding a null character is asked for
      Then the answer is that nothing is there
      And the page does not say the server failed

    Scenario: An address of no page holding a null character is not logged as a warning
      When an address of no page holding a null character is asked for
      Then nothing is logged as a warning

    Scenario: An API address holding a null character is answered as the API answers
      When an API address holding a null character is asked for
      Then the answer is that nothing is there
      And the answer says "NotFound"

    Scenario: An escaped percent sign before two noughts is not a null character
      When the home page is asked for with "%2500" in its query
      Then the home page is answered

  Rule: A null character in what is sent is left out

    A null character cannot be seen, and nobody means one in a name, a note,
    a comment or any other text sent to the site. The database refuses any
    text holding one, so a manager's note sent with one in it failed as the
    server failing, and the note was lost. It is left out as the body is read,
    before any route or rule sees it, so that what was sent is kept without it.
    It is left out rather than refused, since it cannot be seen on screen and
    nobody told of one could find it to take it out.

    Every text a body carries is held to it, a field's name as well as what
    the field says, whether the body is JSON or a form. The pages read what
    their forms send with the same reader as the API, so they are held to it
    too, and no page or route has to remember to.

    Scenario: A note sent with a null character in its title is added
      Given "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Bring tea" is added to "Spring Open" with a null character in its title
      Then the API answers 201

    Scenario: A note sent with a null character in its title is kept without it
      Given "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the note "Bring tea" is added to "Spring Open" with a null character in its title
      When the notes of "Spring Open" are listed to the caller
      Then the site lists the note "Bring tea"

    Scenario: A note sent as a form with a null character in its title is kept without it
      Given "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the note "Bring tea" is sent as a form to "Spring Open" with a null character in its title
      When the notes of "Spring Open" are listed to the caller
      Then the site lists the note "Bring tea"

    Scenario: A field whose name holds a null character is read as the field it names
      Given "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the note "Bring tea" is added to "Spring Open" with a null character in the name of its title
      Then the API answers 201

