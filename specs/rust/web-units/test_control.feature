@postgres
Feature: A site over a database the specs made can be controlled by a token

  The black-box specs in `specs/web` start the site as a process of its own and
  know it only by its address, so a page is the only way they have of changing
  it, and there is no page for moving the site's own clock. Some scenarios have
  to say what time it is, so a site started for them can be told.

  A way of changing a running site that is not a reader's is a way into it, so
  it is guarded twice, and each guard is enough on its own. A site has it only
  if it was given a token, and it refuses to start with a token unless its
  database is one the specs made, which no real database is named like. And
  every call carries the token, or is answered as a page that is not there
  would be, so that nobody without it learns the routes exist.

  Rule: Only a site given a token has the control

    Scenario: A site given no token has no control
      Given a site given no token
      When the clock is asked for with the token "open sesame"
      Then the site answers that there is no such page

    Scenario: A site given a token has the control
      Given a site given the token "open sesame"
      When the clock is asked for with the token "open sesame"
      Then the site answers that it is fine

  Rule: A call must carry the token

    Scenario: A call with no token is answered as a page that is not there
      Given a site given the token "open sesame"
      When the clock is asked for with no token
      Then the site answers that there is no such page

    Scenario: A call with the wrong token is answered as a page that is not there
      Given a site given the token "open sesame"
      When the clock is asked for with the token "close sesame"
      Then the site answers that there is no such page

  Rule: A site refuses a token unless its database is one the specs made

    Scenario: A token over a database the specs did not make stops the site starting
      Given a token "open sesame"
      And a database called "croquet_scores"
      When the site is started over that database
      Then the site refuses to start
      And the refusal names the token
