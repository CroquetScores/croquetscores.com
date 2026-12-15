Feature: The world ranking names the site changed in a tournament

  A tournament follows the rankings when they rename a world ranking player
  its players are tied to (`follow_world_ranking_rename.feature`), and records
  each player's change in the kinds of update that can say no account caused
  it. The tournament tells which changes those were, so that its Rankings tab
  can list them (`rankings_tab.feature`), since a manager who finds a world
  ranking name changed could otherwise only guess who changed it. Each is
  told by the player, as they are called now, since that is who a reader
  knows them as; their world ranking name before and after; and the moment
  it was made. A player with no world ranking name before is told as having
  had none.

  They are told from the events the tournament has recorded, as everything
  else about it is, so a tournament rebuilt from its stream tells the same
  as the one that followed the rename, and nothing is kept beside the events
  that a rebuild could come to disagree with. An update caused by an account
  is a manager's, or a world ranking officer's, and is not told, though it is
  written in the same kinds (`update_player.feature`).

  The newest is told first, since the latest is the one most likely to be
  asked about. Those made at the same moment, as one rename followed into
  several players makes them, are told in the order they were made in.

  A player since anonymised has their changes left out, since the names in
  their events were rewritten to the anonymous one, and a change from it to
  it would say nothing. A player since archived keeps theirs, since the change
  was made all the same, and an archived player can be restored.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"
    And the player is to have the world ranking name "Keith Aiton"
    And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
    And the player "K. Aiton" was added to it

  Rule: A rename the tournament followed is told

    Scenario: A tournament that followed no rename tells none
      When the tournament is rebuilt from the stream
      Then the tournament tells no world ranking renames

    Scenario: A rename followed is told
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the tournament tells 1 world ranking rename

    Scenario: A rename is told by the player renamed
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of the player "K. Aiton"

    Scenario: A rename is told with the world ranking name before
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename was from "Keith Aiton"

    Scenario: A rename is told with the world ranking name after
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename was to "Keith Aitken"

    Scenario: A rename is told with the moment it was made
      Given the moment 1790420400000 milliseconds after the start of 1970
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename was made 1790420400000 milliseconds after the start of 1970

    Scenario: A rename is told as soon as it is followed
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament tells 1 world ranking rename

    Scenario: A player with no world ranking name before is told as having had none
      Given the player is to have no world ranking name
      And the player "Chris Third" was added to it
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the second world ranking rename was from no world ranking name

    Scenario: A player renamed since is told by the name they have now
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the player "K. Aiton" was updated to be called "Keith Aitken"
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of the player "Keith Aitken"

  Rule: A change made by an account is not told

    Scenario: A manager's change of a world ranking name is not told
      Given the player "K. Aiton" was updated to be known in the world rankings as "Keith Aitken"
      When the tournament is rebuilt from the stream
      Then the tournament tells no world ranking renames

    Scenario: A manager's change after a rename leaves the rename told
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the player "K. Aiton" was updated to be known in the world rankings as "Keith Aiton"
      When the tournament is rebuilt from the stream
      Then the tournament tells 1 world ranking rename

  Rule: The newest is told first

    Scenario: A later rename is told before an earlier one
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b"
      And the player is to have the world ranking name "Bill Aldridge"
      And the player "B. Aldridge" was added to it
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the moment 1790420400000 milliseconds after the start of 1970
      And the rename of "ac-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b" to "William Aldridge" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of the player "B. Aldridge"
      And the second world ranking rename is of the player "K. Aiton"

    Scenario: Renames made at the same moment are told in the order they were made
      Given the player "Keith Aiton" was added to it
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the first world ranking rename is of the player "K. Aiton"
      And the second world ranking rename is of the player "Keith Aiton"

  Rule: An anonymised player's renames are not told, and an archived player's are

    Scenario: A player anonymised since a rename has it left out
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the player "K. Aiton" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament tells no world ranking renames

    Scenario: A player archived since a rename keeps it told
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the player "K. Aiton" was archived
      When the tournament is rebuilt from the stream
      Then the tournament tells 1 world ranking rename
