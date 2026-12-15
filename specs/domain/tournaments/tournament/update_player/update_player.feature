Feature: Changing what a tournament's player is

  A player's name, what they represent and the flag they fly can each be
  corrected. Updating a player says all three again, and the player keeps
  their id, their slug and their place in the list of players, so that a link
  to the player still finds them once their name is corrected. What is asked
  of each is asked of a new player (`add_player.feature`), and a name another
  player has, archived or not, is refused as it is when a player is added. A
  player's own name, written with other capitals, is theirs, and not another
  player's.

  The player is found by their id. An id that is no player's in the tournament
  is refused rather than taken as a new player, since adding a player is a
  thing of its own.

  An archived player can only be restored (`restore_player.feature`), and an
  archived tournament only restored (`restore.feature`), so updating a player
  who is archived, or a player in a tournament that is, is refused.

  A player always has a world ranking name (`add_player.feature`), so an update
  that gives none makes it the player's name as it is then, and not what it was
  before.

  An update that changes nothing records nothing, because nothing happened.

  An update is recorded in the second version of a player's update,
  `tournament-player-updated-v2`, which says the account that made it, as
  every update a manager makes does. The first version is read, as everything
  kept is, but no longer written (`events.feature`).

  A moment is said in milliseconds. The scenarios under the Rule "Updating a
  player by their id updates that player and no other" hold the step definitions
  to changing only what an update gives, and only for the player it names. A
  character that cannot be seen is written \u and four hexadecimal digits, and a
  line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Updating a player is recorded, and is what the player is

    Scenario: Updating a player records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event
      And the first thing it recorded is a player being updated

    Scenario: Updating a player records the account that updated them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the first thing it recorded is a player being updated, caused by the account "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: An updated player has their new name
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the tournament has the player "Samantha Someone"

    Scenario: An updated player no longer has their old name
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the tournament has no player "Sam Someone"

    Scenario: An updated player represents what they were updated to
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update has the player represent "Canterbury Croquet Club"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" represents "Canterbury Croquet Club"

    Scenario: An updated player flies the flag they were updated to
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update has the player fly the flag "au"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" flies the flag "au"

    Scenario: An updated player has the world ranking name they were updated to
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the world ranking name "Samuel Someone"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: An update that gives no world ranking name makes it the name
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      And the update gives the player the world ranking name "   "
      When the player "Sam Someone" is updated
      Then the tournament's player "Samantha Someone" has the world ranking name "Samantha Someone"

    Scenario: An update of the world ranking name alone records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the world ranking name "Samuel Someone"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event

    Scenario: An update to a world ranking name that reads as no world ranking name records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the world ranking name "undefined"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event

    Scenario: A tournament rebuilt after a player was updated has their world ranking name as updated
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: An updated player keeps their place in the list
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the tournament's first player is "Samantha Someone"

    Scenario: An updated player has the handicap they were updated to
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" has the handicap "+4"

    Scenario: An update of the handicap alone records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event

    Scenario: A tournament rebuilt after a player was updated has the player as updated
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be called "Samantha Someone"
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Samantha Someone"

  Rule: A player keeps their slug when their name is corrected

    Scenario: A player renamed keeps their slug
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the tournament's player "Samantha Someone" has the slug "sam-someone"

  Rule: What is asked of a player added is asked of a player updated

    Scenario: A name that could not be a person's is refused as a person's is
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Sa"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "PersonName.TooShort"

    Scenario: A name another player has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "alex another"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A name an archived player has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the tournament is rebuilt from the stream
      And the update calls the player "Alex Another"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A player's own name in other capitals is theirs
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Sam someone" is updated
      Then the tournament has the player "Sam Someone"

  Rule: Only a player there is can be updated

    Scenario: Updating a player the tournament does not have is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then it is refused for breaking "Tournament.NoSuchPlayer"

  Rule: Updating a player by their id updates that player and no other

    Scenario: A player updated by their id keeps their name
      Given a stream where a tournament was created as "Spring Open"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the player "Alex Another" was updated to be known in the world rankings as "Another, Alex"
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament has the player "Alex Another"

    Scenario: A player updated by their id keeps their world ranking name
      Given a stream where a tournament was created as "Spring Open"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the player "Alex Another" was updated to be known in the world rankings as "Another, Alex"
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another" has the world ranking name "Another, Alex"

    Scenario: A player updated by their id has the handicap they were updated to
      Given a stream where a tournament was created as "Spring Open"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the player "Alex Another" was updated to be known in the world rankings as "Another, Alex"
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another" has the handicap "+4"

    Scenario: A player updated by their id keeps what they represent
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another" represents "Canterbury Croquet Club"

    Scenario: A player updated by their id keeps the flag they fly
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another" flies the flag "nz"

    Scenario: A player updated by their id keeps the world ranking name they were added with
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another" has the world ranking name "Another, Alex"

    Scenario: Of two players, the one updated by their id is updated under their own name
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Billie Bystander" has the handicap "+4"

    Scenario: Of two players, the one updated by their id keeps what they represent
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Billie Bystander-Brown" represents "Nelson Croquet Club"

    Scenario: Of two players, the one updated by their id keeps the flag they fly
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Billie Bystander-Brown" flies the flag "au"

    Scenario: Of two players, the one updated by their id keeps their world ranking name
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Billie Bystander-Brown" has the world ranking name "Bystander, Billie"

    Scenario: Of two players, updating one by their id leaves the other's name as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament has the player "Alex Another"

    Scenario: Of two players, updating one by their id leaves what the other represents as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Alex Another" represents "Canterbury Croquet Club"

    Scenario: Of two players, updating one by their id leaves the flag the other flies as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Alex Another" flies the flag "nz"

    Scenario: Of two players, updating one by their id leaves the other's world ranking name as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Billie Bystander-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Alex Another" has the world ranking name "Another, Alex"

    Scenario: Of two players, updating one by their id leaves the other's handicap as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update gives the player the handicap "+4"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174001" is updated by their id
      Then the tournament's player "Alex Another" has no handicap

    Scenario: Of two players, the first updated by their id keeps their world ranking name
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Alex Another-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament's player "Alex Another-Brown" has the world ranking name "Another, Alex"

    Scenario: Of two players, updating the first by their id leaves the second's name as it was
      Given a stream where a tournament was created as "Spring Open"
      And the player is to represent "Canterbury Croquet Club"
      And the player is to fly the flag "nz"
      And the player is to have the world ranking name "Another, Alex"
      And the player "Alex Another" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000" with what they are to be
      And the player is to represent "Nelson Croquet Club"
      And the player is to fly the flag "au"
      And the player is to have the world ranking name "Bystander, Billie"
      And the player "Billie Bystander" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174001" with what they are to be
      And the tournament is rebuilt from the stream
      And the update calls the player "Alex Another-Brown"
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is updated by their id
      Then the tournament has the player "Billie Bystander"

  Rule: An update that changes nothing records nothing

    Scenario: Updating a player to what they already are records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Sam Someone" is updated
      Then it has recorded 0 events

    Scenario: Updating a player to what they already are is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Sam Someone" is updated
      Then it is not refused

  Rule: An archived player, or a player in an archived tournament, cannot be updated

    Scenario: Updating an archived player is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "TournamentPlayer.Archived"

    Scenario: Updating a player in an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And it was archived
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then it is refused for breaking "Tournament.Archived"

  Rule: Where the sport has no world rankings a player's world ranking name is the one given, or their name where none is

    A player is known by their own name there unless another is given
    (`add_player.feature`), so a world ranking name an update gives is kept,
    the one the player already has among them, and correcting the name
    corrects it only where the update gives none.

    Scenario: A corrected name leaves the world ranking name the update carries
      Given a stream where a tournament was created in the sport "a6w"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      When the player "Sam Someone" is updated
      Then the tournament's player "Samantha Someone" has the world ranking name "Sam Someone"

    Scenario: A corrected name is the world ranking name where the update gives none
      Given a stream where a tournament was created in the sport "a6w"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      And the update gives the player the world ranking name "   "
      When the player "Sam Someone" is updated
      Then the tournament's player "Samantha Someone" has the world ranking name "Samantha Someone"

    Scenario: A corrected name is the world ranking name where the update gives none in a sport that is not ranked
      Given a stream where a tournament was created in the sport "rc"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Samantha Someone"
      And the update gives the player the world ranking name "   "
      When the player "Sam Someone" is updated
      Then the tournament's player "Samantha Someone" has the world ranking name "Samantha Someone"

    Scenario: A world ranking name an update gives is kept
      Given a stream where a tournament was created in the sport "a6w"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the world ranking name "Samuel Someone"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

  Rule: How a stream where a player is updated is read

    What is kept of a player the tournament does not have is passed over,
    whatever it says, and a stream where a player there is is updated to what
    cannot be, or updated when archived, is refused.

    Scenario: An update kept of a player the tournament does not have is passed over
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be called "Samantha Someone"
      And the last thing kept is of a player the tournament does not have
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Sam Someone"

    Scenario: An update kept of a player the tournament does not have is passed over unread
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be called "Samantha Someone"
      And the last thing kept is of a player the tournament does not have
      And the last thing kept has the player name ""
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Sam Someone"

    Scenario Outline: An update kept of a player there is that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be called "Samantha Someone"
      And the last thing kept has the player <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing  | kept      |
        | name   |           |
        | flag   | zz        |
        | moment | yesterday |

    Scenario: An update kept of an archived player is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Sam Someone" was kept as updated to be called "Samantha Someone"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

    Scenario: An update kept of an id that only begins as a player's does is passed over
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the player "Sam Someone" was updated to be called "Samantha Someone"
      And the last thing kept has the player id "tournament-player/123e4567"
      And the last thing kept has the player name ""
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Sam Someone"

  Rule: An update ties the player to the world ranking player it gives, and to nobody where it gives none

    An update says everything about a player again, the world ranking player
    they are tied to among it (`add_player.feature`). One that gives none
    leaves them tied to nobody, since a world ranking name typed rather than
    chosen is not known to be anybody in particular, and so does every update
    kept before players were tied. Tying a player to another world ranking
    player, or to none, is a change, and is recorded as one.

    Scenario: An update with a world ranking player ties the player to them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update ties the player to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: An update with no world ranking player leaves the player tied to nobody
      Given a stream where a tournament was created as "Spring Open"
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update gives the player the world ranking name "Samuel Someone"
      When the player "Sam Someone" is updated
      Then the tournament's player "Sam Someone" is tied to no world ranking player

    Scenario: An update of the world ranking player alone records it
      Given a stream where a tournament was created as "Spring Open"
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update ties the player to the world ranking player "ac-world-ranking-id/5d6e7f80-9a1b-4c2d-8e3f-4a5b6c7d8e9f"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event

    Scenario: An update that unties the player alone records it
      Given a stream where a tournament was created as "Spring Open"
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Sam Someone" is updated
      Then it has recorded 1 event

    Scenario: A tournament rebuilt after a player was updated tied has them tied
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A tournament rebuilt after an update kept with no world ranking player has the player tied to nobody
      Given a stream where a tournament was created as "Spring Open"
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is tied to no world ranking player
