Feature: Moving a player up or down in a knockout

  A knockout is drawn in the competition's order, so once it has a game in use, moving a player
  is refused. An archived game fixes nothing.

  Moving a player in a knockout is as it is in a block: the player is given the order halfway
  between the two they now come between, rounded down, and nothing else moves. A withdrawn
  player is passed over, since the player above or below is the nearest one who has not
  withdrawn, and a withdrawn player can only have their withdrawal reversed, so moving one is
  refused.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players

  Rule: A knockout with a game has its draw fixed

    Scenario: Moving a player in a knockout with a game is refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the player "Pat Player" is moved up
      Then it is refused for breaking "Competition.DrawFixed"

    Scenario: Moving a player in a knockout whose only game is archived is not refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the player "Pat Player" is moved up
      Then the competition's second player is "Pat Player"

    Scenario: Moving a player in a knockout with no games is not refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the competition is rebuilt from its stream
      When the player "Alex Another" is moved up
      Then the competition's first player is "Alex Another"

    Scenario: Moving a player in a block with a game is not refused
      Given the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the player "Pat Player" is moved up
      Then the competition's second player is "Pat Player"

  Rule: A bye is moved by its place in the order

    Background:
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" has the order 10000
      And the tournament player "Alex Another" has the order 20000
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And a bye was entered in it

    Scenario: A bye moved up comes before the player above it
      Given the competition is rebuilt from its stream
      When the bye with the order 30000 is moved up
      Then the competition's second player is a bye

    Scenario: A bye moved down comes after the player below it
      Given the tournament player "Chris Third" has the order 40000
      And the tournament player "Chris Third" was entered in it
      And the competition is rebuilt from its stream
      When the bye with the order 30000 is moved down
      Then the competition's fourth player is a bye

    Scenario: Of two byes, only the one moved moves
      Given a bye was entered in it
      And the competition is rebuilt from its stream
      When the bye with the order 30000 is moved up
      Then the competition's third player is "Alex Another"

    Scenario: A bye with no such order is refused
      Given the competition is rebuilt from its stream
      When the bye with the order 15000 is moved up
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: Moving a bye in a knockout with a game is refused
      Given a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the bye with the order 30000 is moved up
      Then it is refused for breaking "Competition.DrawFixed"
