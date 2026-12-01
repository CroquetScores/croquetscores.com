Feature: Only a tournament's managers change it

  Any account can create a tournament, and whoever does is its first manager
  (`create.feature`). After that, only the tournament's managers can do
  anything to it: change what it is, archive or restore it, add, change,
  archive or restore its players, its competitions, its teams and their
  players, put any of them in order, add and change its tests, write its notes
  (`write_manager_notes.feature`), and say who else manages it or scores it. Everything else that
  asks is refused, a scorer as much as somebody the tournament has never
  heard of: a scorer enters scores, and nothing else. Starting a commentary
  is not a change of that kind, and any account can start one
  (`write_commentary.feature`). An account that administers the site is the
  exception: it can do anything a manager can, to every tournament. So, for
  one thing alone, is an account that holds the World Ranking Officer role,
  which may change any player's world ranking name
  (`change_world_ranking_name.feature`) and nothing else.

  Who is asking is what every event already records as its cause, so the
  tournament is told on every request, and asks it before anything else. A
  request from somebody who may not make it is refused whatever it asks for,
  even something that would change nothing, since whether it would is itself
  something only a manager is told. Restoring is no exception: an archived
  tournament is restored only by one of its managers.

  This is one feature for every method of the tournament rather than a
  scenario in each, because it is one rule, and the list of what it covers is
  worth reading in one place.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"
    And the player "Sam Someone" was added to it
    And the block "Block A" was added to it
    And the knockout "Main Event" was added to it
    And the Swiss "Swiss" was added to it
    And the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was made a manager of it
    And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it

  Rule: Somebody who neither manages nor scores the tournament can do nothing to it

    Scenario Outline: A request from somebody the tournament does not know is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When <asking>
      Then it is refused for breaking "Tournament.NotAManager"

      Examples:
        | asking                                                                               |
        | the tournament is updated                                                            |
        | somebody archives the tournament                                                     |
        | the tournament is restored                                                           |
        | the player "Alex Another" is added                                                   |
        | the player "Sam Someone" is updated                                                  |
        | the player "Sam Someone" is archived                                                 |
        | the player "Sam Someone" is restored                                                 |
        | the player "Sam Someone" is moved up                                                 |
        | the player "Sam Someone" is moved down                                               |
        | the block "Block B" is added                                                         |
        | the block "Block A" is updated                                                       |
        | the knockout "Plate" is added                                                        |
        | the knockout "Main Event" is updated                                                 |
        | the Swiss "Swiss B" is added                                                         |
        | the Swiss "Swiss" is updated                                                         |
        | the competition "Block A" is archived                                                |
        | the competition "Block A" is restored                                                |
        | the competition "Main Event" is moved up                                             |
        | the competition "Block A" is moved down                                              |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a manager         |
        | the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is taken off the managers |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a scorer          |
        | the tournament's manager notes are written                                           |
        | the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" is taken off the scorers  |

    Scenario: A refused request changes nothing
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When somebody archives the tournament
      Then the tournament is not archived

  Rule: A scorer can do nothing to the tournament but score it

    Scenario Outline: A request from a scorer is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When <asking>
      Then it is refused for breaking "Tournament.NotAManager"

      Examples:
        | asking                                                                               |
        | the tournament is updated                                                            |
        | somebody archives the tournament                                                     |
        | the tournament is restored                                                           |
        | the player "Alex Another" is added                                                   |
        | the player "Sam Someone" is updated                                                  |
        | the player "Sam Someone" is archived                                                 |
        | the player "Sam Someone" is restored                                                 |
        | the player "Sam Someone" is moved up                                                 |
        | the player "Sam Someone" is moved down                                               |
        | the block "Block B" is added                                                         |
        | the block "Block A" is updated                                                       |
        | the knockout "Plate" is added                                                        |
        | the knockout "Main Event" is updated                                                 |
        | the Swiss "Swiss B" is added                                                         |
        | the Swiss "Swiss" is updated                                                         |
        | the competition "Block A" is archived                                                |
        | the competition "Block A" is restored                                                |
        | the competition "Main Event" is moved up                                             |
        | the competition "Block A" is moved down                                              |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a manager         |
        | the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is taken off the managers |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a scorer          |
        | the tournament's manager notes are written                                           |
        | the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" is taken off the scorers  |

  Rule: Nobody but a manager can do anything to a tournament's teams or its tests

    A tournament played by teams has teams and tests where a Standard one has
    players and blocks (`add_team.feature`, `add_test.feature`), so the
    tournament in the Background cannot show them. The rule is the same one, and a
    scorer is refused as somebody the tournament does not know is.

    Scenario Outline: A request about teams from anybody but a manager is refused
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the player "Sam Someone" was added to the team "Australia"
      And the test between "Australia" and "England" was added to it
      And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it
      And the tournament is rebuilt from the stream
      And it is asked for by "<account>"
      When <asking>
      Then it is refused for breaking "Tournament.NotAManager"

      Examples:
        | account                                      | asking                                                         |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the team "Scotland" is added                                   |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the team "Australia" is updated                                |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the team "Australia" is archived                               |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the team "Australia" is restored                               |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the team "England" is moved up                                 |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the player "Alex Another" is added to the team "Australia"     |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the player "Sam Someone" of the team "Australia" is updated    |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the player "Sam Someone" of the team "Australia" is archived   |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the player "Sam Someone" of the team "Australia" is restored   |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the player "Sam Someone" of the team "Australia" is moved down |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the test between "Australia" and "England" is added            |
        | account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a | the test "AUS v ENG" is updated                                |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the team "Scotland" is added                                   |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the team "Australia" is updated                                |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the team "Australia" is archived                               |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the team "Australia" is restored                               |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the team "England" is moved up                                 |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the player "Alex Another" is added to the team "Australia"     |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the player "Sam Someone" of the team "Australia" is updated    |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the player "Sam Someone" of the team "Australia" is archived   |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the player "Sam Someone" of the team "Australia" is restored   |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the player "Sam Someone" of the team "Australia" is moved down |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the test between "Australia" and "England" is added            |
        | account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f | the test "AUS v ENG" is updated                                |

  Rule: Every manager can do anything to the tournament

    Scenario: A manager other than the one who created it can change it
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      When somebody archives the tournament
      Then the tournament is archived

    Scenario: What a manager other than the creator does is recorded as theirs
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      When somebody archives the tournament
      Then what it recorded was caused by "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"

    Scenario: A manager taken off can no longer change it
      Given the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" was taken off its managers
      And the tournament is rebuilt from the stream
      And it is asked for by "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"
      When somebody archives the tournament
      Then it is refused for breaking "Tournament.NotAManager"

  Rule: An account that administers the site can do anything a manager can

    An account holding the Administrator role asks as an administrator
    (`asker.feature`), and is let through as a manager would be, to every
    tournament, without being made one of its managers. So it is never
    counted among them: not in who manages the tournament, and not as the
    manager a tournament must always keep (`remove_manager.feature`). What it
    does is recorded as caused by it, as a manager's is.

    Scenario Outline: A request from an administrator is let through
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account administers the site
      When <asking>
      Then it is not refused

      Examples:
        | asking                                                                               |
        | the tournament is updated                                                            |
        | somebody archives the tournament                                                     |
        | the player "Alex Another" is added                                                   |
        | the player "Sam Someone" is updated                                                  |
        | the player "Sam Someone" is archived                                                 |
        | the player "Sam Someone" is restored                                                 |
        | the player "Sam Someone" is moved up                                                 |
        | the player "Sam Someone" is moved down                                               |
        | the block "Block B" is added                                                         |
        | the block "Block A" is updated                                                       |
        | the knockout "Plate" is added                                                        |
        | the Swiss "Swiss B" is added                                                         |
        | the competition "Block A" is archived                                                |
        | the competition "Main Event" is moved up                                             |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a manager         |
        | the account "account/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is taken off the managers |
        | the account "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is made a scorer          |
        | the tournament's manager notes are written                                           |
        | the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" is taken off the scorers  |

    Scenario: What an administrator does is recorded as theirs
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account administers the site
      When somebody archives the tournament
      Then what it recorded was caused by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An administrator does not manage the tournament for having changed it
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account administers the site
      When somebody archives the tournament
      Then the account "account/7c9e6679-7425-40de-944b-e07fc1f90ae7" does not manage the tournament

    Scenario: An administrator can be made a scorer, not being a manager
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account administers the site
      When the account "account/7c9e6679-7425-40de-944b-e07fc1f90ae7" is made a scorer
      Then it is not refused

    Scenario: The same account asking as itself is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When somebody archives the tournament
      Then it is refused for breaking "Tournament.NotAManager"
