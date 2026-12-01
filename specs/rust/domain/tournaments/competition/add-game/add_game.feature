Feature: Adding a game to a competition

  The games of a competition are its own, as its players are
  (`enterPlayer.feature`): many are played, and scorers enter them at once,
  so they are kept with the competition rather than the tournament. A game is
  added with an id of its own, given by whatever adds it, between two of the
  competition's players, and says who won and the score (`Game.feature`). The
  competition lists its games in the order they were added, archived ones
  among them, which is the order they were played in.

  Both players have to be in the competition, so a player it does not have is
  refused. A withdrawn player plays no more of it (`withdrawPlayer.feature`),
  so a game with one is refused as the player refuses it. No two games have
  the same id, since the id is how a game is archived and restored.

  What kind of competition it is, and a knockout's draw, are the tournament's
  (`addBlock.feature`, `addKnockout.feature`, `addSwiss.feature`), and so is
  whether drawn games are allowed (`create.feature`), so whatever adds a game
  says them, as it says who may add one. A knockout has to send somebody
  through, so a game in one on equal points has to say who won it
  (`Game.feature`) even where the tournament allows drawn games. The scenarios
  here are about a block, each match the best of 1, in a tournament that does
  not allow drawn games, unless they say otherwise.

  In a block, every player plays every other, and the two of them play a
  match of the block's best-of. A match is decided once one of them has won
  more games than the other could still win, or every game of it has been
  played, so a game between two players whose match is decided is refused. A
  drawn game (`Game.feature`) is one of the match's games played, but won by
  neither of them.

  A block whose matches are the best of 1 is played in rounds instead, as the
  Australian President's Eights is, every player meeting every other once in
  each round: each game is a match of its own, and two players can meet in as
  many rounds as the block has. So a game in it is refused only for what any
  game is, as a game in a Swiss is. A
  Swiss pairs its players round by round, and two players can meet in more
  than one round, so a game in a Swiss is refused only for what any game is.

  A knockout is drawn in the competition's order (`move_player.feature`): the
  first player meets the second in the first round, the third meets the
  fourth, and so on, each match the best of that round's best-of. The winner
  of a match goes through to the next round, where they meet the winner of
  the match drawn next to theirs, until one player is left. So a game in a
  knockout is refused unless its two players are the two drawn to meet in a
  match not yet decided, the match being decided once one of them has won
  more than half its games.

  A knockout is played only once its draw is filled: once it has as many
  players as places, counting the byes entered in it (`enterPlayer.feature`)
  and the withdrawn players, who keep their places. Until then a game in it
  is refused for breaking `Competition.DrawNotFilled`, since who meets whom is not
  settled while a place is left empty, and the manager is to say where the
  byes go rather than have them fall at the end. A draw made smaller after
  its players were entered can leave more players than places, and a game in
  it is refused for the same reason. A player removed from the competition
  fills no place, and nor does a tournament player archived, since archiving
  removes them from it. A player drawn against a bye goes through without
  playing, and a bye is nobody, so a game with one is refused as a game with
  a player the competition does not have is.

  A withdrawn player keeps their place in a knockout's draw
  (`withdrawPlayer.feature`), and loses every match of theirs not already
  decided, so that their opponent goes through without playing, as with a
  bye.

  Every one of a knockout's games depends on where its players are drawn, so
  once it has a game in use, its draw is fixed: entering, moving or removing
  a player in it is refused (`enterPlayer.feature`, `move_player.feature`,
  `removePlayer.feature`). An archived game fixes nothing, since it counts
  for nothing, and one whose players are no longer drawn to meet is refused
  if it is restored, as adding it would be (`restoreGame.feature`).

  An archived game no longer counts (`archiveGame.feature`): it decides no
  match and sends nobody through.

  A scenario that does not say what order a tournament player has gives the
  tournament players it names orders 10,000 apart, in the order it first
  names them (`enterPlayer.feature`).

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

  Rule: Both players are the competition's, and playing

    Scenario: A winner the competition does not have is refused
      Given the competition is rebuilt from its stream
      When the game of "Pat Fourth" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: A loser the competition does not have is refused
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Pat Fourth" 26 to 17 is added
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: A player removed is no longer one to play
      Given the player "Chris Third" was removed from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: A withdrawn winner is refused
      Given the player "Sam Someone" withdrew from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "CompetitionPlayer.Withdrawn"

    Scenario: A withdrawn loser is refused
      Given the player "Alex Another" withdrew from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "CompetitionPlayer.Withdrawn"

    Scenario: A refused game is not added
      Given the player "Alex Another" withdrew from it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 0 games

  Rule: In a block whose matches are the best of 1, two players can meet more than once

    Scenario: A second game between two players of a block the best of 1 is added
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A third game between two players of a block the best of 1 is added
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 5 is added
      Then the competition has 3 games

  Rule: In a block, two players play one match of the block's best-of, where it is more than 1

    Scenario: A game between two other players of the block is added
      Given the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 3 is added
      Then the competition has 2 games

    Scenario: A second game of a match the best of 3 is added
      Given the competition is a block, each match the best of 3
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A game of a match the best of 3 already won 2 to 0 is refused
      Given the competition is a block, each match the best of 3
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A game of a match the best of 2 shared 1 each is refused
      Given the competition is a block, each match the best of 2
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 5 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match whose deciding game is archived is not decided
      Given the competition is a block, each match the best of 3
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was archived
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 3 games

    Scenario: A game of a match the best of 3 with two drawn games is added
      Given drawn games are allowed
      And the competition is a block, each match the best of 3
      And the game of "Sam Someone" beating "Alex Another" 13 to 13 was added to it
      And the game of "Sam Someone" beating "Alex Another" 13 to 13 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 3 games

    Scenario: A game of a match the best of 3 with a win and a drawn game is added
      Given drawn games are allowed
      And the competition is a block, each match the best of 3
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 13 to 13 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 3 games

    Scenario: A game of a match the best of 5 won 2 to 0 with two drawn games is refused
      Given drawn games are allowed
      And the competition is a block, each match the best of 5
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Sam Someone" beating "Alex Another" 13 to 13 was added to it
      And the game of "Alex Another" beating "Sam Someone" 13 to 13 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

  Rule: In a block played in rounds, two players play one match of the block's best-of in each

    A block says how many rounds it is played in (`Rounds.feature`), and two
    players play as many matches as there are rounds. Their games, in the
    order they were added, are cut into matches: a match is the games from
    the one that follows a decided match to the one that decides it, a
    match being decided as above. A game that begins another match is added
    while they have played fewer matches than there are rounds, and refused
    as decided once they have played them all.

    Scenario: A game that begins a second match is added
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 20 is added
      Then the competition has 3 games

    Scenario: A game that continues a second match is added
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 5 is added
      Then the competition has 4 games

    Scenario: A game after every match is decided is refused
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 3 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match won 2 to 1 is followed by another
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 10 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 5 is added
      Then the competition has 4 games

    Scenario: A game of a third match is added where there are three rounds
      Given the competition is a block, each match the best of 3, played in 3 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 3 is added
      Then the competition has 5 games

    Scenario: A game after three decided matches is refused
      Given the competition is a block, each match the best of 3, played in 3 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 3 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 4 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Sam Someone" 26 to 1 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match whose deciding game is archived is not decided
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was archived
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 3 is added
      Then the competition has 5 games

    Scenario: Two other players have their own matches in each round
      Given the competition is a block, each match the best of 3, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Alex Another" 26 to 10 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 5 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 3 is added
      Then the competition has 5 games

    Scenario: Rounds are not a limit where matches are the best of 1
      Given the competition is a block, each match the best of 1, played in 2 rounds
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 was added to it
      And the game of "Alex Another" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 5 is added
      Then the competition has 3 games

  Rule: The winner made more points than the loser

    A game's winner made more points than its loser, marked or not, and where drawn games are
    allowed, since a game on equal points is not won by either (`Game.feature`).

    Scenario: A winner's score fewer than the loser's is refused
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 17 to 26 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

    Scenario: A winner's score fewer than the loser's is refused though it is marked
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 5w to 6 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

    Scenario: A winner's score fewer than the loser's is refused where drawn games are allowed
      Given drawn games are allowed
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 17 to 26 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

    Scenario: A game on equal points with no mark is refused where drawn games are not allowed
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 6 to 6 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

  Rule: A player does not play themselves

    Scenario: The same player as winner and loser is refused as a game refuses it
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Sam Someone" 26 to 17 is added
      Then it is refused for breaking "Game.SamePlayer"
