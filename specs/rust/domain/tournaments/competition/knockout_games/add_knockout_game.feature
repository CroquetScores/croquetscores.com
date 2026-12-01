Feature: Adding a game to a knockout

  In a knockout, a game is between the two players drawn to meet in a match not yet decided. A
  knockout has to send somebody through, so a game on equal points has to say who won it. A
  knockout's match is the best of its round's best-of, and a game waits until the draw is filled.
  A player drawn against a bye goes through without playing.

  The block rules are in `add_game.feature`.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players
    And the tournament player "Sam Someone" was entered in it
    And the tournament player "Alex Another" was entered in it
    And the tournament player "Chris Third" was entered in it

  Rule: A game on equal points is kept where the tournament allows drawn games, but for a knockout

    Scenario: A game on equal points with no mark is refused where drawn games are not allowed
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 6 to 6 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

    Scenario: A game on equal points with no mark is kept where the tournament allows drawn games
      Given drawn games are allowed
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 6 to 6 is added
      Then the competition has the game of "Sam Someone" beating "Alex Another" 6 to 6

    Scenario: A game on equal points with no mark in a knockout is refused where the tournament allows drawn games
      Given drawn games are allowed
      And the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 6 to 6 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

    Scenario: A game on equal points with the winner's score marked in a knockout is kept
      Given the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 6w to 6 is added
      Then the competition has the game of "Sam Someone" beating "Alex Another" 6w to 6

  Rule: In a knockout, a game is between the two drawn to meet in a match not yet decided

    The knockout has four places, each round the best of 1, and Pat Fourth is
    entered as well, so Sam Someone meets Alex Another and Chris Third meets
    Pat Fourth in the first round.

    Background:
      Given the tournament player "Pat Fourth" was entered in it
      And the competition is a knockout of 4 places, each round the best of 1

    Scenario: A game between two players drawn to meet in the first round is added
      Given the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 17 is added
      Then the competition has 1 game

    Scenario: A game between two players not drawn to meet is refused
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then it is refused for breaking "Competition.NotDrawnToMeet"

    Scenario: The knockout is drawn in the competition's order
      Given the player "Chris Third" was moved to the order 15000
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then the competition has 1 game

    Scenario: A second game of a match the best of 1 is refused
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: The winners of the first round meet in the second
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Pat Fourth" beating "Chris Third" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Pat Fourth" beating "Sam Someone" 26 to 3 is added
      Then the competition has 3 games

    Scenario: A loser of the first round plays no more
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Pat Fourth" beating "Chris Third" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Pat Fourth" 26 to 3 is added
      Then it is refused for breaking "Competition.NotDrawnToMeet"

    Scenario: A player whose next opponent is not yet known has nobody to meet
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Pat Fourth" 26 to 3 is added
      Then it is refused for breaking "Competition.NotDrawnToMeet"

    Scenario: The final once played leaves nobody to meet
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Pat Fourth" beating "Chris Third" 26 to 20 was added to it
      And the game of "Pat Fourth" beating "Sam Someone" 26 to 3 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Pat Fourth" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match whose game is archived is not decided
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

  Rule: In a knockout, a match is the best of its round's best-of

    The knockout has four places, its first round the best of 3 and its
    second the best of 1, and Pat Fourth is entered as well.

    Background:
      Given the tournament player "Pat Fourth" was entered in it
      And the competition is a knockout of 4 places, its first round the best of 3 and its second the best of 1

    Scenario: A second game of a match the best of 3 is added
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A third game of a match at 1 each is added
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 5 is added
      Then the competition has 3 games

    Scenario: A game of a match won 2 to 0 is refused
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: The winner of a match the best of 3 goes through
      Given the game of "Alex Another" beating "Sam Someone" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the game of "Chris Third" beating "Pat Fourth" 26 to 1 was added to it
      And the game of "Chris Third" beating "Pat Fourth" 26 to 2 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Chris Third" 26 to 3 is added
      Then the competition has 6 games

  Rule: In a knockout, a game waits until the draw is filled

    Scenario: A game in a knockout with a place left empty is refused
      Given the competition is a knockout of 4 places, each round the best of 1
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.DrawNotFilled"

    Scenario: A game in a knockout with one place left empty beside a bye is refused
      Given the competition is a knockout of 8 places, each round the best of 1
      And the tournament player "Pat Fourth" was entered in it
      And the tournament player "Jo Fifth" was entered in it
      And the tournament player "Lee Sixth" was entered in it
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.DrawNotFilled"

    Scenario: A game in a knockout whose places the players and byes fill is added
      Given the competition is a knockout of 8 places, each round the best of 1
      And the tournament player "Pat Fourth" was entered in it
      And the tournament player "Jo Fifth" was entered in it
      And the tournament player "Lee Sixth" was entered in it
      And a bye was entered in it
      And a bye was entered in it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 1 game

    Scenario: A game in a knockout whose places the players fill is added
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Pat Fourth" was entered in it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 1 game

    Scenario: A withdrawn player still fills their place
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Pat Fourth" was entered in it
      And the player "Pat Fourth" withdrew from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 1 game

    Scenario: A removed player's place is left empty
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Pat Fourth" was entered in it
      And the player "Pat Fourth" was removed from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.DrawNotFilled"

    Scenario: A game in a knockout with more players than places is refused
      Given the competition is a knockout of 2 places, each round the best of 1
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.DrawNotFilled"

    Scenario: A game refused for a draw not filled is not added
      Given the competition is a knockout of 4 places, each round the best of 1
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 0 games

    Scenario: A block is played whatever number of players it has
      Given the competition is a block, each match the best of 1
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 1 game

  Rule: In a knockout, a player drawn against a bye goes through without playing

    The knockout has four places, each round the best of 1, and a bye is
    entered after the three players, so Chris Third is drawn against it.

    Background:
      Given the competition is a knockout of 4 places, each round the best of 1
      And a bye was entered in it

    Scenario: A player drawn against a bye has nobody to meet in the first round
      Given the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 3 is added
      Then it is refused for breaking "Competition.NotDrawnToMeet"

    Scenario: A player drawn against a bye meets the winner of the match drawn next to theirs
      Given the game of "Alex Another" beating "Sam Someone" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Alex Another" 26 to 3 is added
      Then the competition has 2 games

    Scenario: A game with a bye is refused as a game with nobody the competition has is
      Given the competition is rebuilt from its stream
      When the game of "Chris Third" beating a bye 26 to 0 is added
      Then it is refused for breaking "Competition.NoSuchPlayer"

  Rule: In a knockout, a withdrawn player's opponent goes through without playing

    The knockout has four places, each round the best of 1, and Pat Fourth is
    entered as well, so Sam Someone meets Alex Another and Chris Third meets
    Pat Fourth in the first round.

    Background:
      Given the tournament player "Pat Fourth" was entered in it
      And the competition is a knockout of 4 places, each round the best of 1

    Scenario: A withdrawn player's opponent meets the winner of the match drawn next to theirs
      Given the player "Alex Another" withdrew from it
      And the game of "Chris Third" beating "Pat Fourth" 26 to 3 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A player withdrawn after winning their match plays no more
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the player "Sam Someone" withdrew from it
      And the game of "Chris Third" beating "Pat Fourth" 26 to 3 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "CompetitionPlayer.Withdrawn"
