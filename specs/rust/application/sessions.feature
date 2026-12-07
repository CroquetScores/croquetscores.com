Feature: Keeping the sessions that keep a reader signed in

  A reader who signs in is given a session: an id their browser holds and
  sends back with every page, and an account it belongs to. Sending the id
  back is how the site knows who is reading, from one page to the next, until
  the session ends.

  A session is not something an account records, and nothing here is a
  command of the application's. It is how a browser is recognised between
  pages, and is the web tier's to hold. The application says what it wants of
  the place sessions are kept only because the web tier may not name what a
  database looks like.

  This feature describes what the application wants of that place rather
  than any one place to keep them, and every implementation is held to these
  scenarios. The Rust port has no implementation of it yet, so these run
  against a stand-in the step definitions keep in memory. What stands behind
  "a store of sessions" is the step definitions' to decide, and the one that
  keeps them in Postgres would be put behind the same words.

  Background:
    Given a store of sessions

  Rule: A session signs in the account it was started for

    Scenario: A session started for an account signs that account in
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      When the session "phone" is read at "2026-09-19T10:05:00Z"
      Then it signs in "Ann"

    Scenario: Two sessions started for one account are given two ids
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Ann" has a session "laptop" started at "2026-09-19T10:00:00Z"
      Then the sessions "phone" and "laptop" are held under different ids

    Scenario: Each account's session signs in its own account
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Bob" has a session "laptop" started at "2026-09-19T10:00:00Z"
      When the session "laptop" is read at "2026-09-19T10:05:00Z"
      Then it signs in "Bob"

    Scenario: An id that names no session signs in nobody
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      When the id "made-up" is read at "2026-09-19T10:05:00Z"
      Then it signs in nobody

  Rule: A session lasts 90 days from its last use

    A reader who keeps coming back is never asked to sign in again, and one
    who stops coming back is signed out by the time a browser left somewhere
    is likely to be picked up by somebody else. The web tier gives its cookie
    the same 90 days.

    Scenario: A session not used for less than 90 days still signs in
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      When the session "phone" is read at "2026-12-18T09:59:59Z"
      Then it signs in "Ann"

    Scenario: A session not used for 90 days signs in nobody
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      When the session "phone" is read at "2026-12-18T10:00:00Z"
      Then it signs in nobody

    Scenario: Using a session starts its 90 days again
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And the session "phone" was read at "2026-11-18T10:00:00Z"
      When the session "phone" is read at "2027-02-06T10:00:00Z"
      Then it signs in "Ann"

  Rule: A session's last use is written down at most once an hour

    So that reading a page is a read and not a write. The 90 days are counted
    from within an hour of the last use, which is as exact as they need to be.

    Scenario: A use within the hour of the last one written is not written
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And the session "phone" was read at "2026-09-19T10:59:59Z"
      When the session "phone" is read at "2026-12-18T10:30:00Z"
      Then it signs in nobody

    Scenario: A use an hour after the last one written is written
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And the session "phone" was read at "2026-09-19T11:00:00Z"
      When the session "phone" is read at "2026-12-18T10:30:00Z"
      Then it signs in "Ann"

  Rule: Ending a session ends that one and no other

    Signing out ends the session of the browser it is asked from. A copy of
    its id taken beforehand is worth nothing once it has ended.

    Scenario: An ended session signs in nobody
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And the session "phone" has been ended
      When the session "phone" is read at "2026-09-19T10:05:00Z"
      Then it signs in nobody

    Scenario: Ending one session leaves the account's others
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Ann" has a session "laptop" started at "2026-09-19T10:00:00Z"
      And the session "phone" has been ended
      When the session "laptop" is read at "2026-09-19T10:05:00Z"
      Then it signs in "Ann"

    Scenario: Ending an id that names no session is not refused
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      When the id "made-up" is ended
      Then ending it was not refused

  Rule: Every session of an account can be ended at once

    Setting a new password ends them, so that whoever had the old one is
    signed out wherever they were, and so does forgetting the account.

    Scenario: The first of an account's sessions is ended with the rest
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Ann" has a session "laptop" started at "2026-09-19T10:00:00Z"
      And every session of "Ann" has been ended
      When the session "phone" is read at "2026-09-19T10:05:00Z"
      Then it signs in nobody

    Scenario: The last of an account's sessions is ended with the rest
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Ann" has a session "laptop" started at "2026-09-19T10:00:00Z"
      And every session of "Ann" has been ended
      When the session "laptop" is read at "2026-09-19T10:05:00Z"
      Then it signs in nobody

    Scenario: Another account's sessions are left
      Given "Ann" has a session "phone" started at "2026-09-19T10:00:00Z"
      And "Bob" has a session "laptop" started at "2026-09-19T10:00:00Z"
      And every session of "Ann" has been ended
      When the session "laptop" is read at "2026-09-19T10:05:00Z"
      Then it signs in "Bob"
