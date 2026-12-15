Feature: The world ranking names the site changed of the players in a tournament's teams

  A player in a team follows the rankings' rename of the world ranking player
  they are tied to as a tournament's player does
  (`follow_team_player_world_ranking_rename.feature`), and the tournament
  tells those changes with its players' (`world_ranking_renames.feature`),
  which says what is told of each, in what order, and what is left out. A
  player in a team is told with the team they play in, as it is called now,
  since two teams may each have a player of one name.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created in the format "Teams"
    And the team "Australia" was added to it
    And the player is to have the world ranking name "Keith Aiton"
    And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
    And the player "K. Aiton" was added to the team "Australia"

  Rule: A rename a player in a team followed is told, with their team

    Scenario: A rename of a player in a team is told
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of the player "K. Aiton"

    Scenario: A rename of a player in a team is told with their team
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of a player of the team "Australia"

    Scenario: A rename of a player in a team is told with the world ranking name before
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename was from "Keith Aiton"

    Scenario: A rename of a player in a team is told with the world ranking name after
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename was to "Keith Aitken"

    Scenario: A team renamed since is told by the name it has now
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the team "Australia" was updated to be called "Kangaroos"
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of a player of the team "Kangaroos"

  Rule: An anonymised player's renames are not told, and an archived team's are

    Scenario: A player in a team anonymised since a rename has it left out
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the player "K. Aiton" of the team "Australia" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament tells no world ranking renames

    Scenario: A team archived since a rename keeps it told
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the team "Australia" was archived
      When the tournament is rebuilt from the stream
      Then the tournament tells 1 world ranking rename
