@postgres
Feature: Counting how often an address asks for a way back in

  The forgot password page sends a link to whatever email address it is
  given, and that is something somebody could use to try address after
  address, or to fill one inbox. So each asking is counted by the IP address
  it came from, and an address that has asked as often as it may in the last
  hour is held: the page answers it as it answers every other asking, and
  nothing is sent.

  What is counted is the asking, not what was sent. How often an email
  address is written to is counted with every other email, and is not here.

  How many askings an hour are let through is the caller's to say, and is
  given with each asking rather than kept by the record, so that the page
  that asks is the one place it is decided.

  This feature describes what the application wants of the counting rather
  than any one place to keep it, and every implementation is held to these
  scenarios. These scenarios run against Postgres, because that is where the
  one implementation keeps them. What stands behind "a record of password
  reset askings" is the step definitions' to decide, and another
  implementation would be put behind the same words.

  Background:
    Given a record of password reset askings
    And at most 2 askings an hour
    And the moment "2026-09-19T10:00:00Z"

  Rule: An address is let through until it has asked the most an hour

    Scenario: An address that has not asked is let through
      When "203.0.113.7" asks
      Then the asking is let through

    Scenario: An address that has asked fewer times than the most is let through
      Given "203.0.113.7" was let through at "2026-09-19T09:30:00Z"
      When "203.0.113.7" asks
      Then the asking is let through

    Scenario: An address that has asked the most is held
      Given "203.0.113.7" was let through at "2026-09-19T09:30:00Z"
      And "203.0.113.7" was let through at "2026-09-19T09:45:00Z"
      When "203.0.113.7" asks
      Then the asking is held

    Scenario: Another address is not held by what the first has asked
      Given "203.0.113.7" was let through at "2026-09-19T09:30:00Z"
      And "203.0.113.7" was let through at "2026-09-19T09:45:00Z"
      When "198.51.100.4" asks
      Then the asking is let through

  Rule: Only the last hour is counted

    An asking made exactly an hour before is already out of it.

    Scenario: An asking less than an hour before is counted
      Given "203.0.113.7" was let through at "2026-09-19T09:00:01Z"
      And "203.0.113.7" was let through at "2026-09-19T09:45:00Z"
      When "203.0.113.7" asks
      Then the asking is held

    Scenario: An asking exactly an hour before is not counted
      Given "203.0.113.7" was let through at "2026-09-19T09:00:00Z"
      And "203.0.113.7" was let through at "2026-09-19T09:45:00Z"
      When "203.0.113.7" asks
      Then the asking is let through

  Rule: An asking that is held is not counted

    Nothing is sent for an asking that is held, so it is not written down,
    and an address that keeps asking while it is held is let through again
    as soon as the askings it was let through for are an hour old.

    Scenario: An address held before is let through once its askings are old enough
      Given "203.0.113.7" was let through at "2026-09-19T09:00:00Z"
      And "203.0.113.7" was let through at "2026-09-19T09:30:00Z"
      And "203.0.113.7" was held at "2026-09-19T09:45:00Z"
      When "203.0.113.7" asks
      Then the asking is let through

  Rule: Askings made at once are counted one after another

    Counted all at once, every one of them would find the same room and all
    of them would be let through, however many there were.

    Scenario: Two askings at once from an address with room for one
      Given "203.0.113.7" was let through at "2026-09-19T09:30:00Z"
      When "203.0.113.7" asks twice at once
      Then one of the two askings was held
