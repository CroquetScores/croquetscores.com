Feature: Refusing changes asked for by another site

  A page on another site can make a reader's browser post a form here, and the
  browser sends along everything it holds for this site when it does. So a
  request that would change something is refused when it came from somewhere
  else, and so is any request to the site's own API, under /api/site, which is
  for this site's pages and nobody else's.

  Browsers say where a request came from in Sec-Fetch-Site, and one too old to
  say so there still says so in Origin. A request carrying neither is taken to
  be no browser at all — an app, a script, another server — with no cookies of a
  reader's to be spent. A browser old enough to send neither is not caught, and
  that is a risk knowingly carried rather than a claim that none exists.

  Here are a request addressed to no host, which cannot be sent to a running
  site, and which paths are the site's own API, which a running site would
  answer for only the few that are there. The rest is asked of the running
  site, in `specs/web/common/cross_site`.

  Rule: Only a path under /api/site is the site's own API

    A path that only begins with the same letters, such as /api/sitemap, is
    another address and is judged as any other is.

    Scenario Outline: A read from another site is refused only under /api/site
      Given a GET request addressed to "croquetscores.com"
      And it asks for the path "<path>"
      And the browser says it came from "cross-site"
      Then it is <verdict>

      Examples:
        | path                             | verdict     |
        | /api/site                        | refused     |
        | /api/site/                       | refused     |
        | /api/site/advantage-golf-croquet | refused     |
        | /api/site/help/search            | refused     |
        | /api/sitemap                     | let through |
        | /api/sites/nothing-is-here       | let through |
        | /api/v1/tournaments              | let through |
        | /auth/google                     | let through |
        | /                                | let through |
        | /tournaments                     | let through |

  Rule: An origin is this site's only when it is the website the request was addressed to

    Scenario: With nothing to compare against, a change carrying an origin is refused
      Given a POST request addressed to "croquetscores.com"
      And it is not addressed to anywhere
      And the browser does not say where it came from
      And its origin is "https://croquetscores.com"
      Then it is refused
