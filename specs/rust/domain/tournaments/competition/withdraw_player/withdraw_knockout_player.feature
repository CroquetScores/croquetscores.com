Feature: Withdrawing a player from a knockout

  A withdrawn player keeps their place in the knockout's draw, so they still fill it. In a
  knockout their games count, since each decided a match that stands (`knockout_play.feature`).

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a competition with no players
    And the tournament player "Sam Someone" was entered in it

  Rule: In a knockout, a player withdrawn keeps their place in the draw

    The knockout has four places, each round the best of 1, so Sam Someone
    meets Alex Another and Pat Player meets Kim Keeper in the first round.

    Background:
      Given the competition is a knockout of 4 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And the tournament player "Kim Keeper" was entered in it

    Scenario: A player withdrawn from a knockout keeps their order
      Given the competition is rebuilt from its stream
      When the player "Sam Someone" is withdrawn
      Then the competition's player "Sam Someone" has the order 10000

    Scenario: A player whose withdrawal is reversed before their opponent plays on plays again
      Given the player "Sam Someone" withdrew from it
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Sam Someone" is reversed
      Then the competition's player "Sam Someone" has not withdrawn

    Scenario: Reversing a withdrawal once the opponent who went through has played on is refused
      Given the player "Sam Someone" withdrew from it
      And the game of "Pat Player" beating "Kim Keeper" 26 to 3 was added to it
      And the game of "Alex Another" beating "Pat Player" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Sam Someone" is reversed
      Then it is refused for breaking "Competition.WinnerHasPlayedOn"

    Scenario: Reversing a withdrawal once the opponent's next game is archived is not refused
      Given the player "Sam Someone" withdrew from it
      And the game of "Pat Player" beating "Kim Keeper" 26 to 3 was added to it
      And the game of "Alex Another" beating "Pat Player" 26 to 20 was added to it
      And the game of "Alex Another" beating "Pat Player" 26 to 20 was archived
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Sam Someone" is reversed
      Then the competition's player "Sam Someone" has not withdrawn

  Rule: In a knockout, a withdrawal is not reversed where a later game would be left played by somebody who had not got there

    The knockout has eight places, each round the best of 1, and six players,
    so Sam Someone meets Alex Another, Pat Player meets Kim Keeper and Lee
    Fifth meets Jo Sixth in the first round, and the last two places are
    byes, so the winner of Lee Fifth and Jo Sixth has a bye in the second
    round.

    Background:
      Given the competition is a knockout of 8 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And the tournament player "Kim Keeper" was entered in it
      And the tournament player "Lee Fifth" was entered in it
      And the tournament player "Jo Sixth" was entered in it
      And a bye was entered in it
      And a bye was entered in it

    Scenario: Reversing a withdrawal once the opponent who went through has played in a later round is refused
      Given the player "Alex Another" withdrew from it
      And the game of "Pat Player" beating "Kim Keeper" 26 to 3 was added to it
      And the player "Pat Player" withdrew from it
      And the game of "Lee Fifth" beating "Jo Sixth" 26 to 5 was added to it
      And the game of "Sam Someone" beating "Lee Fifth" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Alex Another" is reversed
      Then it is refused for breaking "Competition.WinnerHasPlayedOn"

    Scenario: Reversing the withdrawal of one of two withdrawn opponents, once the player drawn next to them has played on, is refused
      Given the player "Pat Player" withdrew from it
      And the player "Kim Keeper" withdrew from it
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Lee Fifth" beating "Jo Sixth" 26 to 5 was added to it
      And the game of "Sam Someone" beating "Lee Fifth" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Pat Player" is reversed
      Then it is refused for breaking "Competition.WinnerHasPlayedOn"

    Scenario: Reversing the withdrawal of a player who had a bye and played on is not refused
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Pat Player" beating "Kim Keeper" 26 to 3 was added to it
      And the game of "Sam Someone" beating "Pat Player" 26 to 10 was added to it
      And the game of "Lee Fifth" beating "Jo Sixth" 26 to 5 was added to it
      And the game of "Lee Fifth" beating "Sam Someone" 26 to 20 was added to it
      And the player "Lee Fifth" withdrew from it
      And the competition is rebuilt from its stream
      When the withdrawal of the player "Lee Fifth" is reversed
      Then the competition's player "Lee Fifth" has not withdrawn

  Rule: In a knockout, a player who withdraws keeps the matches decided before they did

    The knockout has eight places, each round the best of 1, and six players,
    as in the rule before.

    Background:
      Given the competition is a knockout of 8 places, each round the best of 1
      And the tournament player "Alex Another" was entered in it
      And the tournament player "Pat Player" was entered in it
      And the tournament player "Kim Keeper" was entered in it
      And the tournament player "Lee Fifth" was entered in it
      And the tournament player "Jo Sixth" was entered in it
      And a bye was entered in it
      And a bye was entered in it

    Scenario: A player beaten by an opponent who went through by a withdrawal, and withdrew since, plays no more
      Given the player "Sam Someone" withdrew from it
      And the game of "Pat Player" beating "Kim Keeper" 26 to 3 was added to it
      And the game of "Alex Another" beating "Pat Player" 26 to 20 was added to it
      And the player "Alex Another" withdrew from it
      And the game of "Lee Fifth" beating "Jo Sixth" 26 to 5 was added to it
      And the competition is rebuilt from its stream
      When the game of "Pat Player" beating "Lee Fifth" 26 to 20 is added
      Then it is refused for breaking "Competition.NotDrawnToMeet"
