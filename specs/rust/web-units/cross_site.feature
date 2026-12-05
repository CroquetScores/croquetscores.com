Feature: Refusing changes asked for by another site

  A page on another site can make a reader's browser post a form here, and the
  browser sends along everything it holds for this site when it does. So a
  request that would change something is refused when it came from somewhere
  else.

  Browsers say where a request came from in Sec-Fetch-Site, and one too old to
  say so there still says so in Origin. A request carrying neither is taken to
  be no browser at all — an app, a script, another server — with no cookies of a
  reader's to be spent. A browser old enough to send neither is not caught, and
  that is a risk knowingly carried rather than a claim that none exists.

  Only a request addressed to no host is here, which cannot be sent to a running
  site. The rest is asked of the running site, in `specs/web/common/cross-site`.

  Rule: An origin is this site's only when it is the website the request was addressed to

    Scenario: With nothing to compare against, a change carrying an origin is refused
      Given a POST request addressed to "croquetscores.com"
      And it is not addressed to anywhere
      And the browser does not say where it came from
      And its origin is "https://croquetscores.com"
      Then it is refused
