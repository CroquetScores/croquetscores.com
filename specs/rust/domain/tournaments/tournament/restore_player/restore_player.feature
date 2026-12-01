Feature: Restoring a tournament's archived player

  An archived player (`archive_player.feature`) can be restored, and is then as
  they were before they were archived. Their name was kept for them while they
  were archived, so nobody else can have it. They keep the order they were
  given when they were archived, so they come back after the players who
  stayed in use rather than in the place they had, which somebody else may
  have been moved into since.

  Restoring a player who is not archived records nothing, because nothing
  happened.

  An archived tournament can only be restored (`restore.feature`), so
  restoring a player in one is refused: the tournament is restored first.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Restoring a player is recorded, and the player is no longer archived

    Scenario: Restoring a player records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then it has recorded 1 event
      And the first thing it recorded is a player being restored

    Scenario: A restored player is not archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then the tournament's player "Sam Someone" is not archived

    Scenario: A tournament rebuilt after a player was restored has the player not archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Sam Someone" was restored
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is not archived

    Scenario: A restored player keeps the order they were given when archived
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then the tournament's player "Sam Someone" has the order 30000

    Scenario: A restored player comes after those that stayed in use
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then the tournament's first player is "Alex Another"

  Rule: Only a player there is can be restored

    Scenario: Restoring a player the tournament does not have is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is restored by their id
      Then it is refused for breaking "Tournament.NoSuchPlayer"

  Rule: Restoring a player who is not archived records nothing

    Scenario: Restoring a player who is not archived records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then it has recorded 0 events

    Scenario: Restoring a player who is not archived is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then it is not refused

  Rule: A player in an archived tournament cannot be restored

    Scenario: Restoring a player in an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And it was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is restored
      Then it is refused for breaking "Tournament.Archived"

  Rule: A stream where a player is restored is read as the old site reads it

    Scenario: A restoring kept of a player the tournament does not have is passed over
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Sam Someone" was restored
      And the last thing kept is of a player the tournament does not have
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is archived

    Scenario: A restoring kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Sam Someone" was restored
      And the last thing kept has the player moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"
