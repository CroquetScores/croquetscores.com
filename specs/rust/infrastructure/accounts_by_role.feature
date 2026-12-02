@postgres
Feature: Accounts by the roles they hold

  Listing who holds a role, and taking the Administrator role without leaving
  the site with none, find the accounts holding each role here
  (`accounts_with_role.feature` and `remove_role.feature` say what is found and
  when). It is kept as roles are given and taken, and as accounts are
  forgotten, which takes every role they held, since nothing can replay every
  account's events to find out.

  The accounts holding a role can also be held, for the rest of the request,
  so that two requests taking the Administrator role at once take turns rather
  than each finding the other an administrator (`remove_role.feature` holds
  that). Held, they are the same accounts.

  It is made again from the events, emptied and then handed each account's
  events in turn, and projecting the same events twice changes nothing.

  Background:
    Given an account for "someone@example.com" is registered
    And the account for "someone@example.com" confirms its address

  Rule: An account given a role is found holding it

    Scenario: An account given a role is found holding it
      Given the account is given the role "Administrator"
      When the accounts holding the role "Administrator" are looked for
      Then the account is among them

    Scenario: An account given a role is not found holding another
      Given the account is given the role "AC World Ranking Officer"
      When the accounts holding the role "Administrator" are looked for
      Then none is found

    Scenario: An account never given a role holds none
      When the accounts holding the role "Administrator" are looked for
      Then none is found

    Scenario: Held, the accounts holding a role are the same accounts
      Given the account is given the role "Administrator"
      When the accounts holding the role "Administrator" are held
      Then the account is among them

    Scenario: Held, the accounts holding a role are none that hold only another
      Given the account is given the role "AC World Ranking Officer"
      When the accounts holding the role "Administrator" are held
      Then none is found

  Rule: An account a role is taken from, or that is forgotten, is found holding it no more

    Scenario: An account a role is taken from is not found holding it
      Given the account is given the role "Administrator"
      And the role "Administrator" is taken from the account
      When the accounts holding the role "Administrator" are looked for
      Then none is found

    Scenario: Taking one role leaves the other
      Given the account is given the role "Administrator"
      And the account is given the role "AC World Ranking Officer"
      And the role "AC World Ranking Officer" is taken from the account
      When the accounts holding the role "Administrator" are looked for
      Then the account is among them

    Scenario: A forgotten account is found holding no role
      Given the account is given the role "Administrator"
      And the account is forgotten
      When the accounts holding the role "Administrator" are looked for
      Then none is found

  Rule: Projecting the same events twice changes nothing, and a rebuild makes the same table

    Scenario: A role projected twice is found once
      Given the account is given the role "Administrator"
      When its roles are projected again
      And the accounts holding the role "Administrator" are looked for
      Then the account is among them, once

    Scenario: A rebuild handed no events finds nothing
      Given the account is given the role "Administrator"
      When the role read model is rebuilt from no events
      And the accounts holding the role "Administrator" are looked for
      Then none is found

    Scenario: A role given before the rebuild is found after it
      Given the account is given the role "Administrator"
      When the role read model is rebuilt from the events
      And the accounts holding the role "Administrator" are looked for
      Then the account is among them

    Scenario: A role taken before the rebuild is not found after it
      Given the account is given the role "Administrator"
      And the role "Administrator" is taken from the account
      When the role read model is rebuilt from the events
      And the accounts holding the role "Administrator" are looked for
      Then none is found

    Scenario: A forgotten account holds no role after the rebuild
      Given the account is given the role "Administrator"
      And the account is forgotten
      When the role read model is rebuilt from the events
      And the accounts holding the role "Administrator" are looked for
      Then none is found
