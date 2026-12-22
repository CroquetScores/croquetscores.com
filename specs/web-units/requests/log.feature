Feature: Every request is logged

  Every request is logged as it arrives and once it is answered, so that the
  log says what was asked of the site whether or not anything went wrong with
  it. Both lines name the request by the same id, which every other line the
  request writes names it by too, so that what one request did can be found
  among the rest.

  The address is logged as requests/address_to_log.feature says, without what lets
  somebody act as a reader. Where it came from is the address it is counted as
  coming from (trusted_proxy.feature): the connection's, or the one a proxy the
  site believes says it forwarded the request for.

  Rule: A request is logged as it arrives

    Scenario: A request arriving is logged as an incoming request
      When a request is made to "/"
      Then the first line logged says "incoming request"

    Scenario: The line a request arrives with holds its method
      When a request is made to "/"
      Then the first line logged holds "GET" as the request's "method"

    Scenario: The line a request arrives with holds its address
      When a request is made to "/help?search=balls"
      Then the first line logged holds "/help?search=balls" as the request's "url"

    Scenario: The line a request arrives with holds its address without a link
      When a request is made to "/account/set-new-password?link=abc.def&request=r1"
      Then the first line logged holds "/account/set-new-password?link=[removed]&request=r1" as the request's "url"

    Scenario: The line a request arrives with holds the host it was addressed to
      When a request is made to "/"
      Then the first line logged holds "croquetscores.com" as the request's "host"

    Scenario: The line a request arrives with holds the address it came from
      When a request is made to "/"
      Then the first line logged holds "127.0.0.1" as the request's "remoteAddress"

    Scenario: A request a believed proxy forwarded is logged as coming from where it says
      Given the site believes the proxy "127.0.0.1"
      And the request says it was forwarded from "198.51.100.7"
      When a request is made to "/"
      Then the first line logged holds "198.51.100.7" as the request's "remoteAddress"

    Scenario: A request nothing believed forwarded is logged as coming from its connection
      Given the request says it was forwarded from "198.51.100.7"
      When a request is made to "/"
      Then the first line logged holds "127.0.0.1" as the request's "remoteAddress"

  Rule: A request is logged once it is answered

    Scenario: A request answered is logged as completed
      When a request is made to "/"
      Then the last line logged says "request completed"

    Scenario: The line a request is answered with holds the status it was answered with
      When a request is made to "/nothing-here"
      Then the last line logged holds 404 as the answer's "statusCode"

    Scenario: The line a request is answered with holds how long answering took
      When a request is made to "/"
      Then the last line logged holds how long answering took

  Rule: A request's lines name it alike, and each request differently

    A request's name is what an administrator copies from one of its lines
    and looks up on the Logs page to see the rest of them, so it names one
    request and no other: not one from before the site last started, which
    the journal keeps for 90 days beside this run's, and not one whose name
    it is the start of, as req-1 is the start of req-10 and every name after
    it in the tens, hundreds and thousands. A name is the same length as every
    other, so that none is found within another, and short enough to copy by
    hand.

    Scenario: Both lines of a request name it alike
      When a request is made to "/"
      Then both lines logged name the request alike

    Scenario: The next request is named differently from the one before it
      Given a request has been made to "/"
      When a request is made to "/"
      Then the request is named differently from the one before it

    Scenario: A request after the site starts again is named differently from one before
      Given a request has been made to "/"
      And the site has started again
      When a request is made to "/"
      Then the request is named differently from the one before it

    Scenario: No request's name is found within another's
      Given 1000 requests have been made to "/"
      Then no request's name is found within another's

    Scenario: What answers the request is told its name
      When a request is made to "/"
      Then the page was told the name both lines logged name the request
