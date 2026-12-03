Feature: Who may write to a tournament's managers

  Some accounts write to a tournament's managers without being among them,
  and are shown who they are to do it: an account that administers the site,
  which may do anything to every tournament (`only_managers.feature`), and
  an account that holds a World Ranking Officer role and asks as a world
  ranking officer (`asker.feature`), for a tournament of a sport ranked across
  the world (`sport.feature`) that it holds the role for, as it may change its
  players' world ranking names (`change_world_ranking_name.feature`). In a
  sport the world does not rank there are no rankings for it to look after,
  and in one it holds no role for the tournament is not its to.

  Whether an account may also be one of the managers is another question:
  a manager may change them, and is not, for being one, somebody who writes to
  them. The application answers the two together
  (`managers_of_tournament.feature`).

  A moment is said in milliseconds, as the old site's are.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"

  Rule: An administrator may write to the managers

    Scenario: An account that administers the site may
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account administers the site
      Then it may write to the tournament's managers

  Rule: A world ranking officer may write to the managers of a tournament of its sport

    Scenario: A world ranking officer of the tournament's sport may
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      Then it may write to the tournament's managers

    Scenario: A world ranking officer of Golf Croquet may in a tournament of Golf Croquet
      Given it was updated with the sport "gc"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "gc"
      Then it may write to the tournament's managers

    Scenario: A world ranking officer of another sport may not
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "gc"
      Then it may not write to the tournament's managers

    Scenario: A world ranking officer of a sport the world does not rank may not
      Given it was updated with the sport "a6w"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "a6w"
      Then it may not write to the tournament's managers

  Rule: Anybody else may not, a manager among them

    Scenario: The account that created the tournament may not
      Given the tournament is rebuilt from the stream
      Then it may not write to the tournament's managers

    Scenario: An account with no part in the tournament may not
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      Then it may not write to the tournament's managers
