Feature: Which website a request is for, read from the host it was addressed to

  One server answers for croquetscores.com, try.croquetscores.com,
  gateballscores.com and try.gateballscores.com, and for development, so which
  of them a request is for is read from each request rather than set once for
  the server. Everything a page shows follows from it: the tournaments, the
  sports on offer, the banner a try website carries, and what the site is
  called. So every request is placed on the website its host names as it
  arrives, and a page asks for it where it needs it.

  A request is placed in two ways. It was served as the website it was
  addressed to, which is what a reader is shown or sent of the address they
  came by, such as the link in an email. And it is for the website whose
  tournaments and accounts are kept and read, which is the same but for
  development: that is addressed as itself and is for croquetscores.com, since
  the data a developer restores is a copy of that site's. Which hosts name
  which website is the domain's (`website.feature`).

  A request whose host names no website cannot be given any of that, and
  guessing would be worse than saying so. It is answered 421 Misdirected
  Request before anything else is done for it, so that nothing is read,
  counted or written for it. The rest of what the running site answers it is
  asked of the site by its address, in `specs/web/common/unknown_host`.

  These scenarios ask a router with the placing laid over a page of their own,
  which says what it was told.

  Rule: A request is placed on the website its host names

    Scenario Outline: A request is for the website its host names
      Given a site
      When a page is asked for as "<host>"
      Then the page is reached
      And the request is for "<for>"
      And the request was served as "<served as>"

      Examples:
        | host                   | for                    | served as              |
        | croquetscores.com      | croquetscores.com      | croquetscores.com      |
        | try.croquetscores.com  | try.croquetscores.com  | try.croquetscores.com  |
        | gateballscores.com     | gateballscores.com     | gateballscores.com     |
        | try.gateballscores.com | try.gateballscores.com | try.gateballscores.com |
        | localhost:3000         | croquetscores.com      | localhost:3000         |
        | 127.0.0.1:41873        | croquetscores.com      | localhost:3000         |

    Scenario Outline: The site is called for the website it serves
      Given a site
      When a page is asked for as "<host>"
      Then the site serving it is called "<name>"

      Examples:
        | host                   | name            |
        | croquetscores.com      | Croquet Scores  |
        | try.croquetscores.com  | Croquet Scores  |
        | gateballscores.com     | Gateball Scores |
        | try.gateballscores.com | Gateball Scores |
        | localhost:3000         | Croquet Scores  |

    # Whatever answers a failure with a page is laid outside the pages, and
    # sees the answer rather than the request, yet draws the page as the
    # website the request was for.
    Scenario: The answer says which website it was served as
      Given a site
      When a page is asked for as "localhost:3000"
      Then the answer says it was served as "localhost:3000"

    # A page that asks of a request the placing was never laid over has been
    # put on the router wrongly, and is told so rather than shown as one
    # website or another.
    Scenario: A request that was never placed cannot be told its website
      When a request that was never placed is asked which website it is for
      Then asking is refused

  Rule: A request for anywhere else is answered 421, before anything else is done

    Scenario Outline: A request is refused to a host the site does not answer for
      Given a site
      When a page is asked for as "<host>"
      Then the site answers 421
      And the page is not reached

      Examples:
        | host                   |
        | example.com            |
        | www.croquetscores.com  |
        | 203.0.113.5            |

    Scenario: A request that names no host is refused
      Given a site
      When a page is asked for with no host
      Then the site answers 421
      And the page is not reached

    Scenario: A change is refused before it is judged
      Given a site
      When a form is posted as "example.com"
      Then the site answers 421
      And the page is not reached

    Scenario: The refusal is a page
      Given a site
      When a page is asked for as "example.com"
      Then the answer is a page

    Scenario: The refusal is JSON where the API was asked
      Given a site
      When the API is asked for as "example.com"
      Then the site answers 421
      And the answer is JSON
      And the answer carries the code "Request.Misdirected"

    # It is the answer to whoever asked, about the address they asked by, and
    # not one for a cache to hand to the next.
    Scenario: The refusal is not to be kept
      Given a site
      When a page is asked for as "example.com"
      Then the answer is not to be kept

  Rule: The health check answers whoever asks

    A load balancer or an uptime probe calls the instance by its address or an
    internal name, which is no website's, and an instance that answers it 421
    is taken for one that is down. The health check reads no website, so it is
    let through whatever it was addressed to, and placed on nothing.

    Scenario: The health check is let through to a host that is no website's
      Given a site
      When the health check is asked for as "203.0.113.5"
      Then the page is reached

    Scenario: The health check is let through with a query on it
      Given a site
      When the health check is asked for with a query as "203.0.113.5"
      Then the page is reached

    Scenario: An address beneath the health check is not the health check
      Given a site
      When an address beneath the health check is asked for as "203.0.113.5"
      Then the site answers 421

  Rule: A forwarded host is believed from the proxy the site was told to trust, and nowhere else

    Behind a load balancer every request is addressed to whatever the balancer
    calls the site, and the host the reader typed is in a header the balancer
    writes: a header anything that can reach the site can write for itself.
    So it is read from the proxies the site is told forward to it
    (`requests/trusted_proxy.rs`), and from nothing else.

    Scenario: A host forwarded by the proxy the site trusts is the request's
      Given a site told that the proxy at "192.0.2.10" forwards requests to it
      And the request comes from "192.0.2.10"
      And the request was forwarded for "try.croquetscores.com"
      When a page is asked for as "croquetscores.com"
      Then the request is for "try.croquetscores.com"

    # Each proxy a request passes through adds the host it was sent, and the
    # last is the one written by the proxy the site trusts.
    Scenario: The host the nearest proxy forwarded is the request's
      Given a site told that the proxy at "192.0.2.10" forwards requests to it
      And the request comes from "192.0.2.10"
      And the request was forwarded for "example.com, try.croquetscores.com"
      When a page is asked for as "croquetscores.com"
      Then the request is for "try.croquetscores.com"

    Scenario: A forwarded host that names no website is refused
      Given a site told that the proxy at "192.0.2.10" forwards requests to it
      And the request comes from "192.0.2.10"
      And the request was forwarded for "example.com"
      When a page is asked for as "croquetscores.com"
      Then the site answers 421

    # Passed over, it would leave a host written before the proxy's, which the
    # proxy did not write.
    Scenario: A forwarded host the proxy wrote unreadably is refused
      Given a site told that the proxy at "192.0.2.10" forwards requests to it
      And the request comes from "192.0.2.10"
      And the request was forwarded for "try.croquetscores.com"
      And the request was then forwarded for a host that cannot be read
      When a page is asked for as "croquetscores.com"
      Then the site answers 421

    Scenario: A host forwarded from anywhere but the proxy is ignored
      Given a site told that the proxy at "192.0.2.10" forwards requests to it
      And the request comes from "192.0.2.99"
      And the request was forwarded for "try.croquetscores.com"
      When a page is asked for as "croquetscores.com"
      Then the request is for "croquetscores.com"

    Scenario: A host forwarded to a site told of no proxy is ignored
      Given a site
      And the request comes from "192.0.2.10"
      And the request was forwarded for "try.croquetscores.com"
      When a page is asked for as "croquetscores.com"
      Then the request is for "croquetscores.com"
