Feature: Following the rankings' rename of a world ranking player a player in a team is tied to

  A player in a team follows the rankings' rename of the world ranking player
  they are tied to as a tournament's player does
  (`follow_world_ranking_rename.feature`), which says what changes, what is
  left as it is and how it is recorded: as a player in a team being updated,
  in `tournament-team-player-updated-v2`, caused by no account. A player tied
  to them of an archived team is left as they are too, since the team can only
  be restored. A player in a team tied to nobody whom the rankings knew by name
  as the world ranking player renamed follows too, as a tournament's player
  does, archived or of an archived team as well.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created in the format "Teams"
    And the team "Australia" was added to it
    And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
    And the player "K. Aiton" was added to the team "Australia"

  Rule: A player in a team tied to the world ranking player renamed takes the new name

    Scenario: The player in a team takes the new name as their world ranking name
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the team "Australia"'s player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: Following the rename records the player in a team being updated
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 1 event
      And the first thing it recorded is a player in a team being updated, caused by no account

    Scenario: A player in a team stays tied
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the team "Australia"'s player "K. Aiton" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: An archived player in a team keeps the old name
      Given the player "K. Aiton" of the team "Australia" was archived
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 0 events

    Scenario: A player of an archived team keeps the old name
      Given the team "Australia" was archived
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 0 events

    Scenario: A player in a team tied to nobody whom the rankings knew by name takes the new name
      Given the player is to be tied to no world ranking player
      And the player is to have the world ranking name "Keith Aiton"
      And the player "Keith Aiton" was added to the team "Australia"
      And the world ranking player renamed was called "Keith Aiton"
      And the tournament is rebuilt from the stream
      And the rankings knew the player "Keith Aiton" of the team "Australia" by name as the world ranking player renamed
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the team "Australia"'s player "Keith Aiton" has the world ranking name "Keith Aitken"

    Scenario: An archived player in a team whom the rankings knew by name takes the new name
      Given the player is to be tied to no world ranking player
      And the player is to have the world ranking name "Keith Aiton"
      And the player "Keith Aiton" was added to the team "Australia"
      And the world ranking player renamed was called "Keith Aiton"
      And the player "Keith Aiton" of the team "Australia" was archived
      And the tournament is rebuilt from the stream
      And the rankings knew the player "Keith Aiton" of the team "Australia" by name as the world ranking player renamed
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the team "Australia"'s player "Keith Aiton" has the world ranking name "Keith Aitken"

    Scenario: A tournament rebuilt after an archived player in a team whom the rankings knew by name followed has them archived
      Given the player is to be tied to no world ranking player
      And the player is to have the world ranking name "Keith Aiton"
      And the player "Keith Aiton" was added to the team "Australia"
      And the world ranking player renamed was called "Keith Aiton"
      And the player "Keith Aiton" of the team "Australia" was archived
      And the rankings knew the player "Keith Aiton" of the team "Australia" by name as the world ranking player renamed
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the team "Australia"'s player "Keith Aiton" is archived

    Scenario: A player of an archived team whom the rankings knew by name takes the new name
      Given the player is to be tied to no world ranking player
      And the player is to have the world ranking name "Keith Aiton"
      And the player "Keith Aiton" was added to the team "Australia"
      And the world ranking player renamed was called "Keith Aiton"
      And the team "Australia" was archived
      And the tournament is rebuilt from the stream
      And the rankings knew the player "Keith Aiton" of the team "Australia" by name as the world ranking player renamed
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the team "Australia"'s player "Keith Aiton" has the world ranking name "Keith Aitken"

    Scenario: A tournament rebuilt after the rename of a player in a team was followed has the new name
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the team "Australia"'s player "K. Aiton" has the world ranking name "Keith Aitken"
