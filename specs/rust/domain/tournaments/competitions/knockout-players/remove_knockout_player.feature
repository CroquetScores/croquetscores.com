Feature: Removing a player from a knockout

  A knockout's draw is fixed once it has a game in use, so no player can be removed from a
  knockout whose draw is fixed. A bye is removed by its place in the order, since every bye has
  the same id.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players
    And the tournament player "Sam Someone" was entered in it

  Rule: A knockout with a game in use has its draw fixed

    Scenario: Removing a player with no games from a knockout with a game is refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the player "Pat Player" is removed
      Then it is refused for breaking "Competition.DrawFixed"

    Scenario: Removing a player with no games from a knockout whose only game is archived is not refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the player "Pat Player" is removed
      Then the competition does not have the tournament player "Pat Player"

  Rule: Either player of a knockout's only game, archived, can be removed

    The knockout has two places, its one round the best of 1, and the game
    between its two players has been archived.

    Background:
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the competition is rebuilt from its stream

    Scenario Outline: Either player is removed
      When the player "<player>" is removed
      Then the competition does not have the tournament player "<player>"

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |

    Scenario Outline: The archived game goes with whichever is removed
      When the player "<player>" is removed
      Then the competition has 0 games

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |

  Rule: A bye is removed by its place in the order

    Sam Someone is entered with the order 10,000, so the bye entered after them has
    20,000.

    Background:
      Given the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it

    Scenario: A bye removed is no longer in the competition
      Given the competition is rebuilt from its stream
      When the bye with the order 20000 is removed
      Then the competition has 0 byes

    Scenario: Of two byes, only the one removed goes
      Given a bye was entered in it
      And the competition is rebuilt from its stream
      When the bye with the order 30000 is removed
      Then the competition's bye has the order 20000

    Scenario: A bye with no such order is refused
      Given the competition is rebuilt from its stream
      When the bye with the order 15000 is removed
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: Removing a bye in a knockout with a game is refused
      Given the tournament player "Alex Another" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the bye with the order 20000 is removed
      Then it is refused for breaking "Competition.DrawFixed"

    Scenario: Removing a bye in a knockout whose only game is archived is not refused
      Given the tournament player "Alex Another" was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the bye with the order 20000 is removed
      Then the competition has 1 bye
