Feature: Following the rankings' rename of a world ranking player

  A player of a tournament, or of one of its teams, whose world ranking name
  was chosen from the world ranking players is tied to the one chosen
  (`add_player.feature`). When the rankings rename that world ranking player,
  every player tied to them takes the new name as their world ranking name
  (`application/operations/world_rankings/import_world_ranking_players.feature`),
  so that what is sent to the rankings is the name they now know them by. It is
  done whether or not the tournament has been sent to the rankings, since one
  sent again is sent with the names its players have then.

  Only the world ranking name changes: the player's name, what they represent,
  their handicap, their flag and their tie stay as their managers entered
  them. A player whose world ranking name is the old name but who is tied to
  nobody, or to another world ranking player, is left as they are, since
  nothing says they are the player renamed, and so is one tied to them whose
  world ranking name is already the new one. An archived player, a player of
  an archived team, and every player of an archived tournament are left as they
  are, since each can only be restored, and changing one is refused anywhere
  else. A name the rankings give that is no world ranking name is followed by
  nobody.

  Nobody asks for it, so no account caused it. It is recorded as a player
  being updated, as changing a world ranking name is, in the kinds of update
  that can say nobody caused them, `tournament-player-updated-v2` and
  `tournament-team-player-updated-v2` (`events.feature`), so that what happened
  to the tournament says the rankings changed the name and not a person.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"
    And the player is to have the world ranking name "Keith Aiton"
    And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
    And the player "K. Aiton" was added to it

  Rule: A player tied to the world ranking player renamed takes the new name

    Scenario: The player takes the new name as their world ranking name
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: The player keeps their name
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament has the player "K. Aiton"

    Scenario: The player stays tied
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament's player "K. Aiton" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: The player keeps what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And the player "Chris Third" was added to it
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament's player "Chris Third" represents "Canterbury Croquet Club"

    Scenario: Every player tied to them takes the new name
      Given the player "Keith Aiton" was added to it
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 2 events

    Scenario: A tournament rebuilt after the rename was followed has the new name
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      When the tournament is rebuilt from the stream
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"

  Rule: What is recorded says no account caused it

    Scenario: Following the rename records the player being updated
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 1 event
      And the first thing it recorded is a player being updated, caused by no account

  Rule: A player not tied to the world ranking player renamed is left as they are

    Scenario: A player tied to nobody keeps the old name
      Given the player is to be tied to no world ranking player
      And the player "Keith Aiton" was added to it
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament's player "Keith Aiton" has the world ranking name "Keith Aiton"

    Scenario: A player tied to another world ranking player keeps their world ranking name
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b"
      And the player "Keith Aiton" was added to it
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then the tournament's player "Keith Aiton" has the world ranking name "Keith Aiton"

    Scenario: Nobody tied to the world ranking player renamed records nothing
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b" to "Keith Aitken" is followed
      Then it has recorded 0 events

    Scenario: A player who already has the new name records nothing
      Given the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" was followed
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 0 events

    Scenario: A name that is no world ranking name is followed by nobody
      Given the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to " " is followed
      Then it has recorded 0 events

  Rule: What is archived is left as it is

    Scenario: An archived player keeps the old name
      Given the player "K. Aiton" was archived
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 0 events

    Scenario: A player of an archived tournament keeps the old name
      Given it was archived
      And the tournament is rebuilt from the stream
      When the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Keith Aitken" is followed
      Then it has recorded 0 events
