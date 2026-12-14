Feature: Archiving a tournament's player

  A player can be archived: kept, with everything they are, but set aside, so
  that a player entered by mistake is out of the way. An archived player keeps
  their name, so no other player can be given it (`add_player.feature`), and
  can be restored (`restore_player.feature`), which is all that can be done to
  them until they are. They are out of the way, so they are put last, and
  stay last: they are listed after every player still in use, whatever order
  they have, among them players added after they were archived. They are also
  given 10,000 more than the highest order in the tournament, as a player
  added is (`add_player.feature`), so that archived players are listed in the
  order they were archived, and one restored comes back after the players in
  use when they were archived (`restore_player.feature`). Their new order still
  counts, so no order is given twice.

  A player who has played any games in the tournament cannot be archived,
  since the games would then be against somebody who is no longer there. The
  games are not the tournament's to know: they are played in its
  competitions, archived ones among them. So whatever asks for a player to be
  archived says whether the player has played any in any of them, as it says
  which player. A player archived is taken out of every competition they are
  in, which is the competitions' to do (`removeArchivedPlayer.feature`).

  Archiving a player who is already archived records nothing, because nothing
  happened.

  An archived tournament can only be restored (`restore.feature`), so
  archiving a player in one is refused.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: A player who has played no games can be archived

    Scenario: Archiving a player records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then it has recorded 1 event
      And the first thing it recorded is a player being archived

    Scenario: An archived player is archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then the tournament's player "Sam Someone" is archived

    Scenario: An archived player is still one of the tournament's players
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then the tournament has the player "Sam Someone"

    Scenario: A tournament rebuilt after a player was archived has the player archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is archived

  Rule: An archived player is put last

    Scenario: An archived player is given 10,000 more than the highest order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then the tournament's player "Sam Someone" has the order 30000

    Scenario: An archived player comes after those in use
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then the tournament's first player is "Alex Another"

    Scenario: A tournament rebuilt after a player was archived has them last
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Sam Someone" was archived
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" has the order 30000

    Scenario: A player added after an archived one comes before them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Alex Another" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's first player is "Alex Another"
      And the tournament's second player is "Sam Someone"

    Scenario: Archived players are listed in the order they were archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Sam Someone" was archived
      And the player "Pat Player" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's first player is "Pat Player"
      And the tournament's second player is "Alex Another"
      And the tournament's third player is "Sam Someone"

  Rule: A player who has played games cannot be archived

    Scenario: Archiving a player who has played games is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played games
      When the player "Sam Someone" is archived
      Then it is refused for breaking "TournamentPlayer.HasGames"

  Rule: Only a player there is can be archived

    Scenario: Archiving a player the tournament does not have is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is archived by their id
      Then it is refused for breaking "Tournament.NoSuchPlayer"

  Rule: Archiving an archived player records nothing

    Scenario: Archiving an archived player records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then it has recorded 0 events

    Scenario: Archiving an archived player is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then it is not refused

  Rule: A player in an archived tournament cannot be archived

    Scenario: Archiving a player in an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And it was archived
      And the tournament is rebuilt from the stream
      And the player "Sam Someone" has played no games
      When the player "Sam Someone" is archived
      Then it is refused for breaking "Tournament.Archived"

  Rule: A stream where a player is archived is read as the old site reads it

    Scenario: An archiving kept of a player the tournament does not have is passed over
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the last thing kept is of a player the tournament does not have
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is not archived

    Scenario Outline: An archiving kept of a player there is that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the last thing kept has the player <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing  | kept      |
        | order  | 0         |
        | order  | 1.5       |
        | moment | yesterday |
