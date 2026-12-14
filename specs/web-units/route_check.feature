Feature: Every route of the site is asked by some scenario

  A route added without a scenario is found by the pull request that adds it.
  After a run of the site's scenarios, the check is given what the run's sites
  were asked, and names every route of the site that no request reached. It
  fails where there is one, so that the route nobody was looking at is seen.

  A route that was asked is not a route that was asserted: a page loaded on
  the way to another counts. Asserting it is for the feature to say.

  The check is the program croquetscores-check-routes, in place of
  scripts/check-route-hits.mjs for the TypeScript site.

  Rule: A route no request reached fails the check, and is named

    Scenario: Every route was asked
      Given the site has the route "GET /players"
      And the run asked "GET /players"
      When the routes are checked
      Then the check passes

    Scenario: A route nobody asked
      Given the site has the route "GET /players"
      And the site has the route "GET /tournaments"
      And the run asked "GET /players"
      When the routes are checked
      Then the check fails
      And the check names "GET /tournaments" as not asked

  Rule: A request counts for the route the site would have chosen for it

    Scenario: A request counts for the route with a part that varies
      Given the site has the route "GET /players/{slug}"
      And the run asked "GET /players/ann-smith"
      When the routes are checked
      Then the check passes

    Scenario: A request for a route that was written out counts for it, and not for one that varies
      Given the site has the route "GET /players/new"
      And the site has the route "GET /players/{slug}"
      And the run asked "GET /players/new"
      When the routes are checked
      Then the check does not name "GET /players/new" as not asked
      And the check names "GET /players/{slug}" as not asked

    Scenario: A request by another method does not count
      Given the site has the route "POST /players"
      And the run asked "GET /players"
      When the routes are checked
      Then the check names "POST /players" as not asked

    Scenario: A request for the head of a page counts for the page
      Given the site has the route "GET /players"
      And the run asked "HEAD /players"
      When the routes are checked
      Then the check passes

    Scenario: What follows a question mark does not matter
      Given the site has the route "GET /players"
      And the run asked "GET /players?page=2"
      When the routes are checked
      Then the check passes

    Scenario: A request counts for a route that takes the rest of the address
      Given the site has the route "GET /admin/{*rest}"
      And the run asked "GET /admin/assets/index-abc123.js"
      When the routes are checked
      Then the check passes

    Scenario: A request by any method counts for a route that answers every method
      Given the site has the route "ANY /api/v1/{*rest}"
      And the run asked "DELETE /api/v1/nothing"
      When the routes are checked
      Then the check passes

  Rule: The scenarios' own control is not a route of the site

    The site has it only where it is given a token, which no deployment is.

    Scenario: A route of the control that nobody asked is not named
      Given the site has the route "GET /players"
      And the site has the route "POST /__test/reset"
      And the run asked "GET /players"
      When the routes are checked
      Then the check passes

  Rule: A route knowingly not asked is excused, for as long as that is so

    What is knowingly not asked is written in scripts/routes-not-asked.txt,
    each with its reason. An excuse that no longer excuses anything fails the
    check too, so that the list does not outlive what it excused.

    Scenario: A route not asked and excused
      Given the site has the route "GET /players"
      And the site has the route "GET /tournaments"
      And the run asked "GET /players"
      And "GET /tournaments" is excused because "only a person can reach it"
      When the routes are checked
      Then the check passes

    Scenario: A route excused and asked after all
      Given the site has the route "GET /players"
      And the run asked "GET /players"
      And "GET /players" is excused because "only a person can reach it"
      When the routes are checked
      Then the check fails
      And the check names "GET /players" as excused and asked

    Scenario: A route excused that is no route
      Given the site has the route "GET /players"
      And the run asked "GET /players"
      And "GET /tournaments" is excused because "only a person can reach it"
      When the routes are checked
      Then the check fails
      And the check names "GET /tournaments" as excused and no route

  Rule: A check given no record of what was asked fails

    A run that kept nothing would otherwise name every route, which reads as
    a site nobody tested rather than a run that was not made.

    Scenario: No record at all
      Given the site has the route "GET /players"
      And the run kept no record of what it asked
      When the routes are checked
      Then the check fails for want of a record

  Rule: The routes checked are the site's own

    Scenario: The site's routes are found
      When the site's routes are listed
      Then "GET /api/v1/tournaments" is among them

    Scenario: The site's routes are found with the parts that vary
      When the site's routes are listed
      Then "GET /players/{slug}" is among them
