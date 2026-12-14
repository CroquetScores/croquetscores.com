Feature: Changing a player's world ranking name alone

  A player's world ranking name is the name the world rankings know them by
  (`world_ranking_name.feature`). A tournament's managers change it with
  everything else about a player (`update_player.feature`). An account that
  holds a World Ranking Officer role, and asks as a world ranking officer
  (`asker.feature`), looks after the names the rankings know players by in
  every tournament of a sport ranked across the world (`sport.feature`) that
  it holds the role for, Association Croquet's or Golf Croquet's, so it may
  change a player's world ranking name there, and that alone, whether or not
  it has any part in the tournament. In a sport the world does not rank there
  are no rankings for it to look after, and in one it holds no role for they
  are not its to, and it is refused in either as anybody else is. The
  tournament's managers may change it this way too, since they may change all of it.
  Anybody else, a scorer among them, is refused for breaking
  `Tournament.NotAManagerOrRankingOfficer`, asked before anything else.

  Changing it changes nothing else about the player: their name, what they
  represent and their flag stay as they were. It is recorded as the player
  being updated, as changing a player is, so that what the player is reads
  back the same whichever way it was changed. A world ranking name left
  blank is none, and one that breaks a rule is refused as it is anywhere.
  Changing it to what it already is, tied to the world ranking player it is
  already tied to, records nothing.

  The player is found by their id, and one the tournament does not have is
  refused for breaking `Tournament.NoSuchPlayer`. An archived player and an archived
  tournament can only be restored, so changing either's is refused.

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"
    And the player "Sam Someone" was added to it
    And the account "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" was made a scorer of it

  Rule: A world ranking officer may change any player's world ranking name

    Scenario: A world ranking officer changes a player's world ranking name
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: What a world ranking officer changes is recorded as theirs
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then what it recorded was caused by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: A world ranking officer changes it in Golf Croquet
      Given it was updated with the sport "gc"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "gc"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A manager changes a player's world ranking name
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A world ranking officer does not manage the tournament for having changed it
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the account "account/7c9e6679-7425-40de-944b-e07fc1f90ae7" does not manage the tournament

  Rule: Nobody else may change it

    Scenario: A scorer is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: Somebody the tournament does not know is refused
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer is refused in American 6 Wicket, whose players have no world ranking name to look after
      Given it was updated with the sport "a6w"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer is refused in a sport it does not look after
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "gc"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer is refused in a sport the world does not rank
      Given it was updated with the sport "rc"
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer may do nothing else to the tournament
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "Tournament.NotAManager"

  Rule: Nothing else about the player changes

    Scenario: The player keeps their name
      Given the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the tournament has the player "Sam Someone"

    Scenario: The player keeps what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      And it is asked for by "account/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And that account is a world ranking officer for "ac"
      When the world ranking name of the player "Alex Another" is changed to "Alexander Another"
      Then the tournament's player "Alex Another" represents "Canterbury Croquet Club"

    Scenario: Changing it is recorded as the player being updated
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it has recorded 1 event
      And the first thing it recorded is a player being updated

    Scenario: A world ranking name left blank is the player's name
      Given the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "   "
      Then the tournament's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: A world ranking name that breaks a rule is refused
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Sa"
      Then it is refused for breaking "WorldRankingName.TooShort"

    Scenario: Changing it to what it is records nothing
      Given the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it has recorded 0 events

  Rule: Only a player there is, and not archived, in a tournament not archived

    Scenario: A player the tournament does not have is refused
      Given the tournament is rebuilt from the stream
      When the world ranking name of the player "Nobody Here" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NoSuchPlayer"

    Scenario: An archived player is refused
      Given the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "TournamentPlayer.Archived"

    Scenario: A player in an archived tournament is refused
      Given it was archived
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.Archived"

  Rule: In American 6 Wicket a player's world ranking name is not changed

    A sport with no world rankings of its own has no officer to say a name is
    better, so a world ranking name there is only given as a player is added
    or updated (`add_player.feature`) and is nobody's to change by itself, a
    manager's among them. It is refused for breaking `Tournament.NoWorldRankings`.

    Scenario: A manager's change is refused
      Given it was updated with the sport "a6w"
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NoWorldRankings"

  Rule: A world ranking name changed alone is tied to the world ranking player the change gives, or to nobody

    A world ranking name changed alone is tied as one given with everything
    else is (`update_player.feature`): to the world ranking player it was
    chosen as, where the change gives one, and to nobody where it does not.

    Scenario: A change with a world ranking player ties the player to them
      Given the tournament is rebuilt from the stream
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then the tournament's player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A change with no world ranking player leaves the player tied to nobody
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the world ranking name of the player "Alex Another" is changed to "Alexander Another"
      Then the tournament's player "Alex Another" is tied to no world ranking player

    Scenario: A change that only ties the player records it
      Given the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it has recorded 1 event

  Rule: The site follows the rankings' rename of the world ranking player a player is tied to

    When the rankings rename a world ranking player, every player tied to
    them takes the new name as their world ranking name
    (`import_world_ranking_players.feature`). Nobody asks for that: the site
    does it, so the site asks, as neither an account nor the holder of any
    role, and what it records is caused by the site, so that what happened to
    the tournament says the rankings changed the name and not a person. The
    site may change the world ranking name of a player who is tied to a world
    ranking player, and that alone, keeping the tie, since it is the same
    player under a new name. It changes nothing else about the player, as a
    world ranking officer does not. It may not change the world ranking name
    of a player tied to nobody, since it has no rename of theirs to follow,
    and may do nothing else to a tournament; either is refused as anybody
    else is.

    Scenario: The site changes the world ranking name of a player tied to a world ranking player
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "K. Aiton" was added to it
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "K. Aiton" is changed to "Keith Aitken"
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: What the site changes is recorded as the site's
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "K. Aiton" was added to it
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "K. Aiton" is changed to "Keith Aitken"
      Then what it recorded was caused by the site

    Scenario: The player the site changes stays tied
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "K. Aiton" was added to it
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the world ranking name of the player "K. Aiton" is changed to "Keith Aitken"
      Then the tournament's player "K. Aiton" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: The site changes it in Golf Croquet
      Given it was updated with the sport "gc"
      And the player is to be tied to the world ranking player "gc-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b"
      And the player "Bill Arliss" was added to it
      And the tournament is rebuilt from the stream
      And it is asked for by the site
      And the change ties the player to the world ranking player "gc-world-ranking-id/7e8f9a0b-1c2d-4e3f-8a4b-5c6d7e8f9a0b"
      When the world ranking name of the player "Bill Arliss" is changed to "Bill Arlis"
      Then the tournament's player "Bill Arliss" has the world ranking name "Bill Arlis"

    Scenario: The site is refused for a player tied to nobody
      Given the tournament is rebuilt from the stream
      And it is asked for by the site
      When the world ranking name of the player "Sam Someone" is changed to "Samuel Someone"
      Then it is refused for breaking "Tournament.NotAManagerOrRankingOfficer"

    Scenario: The site may do nothing else to the tournament
      Given the tournament is rebuilt from the stream
      And it is asked for by the site
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "Tournament.NotAManager"
