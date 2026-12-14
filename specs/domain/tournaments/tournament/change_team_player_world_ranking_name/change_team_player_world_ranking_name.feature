Feature: Changing a player in a team's world ranking name alone

  A player in a team may have a world ranking name, as a tournament's player may
  (`team_player.feature`), and it is changed alone as theirs is
  (`change_world_ranking_name.feature`): by the tournament's managers, or by an
  account asking as a world ranking officer, whatever part it has in the
  tournament, where its sport is ranked across the world; anybody else, a scorer
  among them, is refused for breaking `Tournament.NotAManagerOrRankingOfficer`.
  Changing it changes nothing else about the player, is recorded as the player
  in a team being updated, and records nothing where it changes nothing.

  The team and the player are found by their ids: a team the tournament does
  not have is refused for breaking `Tournament.NoSuchTeam`, and a player the team
  does not have with `Team.NoSuchPlayer`. An archived player, team or
  tournament can only be restored, so changing any of theirs is refused.

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created in the format "Teams"
    And the team "Australia" was added to it
    And the player "Sam Someone" was added to the team "Australia"
    And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it

  Rule: A world ranking officer may change any player's world ranking name

    Scenario: A world ranking officer changes a team player's world ranking name
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then the team "Australia"'s player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A manager changes a team player's world ranking name
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then the team "Australia"'s player "Sam Someone" has the world ranking name "Samuel Someone"

  Rule: Nobody else may change it

    Scenario: A scorer is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer is refused in a sport the world does not rank
      Given it was updated with the sport "rc"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

  Rule: Nothing else about the player changes

    Scenario: The player keeps their name
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then the team "Australia" has the player "Sam Someone"

    Scenario: Changing it is recorded as the player in a team being updated
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it has recorded 1 event
      And the first thing it recorded is a player in a team being updated

    Scenario: Changing it to a name that reads as no world ranking name records it
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "undefined"
      Then it has recorded 1 event

    Scenario: Changing it to what it is records nothing
      Given the player "Sam Someone" of the team "Australia" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it has recorded 0 events

  Rule: Only a player there is, in a team there is, none of them archived

    Scenario: A team the tournament does not have is refused
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "England" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NoSuchTeam"

    Scenario: A player the team does not have is refused
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Nobody Here" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "Team.NoSuchPlayer"

    Scenario: An archived player is refused
      Given the player "Sam Someone" of the team "Australia" was archived
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "TeamPlayer.Archived"

  Rule: In American 6 Wicket a team player's world ranking name is not changed

    A sport with no world rankings of its own has no officer to say a name is
    better, so a team player's world ranking name there is only given as they
    are added or updated, and is nobody's to change by itself, a manager's
    among them (`change_world_ranking_name.feature`). It is refused for breaking
    `Tournament.NoWorldRankings`.

    Scenario: A manager's change is refused
      Given it was updated with the sport "a6w"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NoWorldRankings"

  Rule: A team player's world ranking name changed alone is tied to the world ranking player the change gives, or to nobody

    As a tournament's player's is (`change_world_ranking_name.feature`).

    Scenario: A change with a world ranking player ties the player to them
      Given the tournament is rebuilt from the stream
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then the team "Australia"'s player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A change with no world ranking player leaves the player tied to nobody
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Alex Another" was added to the team "Australia"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Alex Another" of the team "Australia" is changed to "Alexander Another"
      Then the team "Australia"'s player "Alex Another" is tied to no world ranking player

  Rule: The site follows the rankings' rename of the world ranking player a team player is tied to

    As it does for a tournament's player (`change_world_ranking_name.feature`):
    the site may change the world ranking name of a player tied to a world
    ranking player, and that alone, and what it records is caused by the site.

    Scenario: The site changes the world ranking name of a team player tied to a world ranking player
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "K. Aiton" was added to the team "Australia"
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "K. Aiton" of the team "Australia" is changed to "Keith Aitken"
      Then the team "Australia"'s player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: What the site changes of a team player is recorded as the site's
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "K. Aiton" was added to the team "Australia"
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "K. Aiton" of the team "Australia" is changed to "Keith Aitken"
      Then what it recorded was caused by the site

    Scenario: The site is refused for a team player tied to nobody
      Given the tournament is rebuilt from the stream
      And it is asked for by the site
      When the world ranking name of the player "Sam Someone" of the team "Australia" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"
