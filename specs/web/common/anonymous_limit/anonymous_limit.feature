Feature: How often the routes that need no session may be asked

  Three routes of the site's own API answer whoever asks, with no session: the
  help's search, the health check, and whether the website offers Advantage Golf
  Croquet. Every other route of it answers only a reader who is signed in, and
  the site knows who that is. A route that answers anybody could be asked by a
  program as often as it liked, so each is limited for each address, or left
  out with the reason it is left out.

  Neither the health check nor whether Advantage is offered costs more than
  answering the request, since neither reads the database. The limit is there so
  that the rule is a simple one, that nothing of the API is asked without a
  session as often as anyone likes, and not because of the load.

  The help's search has an allowance of its own, said in `help_search.feature`,
  and counts a reader who is signed in as well, since readers and administrators
  are answered alike there. Its count and Advantage's are kept apart, so that a
  reader searching the help does not spend what the admin asks.

  Whether Advantage is offered is asked once each time a screen of the admin
  that offers it is opened. Sixty a minute for each address is far above that.
  A reader who is signed in is not counted, as for the pages
  (`page_rate_limit.feature`): the site knows who they are, and the managers of
  a club who share one address are not made to share one allowance.

  The health check is left out. The load balancer, the container's own check
  and the deployment ask it often, and all from one or two addresses, and a
  refused health check says a working site is down, which is a worse failure
  than the one a limit would prevent.

  Each scenario starts a site of its own, so that what earlier scenarios asked
  from 127.0.0.1 is not counted against it. The address counted is the one
  `trusted_proxy.feature` says a request is counted as coming from.

  Rule: Whether Advantage is offered is limited for each address

    Scenario: Asking as often as the site allows is answered
      Given a site told that no proxy forwards requests to it
      When whether Advantage is offered is asked 60 times
      Then the last asking is answered

    Scenario: Asking more often than the site allows is told to wait
      Given a site told that no proxy forwards requests to it
      When whether Advantage is offered is asked 61 times
      Then the last asking is told to wait

    Scenario: An asking told to wait is told for how long
      Given a site told that no proxy forwards requests to it
      When whether Advantage is offered is asked 61 times
      Then the last asking says how many seconds to wait

    Scenario: A reader who is signed in is not counted
      Given a site told that no proxy forwards requests to it
      And the askings are made by a reader who is signed in
      When whether Advantage is offered is asked 61 times
      Then the last asking is answered

    Scenario: The questions to the help are counted apart
      Given a site told that no proxy forwards requests to it
      When the help is asked a question 60 times
      And whether Advantage is offered is asked once
      Then the last asking is answered

  Rule: Behind a trusted proxy each reader is counted by their own address

    Scenario: The reader the proxy names is held to their allowance
      Given the site is told requests are forwarded by "127.0.0.1"
      And the askings say they were forwarded from "198.51.100.7"
      When whether Advantage is offered is asked 61 times
      Then the last asking is told to wait

    Scenario: Another reader behind the same proxy is not held to it
      Given the site is told requests are forwarded by "127.0.0.1"
      And the askings say they were forwarded from "198.51.100.7"
      And whether Advantage is offered is asked 61 times
      And the askings say they were forwarded from "198.51.100.8"
      When whether Advantage is offered is asked once
      Then the last asking is answered

  Rule: The health check is never refused

    Scenario: The health check asked far more often than its callers ask it
      Given a site told that no proxy forwards requests to it
      When the health check is asked 600 times
      Then no asking was told to wait
