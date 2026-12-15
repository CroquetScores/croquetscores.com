Feature: Entering a tournament's player in a knockout, or as a bye

  A knockout is drawn in the competition's order, so once it has a game, archived or not, a
  player entered would move others in the draw, and is refused. A knockout holds only as many
  players as its draw has places, so entering one once every place is filled is refused too:
  that player would never play.

  Where there are fewer players than places, the places left over are filled with byes. A bye
  is entered as a player is, but is nobody: its tournament player and its id are both the
  all-zero id, so a draw can have as many byes as it needs. A bye is entered last, 10,000 after
  the highest order there is, since it has no order in the tournament, unless whoever asks says
  the place it is to go in, and it fills a place as a player does. A block or a Swiss has no draw,
  so a bye entered in one is refused as `Competition.ByeOutsideKnockout`.

  A withdrawn player keeps their place in the draw, so they still fill it.

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: A knockout with a game has its draw fixed

    Scenario: Entering a player in a knockout with a game is refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And a bye was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then it is refused for breaking "Competition.DrawFixed"

    Scenario: Entering a player in a knockout whose only game is archived is not refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And a bye was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the bye with the order 40000 was removed from it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

    Scenario: Entering a player in a knockout with no games is not refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

    Scenario: Entering a player in a block with a game is not refused
      Given the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

  Rule: A knockout holds no more players than its draw has places

    Scenario: Entering a player in a knockout whose places are all filled is refused
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then it is refused for breaking "Competition.DrawFull"

    Scenario: A tournament player refused for a full draw is not entered
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition does not have the tournament player "Pat Player"

    Scenario: Entering the player who fills the last place is not refused
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

    Scenario: A withdrawn player still fills their place
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the player "Alex Another" withdrew from it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then it is refused for breaking "Competition.DrawFull"

    Scenario: A removed player's place can be filled again
      Given the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the player "Alex Another" was removed from it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

    Scenario: A block holds as many players as are entered
      Given the competition is a block, each match the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then the competition has the tournament player "Pat Player"

  Rule: In a knockout, a bye fills a place as a player does

    Scenario: Entering a bye in a knockout records a player being entered
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      When a bye is entered
      Then it has recorded 1 event
      And the first thing it recorded is a player being entered

    Scenario: A bye entered is in the competition
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      When a bye is entered
      Then the competition has 1 bye

    Scenario: A bye is known by the id whose every digit is 0
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      When a bye is entered
      Then the competition's bye has the id "competition-player/00000000-0000-0000-0000-000000000000"

    Scenario: A bye is the tournament player whose every digit is 0
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      When a bye is entered
      Then the competition's bye is the tournament player "tournament-player/00000000-0000-0000-0000-000000000000"

    Scenario: A second bye can be entered
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered
      Then the competition has 2 byes

    Scenario: A bye is entered after the players there are
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" has the order 10000
      And the tournament player "Sam Someone" was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered
      Then the competition's second player is a bye

    Scenario: A bye is given 10,000 after the highest order there is
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" has the order 10000
      And the tournament player "Sam Someone" was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered
      Then the competition's bye has the order 20000

    Scenario: A competition rebuilt after a bye was entered has it
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it
      When the competition is rebuilt from its stream
      Then the competition has 1 bye

    Scenario: A bye entered in a knockout whose places are all filled is refused
      Given a competition with no players
      And the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered
      Then it is refused for breaking "Competition.DrawFull"

    Scenario: A player entered in a knockout whose last place a bye fills is refused
      Given a competition with no players
      And the competition is a knockout of 2 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered
      Then it is refused for breaking "Competition.DrawFull"

    Scenario: A bye entered in a knockout with a game is refused
      Given a competition with no players
      And the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it
      And a bye was entered in it
      And a bye was entered in it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When a bye is entered
      Then it is refused for breaking "Competition.DrawFixed"

    Scenario Outline: A bye entered in a competition with no draw is refused
      Given a competition with no players
      And the competition is <kind>
      When a bye is entered
      Then it is refused for breaking "Competition.ByeOutsideKnockout"

      Examples:
        | kind                              |
        | a block, each match the best of 1 |
        | a Swiss                           |

  Rule: A player or a bye can be entered in a place

    Whoever asks may say the place in the competition's order, counted from
    the first, where the player or bye is to go, rather than the order the
    tournament gives them. Whoever was in that place, and everyone after,
    comes one place later. A draw has no gaps, so a place past the end of
    those entered is refused.

    An app that makes a draw of its own, with the byes where it means them to
    be, enters each player and bye in its place. Without a place, a player
    goes to their order in the tournament and a bye goes last, so a draw
    entered in order comes out in another once the tournament's players have
    been moved.

    Background:
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Sam Someone" has the order 10000
      And the tournament player "Alex Another" has the order 20000
      And the tournament player "Sam Someone" was entered in it
      And the tournament player "Alex Another" was entered in it

    Scenario: A bye entered in a place is in that place
      Given the competition is rebuilt from its stream
      When a bye is entered in the second place
      Then the competition's second player is a bye

    Scenario: The player who was in the place comes one place later
      Given the competition is rebuilt from its stream
      When a bye is entered in the second place
      Then the competition's third player is "Alex Another"

    Scenario: A bye entered in a place is given the order halfway between its neighbours
      Given the competition is rebuilt from its stream
      When a bye is entered in the second place
      Then the competition's bye has the order 15000

    Scenario: A player entered in a place is there whatever their order in the tournament
      Given the tournament player "Pat Player" has the order 30000
      And the competition is rebuilt from its stream
      When the tournament player "Pat Player" is entered in the first place
      Then the competition's first player is "Pat Player"

    Scenario: A bye entered in the place after the last is put last
      Given the competition is rebuilt from its stream
      When a bye is entered in the third place
      Then the competition's third player is a bye

    Scenario: A place past the end of those entered is refused
      Given the competition is rebuilt from its stream
      When a bye is entered in the fourth place
      Then it is refused for breaking "Competition.NoSuchPlace"

    Scenario: Entering in a place with no room spaces the players out and then enters
      Given the tournament player "Pat Player" has the order 10001
      And the tournament player "Pat Player" was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered in the second place
      Then it has recorded 2 events

    Scenario: A bye entered in a place is still refused once the draw is full
      Given a bye was entered in it
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When a bye is entered in the first place
      Then it is refused for breaking "Competition.DrawFull"
