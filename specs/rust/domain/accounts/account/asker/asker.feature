Feature: Who an account asks as

  Whatever asks for something to be done is known by the id of the account
  asking, and that is what every event records as its cause. An account that
  holds the Administrator role (`addRole.feature`) asks as an administrator:
  the same id, known to be an administrator's, so that what it asks of a
  tournament is let through as a manager's would be (`onlyManagers.feature`)
  without the tournament having to know anything of anybody's roles. An
  account asks as an administrator only while it holds the role: one never
  given it, and one it was taken from, asks as itself and nothing more, and
  so does a forgotten account, whatever it held. Holding a World Ranking
  Officer role says nothing about it.

  An account that holds the AC World Ranking Officer role or the GC World
  Ranking Officer role asks as a world ranking officer, the same id known to
  be one, and known to look after the rankings of the sport or sports it holds
  a role for, so that it may change the world ranking name of any player in a
  tournament of one (`changeWorldRankingName.feature`) without the tournament
  having to know anything of anybody's roles. An account holding a World
  Ranking Officer role and the Administrator role asks as an administrator,
  who may do that and more.

  This is the old site's behaviour, held to the same scenarios in the same words, except
  that a step carries one thing (a moment is said in milliseconds, and what an account is
  given beside its address, a name or a hash or a reference, is said on its own), and the
  port has to keep the same and refuse the same, since what it keeps is read by the old site
  after a rollback. A character that cannot be seen is written \u and four hexadecimal
  digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1789812000000 milliseconds after the start of 1970
    And a stream where an account was registered at "someone@example.com"
    And its email address was confirmed as "Sam Someone"

  Rule: An account asks as an administrator while it holds the role

    Scenario: An account given the Administrator role asks as an administrator
      Given the role "Administrator" was added to it
      When the account is rebuilt from the stream
      Then the account asks as an administrator

    Scenario: An account never given the role does not ask as an administrator
      When the account is rebuilt from the stream
      Then the account does not ask as an administrator

    Scenario: An account the role was taken from does not ask as an administrator
      Given the role "Administrator" was added to it
      And the role "Administrator" was removed from it
      When the account is rebuilt from the stream
      Then the account does not ask as an administrator

    Scenario: A forgotten account does not ask as an administrator
      Given the role "Administrator" was added to it
      And it was forgotten
      When the account is rebuilt from the stream
      Then the account does not ask as an administrator

    Scenario: An account holding only the World Ranking Officer role does not ask as an administrator
      Given the role "AC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account does not ask as an administrator

  Rule: An account asks as a world ranking officer while it holds that role

    Scenario: An account given the World Ranking Officer role asks as a world ranking officer
      Given the role "AC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account asks as a world ranking officer

    Scenario: An account never given the role does not ask as a world ranking officer
      When the account is rebuilt from the stream
      Then the account does not ask as a world ranking officer

    Scenario: An account the role was taken from does not ask as a world ranking officer
      Given the role "AC World Ranking Officer" was added to it
      And the role "AC World Ranking Officer" was removed from it
      When the account is rebuilt from the stream
      Then the account does not ask as a world ranking officer

    Scenario: An account given the AC World Ranking Officer role looks after Association Croquet
      Given the role "AC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account asks as a world ranking officer for "ac"

    Scenario: An account given the AC World Ranking Officer role does not look after Golf Croquet
      Given the role "AC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account does not ask as a world ranking officer for "gc"

    Scenario: An account given the GC World Ranking Officer role looks after Golf Croquet
      Given the role "GC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account asks as a world ranking officer for "gc"

    Scenario: An account given the GC World Ranking Officer role does not look after Association Croquet
      Given the role "GC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account does not ask as a world ranking officer for "ac"

    Scenario: An account given both roles looks after both sports
      Given the role "AC World Ranking Officer" was added to it
      And the role "GC World Ranking Officer" was added to it
      When the account is rebuilt from the stream
      Then the account asks as a world ranking officer for "ac"
      And the account asks as a world ranking officer for "gc"

    Scenario: An account holding both roles asks as an administrator
      Given the role "AC World Ranking Officer" was added to it
      And the role "Administrator" was added to it
      When the account is rebuilt from the stream
      Then the account asks as an administrator

  Rule: An account asks as itself, whatever it holds

    Scenario: An administrator asks by its own id
      Given the role "Administrator" was added to it
      When the account is rebuilt from the stream
      Then the account asks as "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: An account that is no administrator asks by its own id
      When the account is rebuilt from the stream
      Then the account asks as "account/123e4567-e89b-42d3-a456-426614174000"
