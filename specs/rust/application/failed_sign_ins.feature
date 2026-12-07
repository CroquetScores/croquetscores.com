Feature: Counting the attempts at signing in that failed

  The sign in page takes an email address and a password, and nothing but a
  limit stops somebody from trying one password after another until one
  works. So every attempt is counted twice: by the email address it was made
  as, which stops guessing at one account from many places, and by the
  address it came from, which stops one place guessing at many accounts. Once
  either has had as many attempts in the last hour as it is allowed, the next
  is held, and nothing is tried.

  An attempt is written down as it is made rather than once it has failed, and
  forgotten again if it turns out to have worked. Written afterwards, attempts
  made at the same moment would all be counted before any of them had been
  written, each would find room under the limit, and the limit would stop
  nobody willing to send their guesses all at once.

  This feature describes what the application wants of the counting rather
  than any one place to keep it, and every implementation is held to these
  scenarios. How long an attempt is kept once it no longer counts is not here:
  it is each implementation's to say.

  The Rust port has no implementation of its own yet, so these scenarios run
  against a stand-in the step definitions keep in memory. What stands behind
  "a record of failed sign ins" is the step definitions' to decide, and the
  port's own implementation would be put behind the same words.

  Background:
    Given a record of failed sign ins
    And at most 3 attempts an hour as one email address
    And at most 5 attempts an hour from one address
    And the moment "2026-09-19T10:00:00Z"

  Rule: An attempt is let through while both limits have room

    Scenario: The first attempt is let through
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is let through

    Scenario: An attempt that is let through is written down
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is written down

    Scenario: The last attempt the limit allows is let through
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is let through

  Rule: An email address that has reached its limit is held

    It is counted whatever address the attempts came from, since guessing at
    one account from many places is still guessing at one account.

    Scenario: The attempt after the last one the limit allows is held
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.2"
      And an attempt was made as "ann@example.com" from "203.0.113.3"
      When an attempt is made as "ann@example.com" from "203.0.113.4"
      Then the attempt is held

    Scenario: Another email address is let through from the same address
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      When an attempt is made as "bob@example.com" from "203.0.113.1"
      Then the attempt is let through

  Rule: An address that has reached its limit is held

    It is counted whatever email address the attempts were made as, since one
    place guessing at many accounts is still one place guessing.

    Scenario: The attempt after the last one the limit allows is held
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "bob@example.com" from "203.0.113.1"
      And an attempt was made as "cat@example.com" from "203.0.113.1"
      And an attempt was made as "dan@example.com" from "203.0.113.1"
      And an attempt was made as "eve@example.com" from "203.0.113.1"
      When an attempt is made as "fay@example.com" from "203.0.113.1"
      Then the attempt is held

    Scenario: An attempt from another address is let through
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "bob@example.com" from "203.0.113.1"
      And an attempt was made as "cat@example.com" from "203.0.113.1"
      And an attempt was made as "dan@example.com" from "203.0.113.1"
      And an attempt was made as "eve@example.com" from "203.0.113.1"
      When an attempt is made as "eve@example.com" from "203.0.113.2"
      Then the attempt is let through

  Rule: Only the last hour counts

    Scenario: Attempts made a little under an hour ago still count
      Given an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:01Z"
      And an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:01Z"
      And an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:01Z"
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is held

    Scenario: Attempts made an hour ago no longer count
      Given an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:00Z"
      And an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:00Z"
      And an attempt was made as "ann@example.com" from "203.0.113.1" at "2026-09-19T09:00:00Z"
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is let through

  Rule: An attempt that is held is not counted

    Nothing is tried for an attempt that is held, so it is not one to count.
    Counted, somebody held by one limit would go on using up the other.

    Scenario: A held attempt is not written down
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then nothing of the attempt is written down

    Scenario: A held attempt does not count against the address it came from
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "bob@example.com" from "203.0.113.1"
      When an attempt is made as "cat@example.com" from "203.0.113.1"
      Then the attempt is let through

  Rule: An attempt that worked counts for nothing

    Somebody who signs in at the third try has not been guessing, and is not
    to be held for the two before it on their next visit.

    Scenario: An attempt that worked is no longer counted
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      And that attempt worked
      When an attempt is made as "ann@example.com" from "203.0.113.1"
      Then the attempt is let through

  Rule: Attempts made at once are counted one after another

    Only one of them may take the last room the limit leaves. Which one is
    nobody's to say; that exactly one is let through is the whole of it.

    Scenario: Two attempts at once for the last room the limit leaves
      Given an attempt was made as "ann@example.com" from "203.0.113.1"
      And an attempt was made as "ann@example.com" from "203.0.113.1"
      When two attempts are made at once as "ann@example.com" from "203.0.113.1"
      Then one of the two is held
