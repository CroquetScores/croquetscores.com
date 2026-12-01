Feature: How a knockout has been played so far

  A knockout is not kept as a set of matches. Its matches are worked out from its draw, its
  players in the competition's order and the games that count. The players fill the draw's
  places in order, and the winner of each match goes on to meet the winner of the match next
  to theirs, until one player is left to win.

  A player whose opponent's place is empty, or is nobody because both players of the match
  before withdrew, has a bye and goes through without playing. A withdrawn player loses every
  match of theirs not already decided, unless they had played on past it, so a withdrawn player
  never wins a knockout they had not already won by the time they withdrew.

  A match is decided by what had happened by the time each player withdrew, in the order the
  withdrawals were recorded, and not by who has withdrawn now.

  The scenarios are about a knockout of four places, each round the best of 1, with three
  players: Sam Someone meets Alex Another in the first round, and Chris Third has a bye.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given a knockout draw of 4 places, each round the best of 1
    And "Sam Someone" is drawn in the next place
    And "Alex Another" is drawn in the next place
    And "Chris Third" is drawn in the next place

  Rule: A player with a bye goes through without playing

    Scenario: A player with a bye wins once both players drawn next to them withdraw
      Given the drawn player "Sam Someone" has withdrawn
      And the drawn player "Alex Another" has withdrawn
      When the knockout is played out
      Then the knockout is won by "Chris Third"

    Scenario: A player with a bye has not yet won while the match drawn next to them is undecided
      When the knockout is played out
      Then the knockout's winner is not yet known

  Rule: A bye sends a withdrawn player through only once they have played on past it

    Scenario: A withdrawn player with a bye does not win once both players drawn next to them withdraw
      Given the drawn player "Sam Someone" has withdrawn
      And the drawn player "Alex Another" has withdrawn
      And the drawn player "Chris Third" has withdrawn
      When the knockout is played out
      Then nobody wins the knockout

    Scenario: A withdrawn player who won their match before a bye does not win the knockout
      Given "Sam Someone" beat "Alex Another" in the knockout
      And the drawn player "Sam Someone" has withdrawn
      And the drawn player "Chris Third" has withdrawn
      When the knockout is played out
      Then nobody wins the knockout

    Scenario: A withdrawn player with a bye loses to the winner of the match drawn next to them
      Given "Sam Someone" beat "Alex Another" in the knockout
      And the drawn player "Chris Third" has withdrawn
      When the knockout is played out
      Then the knockout is won by "Sam Someone"

    Scenario: A player who used their bye and won the final before withdrawing still wins
      Given "Sam Someone" beat "Alex Another" in the knockout
      And "Chris Third" beat "Sam Someone" in the knockout
      And the drawn player "Chris Third" has withdrawn
      When the knockout is played out
      Then the knockout is won by "Chris Third"

    Scenario: The game a withdrawn player played after their bye still counts
      Given "Sam Someone" beat "Alex Another" in the knockout
      And "Chris Third" beat "Sam Someone" in the knockout
      And the drawn player "Chris Third" has withdrawn
      When the knockout is played out
      Then the game of "Chris Third" beating "Sam Someone" counts

  Rule: Of two players drawn to meet who both withdrew, the one who withdrew later goes through

    Scenario: The player who withdrew later goes through
      Given the drawn player "Sam Someone" has withdrawn
      And the drawn player "Alex Another" has withdrawn
      When the knockout is played out
      Then "Alex Another" goes through their match with "Sam Someone"

    Scenario: The player who withdrew later goes through whichever of the two it is
      Given the drawn player "Alex Another" has withdrawn
      And the drawn player "Sam Someone" has withdrawn
      When the knockout is played out
      Then "Sam Someone" goes through their match with "Alex Another"

    Scenario: A player who went through when their opponent withdrew, and won the final before withdrawing, still wins
      Given the drawn player "Sam Someone" has withdrawn
      And "Alex Another" beat "Chris Third" in the knockout
      And the drawn player "Alex Another" has withdrawn
      When the knockout is played out
      Then the knockout is won by "Alex Another"

    Scenario: The game a player played after going through, before withdrawing, still counts
      Given the drawn player "Sam Someone" has withdrawn
      And "Alex Another" beat "Chris Third" in the knockout
      And the drawn player "Alex Another" has withdrawn
      When the knockout is played out
      Then the game of "Alex Another" beating "Chris Third" counts

  Rule: A player is drawn against the other player of their match not yet decided

    So that whoever scores a game can be told who the winner was playing. A
    player waiting on a bye, or on the match drawn next to theirs, is drawn
    against nobody yet, and so is a player who is out or has won the knockout.

    Scenario: A player is drawn against who they meet in the first round
      When the knockout is played out
      Then "Sam Someone" is drawn against "Alex Another"

    Scenario: Either player of a match is drawn against the other
      When the knockout is played out
      Then "Alex Another" is drawn against "Sam Someone"

    Scenario: A player with a bye is drawn against nobody while the match drawn next to them is undecided
      When the knockout is played out
      Then "Chris Third" is drawn against nobody

    Scenario: A player who won their match is drawn against who they meet next
      Given "Sam Someone" beat "Alex Another" in the knockout
      When the knockout is played out
      Then "Sam Someone" is drawn against "Chris Third"

    Scenario: A player whose opponent withdrew is drawn against who they meet next
      Given the drawn player "Alex Another" has withdrawn
      When the knockout is played out
      Then "Sam Someone" is drawn against "Chris Third"

    Scenario: A player who lost their match is drawn against nobody
      Given "Sam Someone" beat "Alex Another" in the knockout
      When the knockout is played out
      Then "Alex Another" is drawn against nobody

    Scenario: The player who won the knockout is drawn against nobody
      Given "Sam Someone" beat "Alex Another" in the knockout
      And "Chris Third" beat "Sam Someone" in the knockout
      When the knockout is played out
      Then "Chris Third" is drawn against nobody

  Rule: The losers of a round are told in the order of the draw, for a losers knockout to take

    A losers knockout is filled with whoever lost a round of another
    knockout, in the order they were drawn there (`enter_loser.feature`), so
    the knockout says who lost each match of a round: the player who did not
    go through, nobody where the match was a bye, and not yet known where it
    is not decided.

    Scenario: The loser of a match decided is the player who did not go through
      Given "Sam Someone" beat "Alex Another" in the knockout
      When the knockout is played out
      Then the loser of the first match of the first round is "Alex Another"

    Scenario: The loser of a match not decided is not yet known
      When the knockout is played out
      Then the loser of the first match of the first round is not yet known

    Scenario: The loser of a bye is nobody
      Given "Sam Someone" beat "Alex Another" in the knockout
      When the knockout is played out
      Then the loser of the second match of the first round is nobody
