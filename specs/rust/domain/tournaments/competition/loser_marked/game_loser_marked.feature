Feature: A game's loser is not marked as its winner

  A game's loser's score is kept as typed, and a mark on it means the score is
  the winner's, so a loser's score marked as the winner's is refused, as a game
  put down the wrong way round is (`game.feature`). A game can have no such
  mark whatever its points, since a drawn game is a game on equal points with
  no mark (`game.feature`).

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players
    And the tournament player "Sam Someone" was entered in it
    And the tournament player "Alex Another" was entered in it

  Rule: A game's loser's score is not marked as the winner's

    Scenario: A loser's score marked as the winner's is refused
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17w is added
      Then it is refused for breaking "Game.LoserMarked"

    Scenario: A loser's score marked as the winner's is refused whatever its points
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 17 to 26w is added
      Then it is refused for breaking "Game.LoserMarked"

    Scenario: A refused game is not kept
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17w is added
      Then the competition has 0 games
