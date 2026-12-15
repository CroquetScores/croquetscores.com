Feature: Anonymising a player in a tournament's team

  A player in a team is anonymised as a tournament's player is
  (`anonymise_player.feature`), and for the same reason: the games of the tests
  they played stay, and only who played them changes. The tournament records
  it in an event that holds nothing of the person, and the events already kept
  that hold the player's name are rewritten to hold the anonymous one
  (`infrastructure/player_event_anonymising.feature`).

  An anonymised player in a team is called "Anonymised Player", followed by
  the uuid in their own team player id, and is found at "anonymised-player-"
  and the same uuid, which no other player in the team can have. Their world
  ranking name is the anonymous name, whether or not they were given one, and
  they are tied to no world ranking player, whether or not they were tied to
  one. The team, and their place in its list, stay as they were.

  A player in a team is anonymised once, and once anonymised cannot be
  updated, with `TeamPlayer.Anonymised`. An archived player, a player of an
  archived team and a player of an archived tournament can be anonymised, since
  archiving keeps the name. A team the tournament does not have is refused for
  breaking `Tournament.NoSuchTeam`, and a player the team does not have for
  breaking `Team.NoSuchPlayer`.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created in the format "Teams"
    And the team "Australia" was added to it
    And the player "Sam Someone" was added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
    And the player "Alex Another" was added to the team "Australia"

  Rule: Anonymising a player in a team is recorded, and holds nothing of the person

    Scenario: Anonymising a player in a team records it
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then it has recorded 1 event
      And the first thing it recorded is a player in a team being anonymised

    Scenario: What anonymising recorded does not hold the player's name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then what it recorded does not contain "Sam Someone"

  Rule: An anonymised player in a team is called by their id

    Scenario: An anonymised player in a team is called anonymised, by their id
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the tournament's team "Australia" has the player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: An anonymised player in a team is no longer called by their name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the team "Australia" has no player "Sam Someone"

    Scenario: An anonymised player in a team is found at an anonymous slug, by their id
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the team "Australia"'s player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" has the slug "anonymised-player-5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: An anonymised player in a team is known in the rankings by the anonymous name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the team "Australia"'s player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" has the world ranking name "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: A tournament rebuilt after a player in a team was anonymised calls them anonymised
      Given the player "Sam Someone" of the team "Australia" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament's team "Australia" has the player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: An anonymised player in a team tied to a world ranking player is tied to nobody
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Chris Third" was added to the team "Australia" as "team-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the tournament is rebuilt from the stream
      When the player "Chris Third" of the team "Australia" is anonymised
      Then the team "Australia"'s player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is tied to no world ranking player

  Rule: Nothing else about the team changes

    Scenario: Another player in the team keeps their name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the tournament's team "Australia" has the player "Alex Another"

    Scenario: The team keeps its name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then the tournament has the team "Australia"

  Rule: A player in a team is anonymised once

    Scenario: Anonymising an anonymised player in a team records nothing
      Given the player "Sam Someone" of the team "Australia" was anonymised
      And the tournament is rebuilt from the stream
      When the player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" of the team "Australia" is anonymised
      Then it has recorded 0 events

    Scenario: An anonymised player in a team cannot be updated
      Given the player "Sam Someone" of the team "Australia" was anonymised
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" of the team "Australia" is updated
      Then it is refused for breaking "TeamPlayer.Anonymised"

  Rule: Being archived does not keep a player in a team from being anonymised

    Scenario: An archived player in a team is anonymised
      Given the player "Sam Someone" of the team "Australia" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then it has recorded 1 event

    Scenario: A player of an archived team is anonymised
      Given the team "Australia" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" of the team "Australia" is anonymised
      Then it has recorded 1 event

  Rule: Only a player the team has is anonymised

    Scenario: A player of a team the tournament does not have is refused
      Given the tournament is rebuilt from the stream
      When the player "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" of the team "team/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is anonymised by their ids
      Then it is refused for breaking "Tournament.NoSuchTeam"

    Scenario: A player the team does not have is refused
      Given the tournament is rebuilt from the stream
      When the player "team-player/7c9e6679-7425-40de-944b-e07fc1f90ae7" of the team "Australia" is anonymised by their id
      Then it is refused for breaking "Team.NoSuchPlayer"
