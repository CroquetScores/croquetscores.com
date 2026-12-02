@postgres
Feature: Keeping what has been written to whom, in Postgres

  What has been written to whom is kept after the email itself is sent, so
  that how much an inbox is sent can be limited by what was sent rather than by
  what is still waiting. It is kept in the transaction of the request that
  wrote each email, and counted by whom it was written to.

  Two requests that count for the same whoever at once count one after the
  other: the second waits for the first to be kept, and counts what it wrote.
  Asked first and written after, both would find room for one more, and the
  limit would let through as many as were sent together.

  Background:
    Given the record of emails written
    And the moment "2026-09-19T10:00:00Z"

  Rule: What was written to whom is counted since a moment

    Scenario: An email written is counted
      Given an email was written to the account at "2026-09-19T09:30:00Z"
      When what was written to the account since "2026-09-19T09:00:00Z" is counted
      Then 1 email is counted

    Scenario: An email written before the moment is not counted
      Given an email was written to the account at "2026-09-19T08:30:00Z"
      When what was written to the account since "2026-09-19T09:00:00Z" is counted
      Then 0 emails are counted

    Scenario: An email written to someone else is not counted
      Given an email was written to another account at "2026-09-19T09:30:00Z"
      When what was written to the account since "2026-09-19T09:00:00Z" is counted
      Then 0 emails are counted

    Scenario: The latest email written is said
      Given an email was written to the account at "2026-09-19T08:30:00Z"
      And an email was written to the account at "2026-09-19T09:30:00Z"
      When when the latest email was written to the account is asked
      Then it was written at "2026-09-19T09:30:00Z"

  Rule: Two requests counting for the same whoever at once count one after the other

    Scenario: The second of two counting at once counts what the first wrote
      When two requests count for the account at once, each writing to it afterwards
      Then the second counted 1 email
