@postgres
Feature: What an account is called

  A page that says who wrote something, as a commentary's does, shows the name
  of the account that wrote it. It cannot replay the account's events to find
  out, since they include every time its owner signed in, so a read model keeps
  the answer: each account's name, found by the account's id.

  An account has a name once it is confirmed, or if it was brought over from
  the old site, which named it already. A change of name replaces the name. An
  account that is not yet confirmed has none, and one that is forgotten has
  had its name taken away, so it is found with none. A name is personal, and
  the table is held to the same rule as the events: nothing of a forgotten
  person is kept.

  The row says when it was last changed, which is when the last event that
  changed it happened, as every read model keeps it, and never later than
  now, since an event can say any moment at all.

  It is made again from the events, emptied and then handed each account's
  events in turn, in any order of accounts, and projecting the same events
  twice changes nothing.

  Background:
    Given the moment "2026-09-19T10:00:00Z"
    And an account for "someone@example.com" is registered

  Rule: A confirmed account is found by its name

    Scenario: A confirmed account is found with its name
      Given the account for "someone@example.com" confirms its address
      When the name of the account for "someone@example.com" is looked for
      Then the name found is "Sam Someone"

    Scenario: An account brought over from the old site is found with its name
      Given an account for "old@example.com" is brought over from the old site
      When the name of the account for "old@example.com" is looked for
      Then the name found is "Sam Someone"

    Scenario: An account that is not confirmed is found with no name
      When the name of the account for "someone@example.com" is looked for
      Then no name is found

    Scenario: Another account's name is not found
      Given an account for "other@example.com" is registered
      And the account for "other@example.com" confirms its address
      And the account's name is changed to "Alex Another"
      When the name of the account for "someone@example.com" is looked for
      Then no name is found

    Scenario: Only the accounts asked about are found
      Given the account for "someone@example.com" confirms its address
      And an account for "other@example.com" is registered
      And the account for "other@example.com" confirms its address
      When the name of the account for "someone@example.com" is looked for
      Then 1 name is found

  Rule: A change of name replaces the name

    Scenario: An account renamed is found with its new name
      Given the account for "someone@example.com" confirms its address
      And the account's name is changed to "Sam Someone-Else"
      When the name of the account for "someone@example.com" is looked for
      Then the name found is "Sam Someone-Else"

  Rule: A forgotten account is found with no name

    Scenario: A forgotten account is found with no name
      Given the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the name of the account for "someone@example.com" is looked for
      Then no name is found

    Scenario: A forgotten account leaves another account's name found
      Given the account for "someone@example.com" confirms its address
      And an account for "other@example.com" is registered
      And the account for "other@example.com" confirms its address
      And the account's name is changed to "Alex Another"
      And the account for "someone@example.com" is forgotten
      When the name of the account for "other@example.com" is looked for
      Then the name found is "Alex Another"

  Rule: The row says when it was last changed

    Scenario: Confirming an account gives the row its moment
      Given the account for "someone@example.com" confirms its address
      Then the row of the name of the account for "someone@example.com" was last changed at "2026-09-19T10:00:00Z"

    Scenario: Changing the name moves the row's moment
      Given the account for "someone@example.com" confirms its address
      And the moment "2026-09-20T10:00:00Z"
      And the account's name is changed to "Sam Someone-Else"
      Then the row of the name of the account for "someone@example.com" was last changed at "2026-09-20T10:00:00Z"

    Scenario: A name changed at a moment yet to come was last changed no later than now
      Given the account for "someone@example.com" confirms its address
      And the moment "2999-01-01T00:00:00Z"
      And the account's name is changed to "Sam Someone-Else"
      Then the row of the name of the account for "someone@example.com" was last changed no later than now

  Rule: Projecting the same events twice changes nothing, and a rebuild makes the same table

    Scenario: A name projected twice is found as it was
      Given the account for "someone@example.com" confirms its address
      And the account's name is changed to "Sam Someone-Else"
      When its names are projected again
      And the name of the account for "someone@example.com" is looked for
      Then the name found is "Sam Someone-Else"

    Scenario: A rebuild handed no events finds no name
      Given the account for "someone@example.com" confirms its address
      When the name read model is rebuilt from no events
      And the name of the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And no name is found

    Scenario: Making it again gives the same rows
      Given the account for "someone@example.com" confirms its address
      And the account's name is changed to "Sam Someone-Else"
      And the rows of the table of names are noted
      When the name read model is rebuilt from the events
      Then it is rebuilt without failing
      And the rows of the table of names are as they were noted

    Scenario: Making it again gives the same rows whichever account is read first
      Given the account for "someone@example.com" confirms its address
      And an account for "other@example.com" is registered
      And the account for "other@example.com" confirms its address
      And the rows of the table of names are noted
      When the name read model is rebuilt from the events, the newest account first
      Then it is rebuilt without failing
      And the rows of the table of names are as they were noted

    Scenario: The name of a forgotten account is not brought back by making it again
      Given the account for "someone@example.com" confirms its address
      And the account for "someone@example.com" is forgotten
      When the name read model is rebuilt from the events
      And the name of the account for "someone@example.com" is looked for
      Then it is rebuilt without failing
      And no name is found
