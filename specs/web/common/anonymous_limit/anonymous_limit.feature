Feature: How often the routes that need no session may be asked

  Two routes of the site's own API answer whoever asks, with no session: the
  help's search and the health check. Every other route of it answers only a
  reader who is signed in, and the site knows who that is. A route that
  answers anybody could be asked by a program as often as it liked, so each is
  limited for each address, or left out with the reason it is left out.

  The help's search has an allowance of its own, said in `help_search.feature`,
  and counts a reader who is signed in as well, since readers and administrators
  are answered alike there.

  Whether the website offers Advantage Golf Croquet was a third, and is asked
  of the API now, which holds every caller to an allowance of its own
  (`rate_limit.feature`), so it is not counted here as well.

  The health check is left out. The load balancer, the container's own check
  and the deployment ask it often, and all from one or two addresses, and a
  refused health check says a working site is down, which is a worse failure
  than the one a limit would prevent.

  Each scenario starts a site of its own, so that what earlier scenarios asked
  from 127.0.0.1 is not counted against it. The address counted is the one
  `trusted_proxy.feature` says a request is counted as coming from.

  Rule: Behind a trusted proxy each reader is counted by their own address

    Scenario: The reader the proxy names is held to their allowance
      Given the site is told requests are forwarded by "127.0.0.1"
      And the askings say they were forwarded from "198.51.100.7"
      When the help is asked a question 61 times
      Then the last asking is told to wait

    Scenario: Another reader behind the same proxy is not held to it
      Given the site is told requests are forwarded by "127.0.0.1"
      And the askings say they were forwarded from "198.51.100.7"
      And the help is asked a question 61 times
      And the askings say they were forwarded from "198.51.100.8"
      When the help is asked a question once
      Then the last asking is answered

  Rule: The health check is never refused

    Scenario: The health check asked far more often than its callers ask it
      Given a site told that no proxy forwards requests to it
      When the health check is asked 600 times
      Then no asking was told to wait
