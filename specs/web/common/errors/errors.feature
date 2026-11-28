Feature: What a failed request is answered with is decided in one place

  Of what a failed request is answered with, this is what a reader or a
  program meets on the running site: a page that is not there, an address of
  the API that is not there, and a body the server cannot read. How a request
  that breaks a rule or fails inside the application is answered is in
  `specs/web-units/common/errors`, which mounts routes of its own to break.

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

