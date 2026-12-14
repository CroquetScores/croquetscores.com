Feature: Removing an archived player from a knockout

  A knockout whose draw is fixed keeps its archived player's place, so they cannot be removed
  from it.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players
    And the tournament player "Sam Someone" was entered in it

  Rule: A knockout with a game has its draw fixed

    Scenario: Removing a player with no games from a knockout with a game is refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And a bye was entered in it
      And the game of "Alex Another" beating "Sam Someone" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the archived tournament player "Pat Player" is removed
      Then it is refused for breaking "Competition.DrawFixed"
