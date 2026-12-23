@postgres
Feature: A block of a tournament, for anybody to read

  A block's pages show its results three ways: as a grid (`block.feature`),
  as a summary (`block_summary.feature`) and in order of play
  (`order_of_play.feature`). The application answers all three: the
  block, found by its slug, with its name; every player entered in it, in the
  block's order, which is the order its managers gave them; the same players
  ranked; how many games each match between two of them is the best of; every
  game of the block in use; and, for each player, the matches they have won
  and lost, the games they have won, their net games and their net hoops.

  Each player is answered with their name, what they represent and the flag
  they fly, as the tournament's other pages show a player, where their own
  page is found, and whether they have withdrawn. A withdrawn player is still
  answered, with the games they played, which are answered as withdrawn and
  count for nothing, as the rule below says. A player removed from the block
  is not.

  Each game is answered with its winner, the winner's score, its loser, the
  loser's score, whether it was drawn and when it was added, which a
  correction does not move, the scores as they were typed, in the order the
  games were added. An archived game is not answered, and counts for nothing,
  as everywhere games are counted. A withdrawn game was
  played, so it is answered, and said to be withdrawn, but it counts for
  nothing too (`withdraw_game.feature`).

  In a block whose matches are the best of 1, which is played in rounds, two
  players can meet more than once (`add_game.feature`), and each game is a
  match of its own: a player has won as many matches as games, against
  whoever they were. So can two players of a block played in more than one
  round, each round a match of the block's best-of: their games, in the
  order they were added, are cut into matches as the competition cuts them
  (`add_game.feature`), and each match is won as a match is, by whoever won
  more than half its games.

  A player has won a match when they have won more than half the games it is
  the best of, so two of a best of 3, and two of a best of 2. A match not yet
  decided, or shared one each in a best of 2, is won by neither. A player
  has lost a match when their opponent has won it. A player's
  games are the games they have won, and a drawn game is won by neither.
  Their net games are the games they have won less the games they have lost.
  Their net hoops are the points they have scored less the points scored
  against them, the points being the number a score starts with, so that
  "26tp" is 26.

  Whatever a player brings into the block from play not scored in it
  (`change_carry_forward.feature`) is counted with what was: their match wins
  with the matches they have won, their match losses with the matches they
  have lost, their game wins with their games and their net games, their
  game losses against their net games, and their hoops for less their hoops
  against with their net hoops, except in a block played as Advantage, where
  their net SF% is counted with their net hoops in place of the hoops, which
  count for nothing (rule below). Net SF% carried forward counts for nothing in
  a block not played as Advantage, whose net hoops are hoops. A withdrawn
  player's carry forward counts for
  nothing, as the games they played do (`withdraw_player.feature`): they have
  left the block, and what they brought into it goes with them.

  Each player is answered with what they carry forward as well, each of the
  seven counts as it was given, since the grid shows it beside the totals
  (`block.feature`). A count never given is answered as nothing, and not as 0,
  since the grid shows the one and not the other. A withdrawn player's is
  answered as it was given too, though it counts for nothing, since the grid
  shows it struck through as their games are.

  The players are ranked and placed as the block's tie break says
  (`placings_of_block.feature`): by the share of their decided matches they
  have won, highest first, and those level on that told apart by the tie break
  the block is answered with (`tie_break.feature`). Players who cannot be told
  apart share a place, and where they are in the ranking is the block's order.
  Each player is answered with their place and whether others share it, and
  the block with whether any players are level on matches won, which is when
  a page says how they are told apart. A withdrawn player is ranked after
  everybody who has not withdrawn, whatever they played, since their games
  count for nothing, and has no place.

  The page is a section of the tournament's, so the tournament is answered
  with it as its players are (`public_players_of_tournament.feature`): its name,
  where it is found now, and its competitions in use with where each is
  found, for the page's section bar.

  Only a block is answered here. A knockout, a Swiss and a test are shown
  otherwise, and asking for one is refused as
  `PublicBlockOfTournament.NotABlock`. A slug no competition of the tournament
  has, or an archived competition's, is refused as
  `PublicBlockOfTournament.NoSuchCompetition`. An address no tournament of the
  website has been found at, or an archived tournament's, is refused as
  `PublicBlockOfTournament.NoSuchTournament`. An address the tournament has
  moved on from still finds it, and it is answered with where it is found now.

  A block is for anybody to read, so nobody need be signed in to ask, and
  every scenario here asks with nobody signed in.

  Where a scenario says nothing else, its block allows drawn results, so
  that a game on equal points is drawn, and is the best of 3, so that two
  players can meet more than once. What is said of a block is said of
  that block alone, so a scenario that adds another says what it is the best
  of where that matters.

  The tournament's subtitle is answered with it, in Markdown as it is kept
  (`tournament_subtitle.feature`), since every page of a tournament shows it
  beneath its name in the header (`layout.feature`). A tournament with no
  subtitle is answered with none.

  So are its manager's notes, each by its id with when it last changed
  (`public_manager_notes_of_tournament.feature`), since every page of a
  tournament marks its Notes section while a reader has a note there they
  have not read as it is now (`notes.feature`).

  So are its commentaries, each by its id with when it last changed
  (`read_models/commentaries_by_tournament.feature`), since every page of a tournament
  marks its Commentary section the same way (`commentaries.feature`).

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And the block is to be the best of 3
    And the competition is to allow drawn results
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: The block is answered by its slug

    Scenario: The block's name is answered
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is called "Block A"

    Scenario: What the block's matches are the best of is answered
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is the best of 3

    Scenario: The tournament is answered with the block
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is found at "2026/gc/spring-open"

  Rule: The block is answered with the most hoops a game in it is played to

    Its page says so where it is not the usual for the sport (`block.feature`),
    so the block is answered with the most it has and the sport's usual is the
    tournament's to say. A block with no most is answered with none.

    Scenario: A block added without saying is answered with the usual
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered has a maximum of 26 hoops

    Scenario: A block added with a most is answered with it
      Given the competition is to be played to a most of 14 hoops
      And "organiser@example.com" has added the block "Short Block"
      When the block "short-block" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered has a maximum of 14 hoops

    Scenario: A block added with no most is answered with none
      Given the competition is to be played to no most hoops
      And "organiser@example.com" has added the block "Open Block"
      When the block "open-block" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered has no maximum number of hoops

  Rule: Every player entered in the block is answered, in the block's order

    Scenario: The players are answered in the block's order
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block answered is "Sam Someone"
      And the second player of the block answered is "Alex Another"
      And the third player of the block answered is "Chris Third"

    Scenario: A player moved in the block is answered where they were moved to
      Given "Chris Third" has been moved up in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the second player of the block answered is "Chris Third"
      And the third player of the block answered is "Alex Another"

    Scenario: A player of the tournament not entered in the block is not answered
      Given "organiser@example.com" has added the player "Pat Player"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then 3 players of the block are answered

    Scenario: A player removed from the block is not answered
      Given "Chris Third" has been removed from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then 2 players of the block are answered

    Scenario: A withdrawn player is answered
      Given "Chris Third" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the third player of the block answered is "Chris Third"

    Scenario: A withdrawn player is answered as withdrawn
      Given "Chris Third" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Chris Third" is answered as withdrawn

    Scenario: A player who has not withdrawn is not answered as withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is not answered as withdrawn

    Scenario: A player is answered with where their page is found
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered as found at "2026/ac/spring-open/players/alex-another"

  Rule: Every game of the block in use is answered, in the order they were added

    Scenario: A game is answered with its winner
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was won by "Sam Someone"

    Scenario: A game is answered with its loser
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was lost by "Alex Another"

    Scenario: A game's scores are answered as they were typed
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered has the winner's score "26tp"
      And the first game of the block answered has the loser's score "17"

    Scenario: A game is answered with when it was added
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was added at "2026-10-03T10:00:00Z"

    Scenario: A corrected game is answered with when it was added, not when it was corrected
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 20
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was added at "2026-10-03T10:00:00Z"

    Scenario: A drawn game is answered as drawn
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was drawn

    Scenario: The games are answered in the order they were added
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was won by "Sam Someone"
      And the second game of the block answered was won by "Chris Third"

    Scenario: An archived game is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the block are answered

    Scenario: A game of another competition is not answered
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the block are answered

  Rule: A withdrawn game is answered as withdrawn, and counts for nothing

    Scenario: A withdrawn game is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was withdrawn

    Scenario: A game not withdrawn is answered as not withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was not withdrawn

    Scenario: A withdrawn game is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: A match won with a withdrawn game is not won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A withdrawn game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of 0

    Scenario: A withdrawn game ranks nobody higher
      Given "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And the score of "Alex Another" beating "Sam Someone" has been withdrawn
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"

  Rule: A withdrawn player's games count for nothing, for them and for whoever they played

    A player who withdraws partway through a block has played some of the
    others and not the rest, so counting the games they did play would rank
    the players they met above the players they did not for a reason that has
    nothing to do with how anybody played. So every game of theirs comes out
    of the reckoning on both sides, as a withdrawn game does, and comes back
    into it if their withdrawal is reversed. The games are still answered,
    since they were played, and answered as withdrawn, so that the pages
    strike them through as they strike a withdrawn game. Where the games a
    player has played are to stand, as the first round's do in the Australian
    President's Eights, the player is not withdrawn: the games not to count
    are withdrawn one at a time instead.

    Scenario: A withdrawn player's game is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: A game against a withdrawn player is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: A match won against a withdrawn player is not won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A match lost to a withdrawn player is not lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 matches lost

    Scenario: A withdrawn player's game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of 0

    Scenario: A withdrawn player's game ranks nobody higher
      Given "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"

    Scenario: A withdrawn player's game is still answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was won by "Sam Someone"

    Scenario: A withdrawn player's game is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was withdrawn

    Scenario: A game against a withdrawn player is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the block answered was withdrawn

    Scenario: A game of a player whose withdrawal was reversed counts again
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 game won

  Rule: A player's matches are the matches they have won

    Scenario: Two games won of a best of 3 is a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match won two games to one is a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match lost is not a match won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 matches won

    Scenario: A match not yet decided is won by neither player
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A match shared one each in a best of 2 is won by neither player
      Given the block is to be the best of 2
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A single game won in a best of 1 is a match won
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: Two players meeting in two rounds of a best of 1 play two matches
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: A match lost in each of two rounds of a best of 1 is two matches lost
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 2 matches lost

    Scenario: A match won with an archived game is not won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

  Rule: A player's matches lost are the matches their opponents have won

    Scenario: A match lost is a match lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 1 match lost

    Scenario: A match won is not a match lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches lost

    Scenario: A match not yet decided is lost by neither player
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 matches lost

  Rule: Two players of a block played in rounds play a match in each

    Scenario: The rounds the block is played in are answered
      Given the block is to be played in 2 rounds
      And "organiser@example.com" has added the block "Block B"
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is played in 2 rounds

    Scenario: A block played once is answered as played in one round
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is played in 1 round

    Scenario: A match won in each round is two matches won
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: A match lost in one round and won in the other is a match each
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 7 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won
      And the player of the block "Sam Someone" is answered with 1 match lost

    Scenario: The games a player won in matches they lost win them no match
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 9 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 11 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: A match of the second round not yet decided is won by neither player
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 5 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 match won

    Scenario: A match won two games to one in the second round is a match won
      Given the block is to be played in 2 rounds
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 5 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 7 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 9 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

  Rule: A player's games are the games they have won

    Scenario: A game won is a game
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 1 game won

    Scenario: A game lost is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with 0 games won

    Scenario: Each game won against the same opponent is counted
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 games won

    Scenario: A drawn game is won by neither player
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: An archived game is not a game won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

  Rule: A player's net games are the games they have won less the games they have lost

    Scenario: A game won adds one
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 1

    Scenario: A game lost takes one away
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net games of -1

    Scenario: Every game a player played is counted in net games
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 1

    Scenario: A drawn game counts for nothing in net games
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 0

    Scenario: A drawn game takes nothing from either player's net games
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net games of 0

  Rule: A player's net hoops are the points they scored less the points scored against them

    Scenario: A game won adds its margin
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

    Scenario: A game lost takes its margin away
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of -9

    Scenario: Every game a player played is counted
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 3

    Scenario: A score's points are the number it starts with
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

    Scenario: A player with no games has net hoops of 0
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0

    Scenario: An archived game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0

  Rule: What a player carries forward is counted with what they played

    Scenario: Match wins carried forward are matches won
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches won

    Scenario: Game wins carried forward are games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 3 games won

    Scenario: Game wins carried forward add to net games
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 3

    Scenario: Game losses carried forward take away from net games
      Given "Sam Someone" has been given a carry forward of game losses of 3
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of -2

    Scenario: Match losses carried forward are matches lost
      Given "Sam Someone" has been given a carry forward of match losses of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 matches lost

    Scenario: Hoops for carried forward add to net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 49

    Scenario: Hoops against carried forward take away from net hoops
      Given "Sam Someone" has been given a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of -21

    Scenario: Net SF% carried forward counts for nothing in a block not played as Advantage
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 9

  Rule: What a withdrawn player carries forward counts for nothing

    Scenario: Match wins carried forward by a withdrawn player are not matches won
      Given "Sam Someone" has been given a carry forward of match wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches won

    Scenario: Match losses carried forward by a withdrawn player are not matches lost
      Given "Sam Someone" has been given a carry forward of match losses of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 matches lost

    Scenario: Game wins carried forward by a withdrawn player are not games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 0 games won

    Scenario: Game losses carried forward by a withdrawn player are not in net games
      Given "Sam Someone" has been given a carry forward of game losses of 3
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net games of 0

    Scenario: Hoops carried forward by a withdrawn player are not in net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 0

    Scenario: What is carried forward counts again once the withdrawal is reversed
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered with 2 games won

  Rule: Each player is answered with what they carry forward, as it was given

    Scenario: A player is answered with the match wins they carry forward
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 2 match wins

    Scenario: A count carried as 0 is answered as 0
      Given "Sam Someone" has been given a carry forward of match wins of 0
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 0 match wins

    Scenario: A count not carried is answered as nothing
      Given "Sam Someone" has been given a carry forward of match wins of 2
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward no game wins

    Scenario: A player who carries nothing forward is answered as carrying nothing
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward no match wins

    Scenario: A withdrawn player is answered with what they carry forward
      Given "Sam Someone" has been given a carry forward of match wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 2 match wins

  Rule: The players are ranked by the share of their matches they have won, then by net hoops where the block goes by net games then net hoops then who beat who

    Scenario: A player with a greater share of their matches won is ranked higher
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Alex Another"

    Scenario: A share is ranked rather than a count
      Given the block is to be the best of 1
      And "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Player" is entered in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Pat Player" 26 to 17 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Chris Third"

    Scenario: A withdrawn player is ranked after everybody who has not withdrawn
      Given "Sam Someone" has beaten "Chris Third" 26 to 10 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 10 in the competition
      And "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the second player of the block ranked is "Chris Third"
      And the third player of the block ranked is "Alex Another"

    Scenario: Players with the same share are ranked by their net hoops
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Players alike in both are ranked in the block's order
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Alex Another"
      And the third player of the block ranked is "Chris Third"

    Scenario: A player who has decided no match is ranked below one who has won a match
      Given "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Alex Another"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Matches carried forward count towards the share
      Given "Chris Third" has been given a carry forward of match wins of 1
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Chris Third"

  Rule: The players are placed as the block's tie break places them

    Scenario: A block is answered with the tie break it goes by
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the block "Block B"
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with the tie break "who-beat-who"

    Scenario: A block that was told no tie break is answered with net games then net hoops then who beat who
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with the tie break "net-games-net-hoops-who-beat-who"

    Scenario: A player with the greatest share of their matches won is placed first
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with the place 1
      And the player of the block "Alex Another" is answered with a place that is not shared

    Scenario: Players who cannot be told apart share a place
      Given the block is to go by the tie break "other"
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with the place 1
      And the player of the block "Sam Someone" is answered with the place 2
      And the player of the block "Chris Third" is answered with the place 2
      And the player of the block "Chris Third" is answered with a place that is shared

    Scenario: A block going by who beat who does not tell players apart by their net hoops
      Given "organiser@example.com" has added the player "Pat Player"
      And the block is to go by the tie break "who-beat-who"
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Player" is entered in the competition
      And "Sam Someone" has beaten "Pat Player" 26 to 25 in the competition
      And "Sam Someone" has beaten "Pat Player" 26 to 25 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the block "block-b" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Alex Another"
      And the player of the block "Alex Another" is answered with the place 1

    Scenario: A player who has withdrawn is answered with no place
      Given "Alex Another" has withdrawn from the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the block "Alex Another" is answered with no place

    Scenario: Players level on matches won are answered as level
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with players level on matches won

    Scenario: Nobody is answered as level, or placed, before anything is played
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with no players level on matches won
      And the player of the block "Sam Someone" is answered with no place

    Scenario: A block is answered with what tells its players apart
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the first thing that tells the block's players apart is answered as "net games"
      And the second thing that tells the block's players apart is answered as "net hoops"
      And the third thing that tells the block's players apart is answered as "who beat who"

    Scenario: Players with different shares are answered as not level
      Given "Sam Someone" has beaten "Chris Third" 26 to 17 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block is answered with no players level on matches won

  Rule: Only a block of a tournament a reader is sent to is answered

    Scenario: A slug no competition has is refused
      When the block "block-z" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NoSuchCompetition"

    Scenario: An archived block is refused
      Given the competition is archived
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NoSuchCompetition"

    Scenario: A knockout is refused
      Given "organiser@example.com" has added the knockout "Knockout"
      When the block "knockout" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NotABlock"

    Scenario: A Swiss is refused
      Given "organiser@example.com" has added the Swiss "Swiss"
      When the block "swiss" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NotABlock"

    Scenario: A test is refused
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the test
      When the block "aus-v-eng" of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicBlockOfTournament.NotABlock"

    Scenario: An address no tournament has been found at is refused
      When the block "block-a" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicBlockOfTournament.NoSuchTournament"

  Rule: A block played as Advantage Golf Croquet is answered as such, its players totalled in percentage points

    A game in an Advantage block is kept as the scoring fractions its sides
    made (`add_game.feature`), so its points are percentages, and a player's net
    hoops are the percentage points they have made less those made against
    them: their net SF%, which is what Croquet England asks a block of this
    kind to be ordered by, since net hoops would always favour the player with
    the larger target. It is the same sum, so the players are ranked by it as
    they are by net hoops, and nothing in how a block is placed changes.

    So the block is answered with whether it is Advantage, for a page to head
    the sum as the sum it is (`block.feature`).

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the block is to be the best of 1
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And the competition looked at is "Block G"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition

    Scenario: A block played as Advantage is answered as such
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the block answered is played as Advantage

    Scenario: A block not played as Advantage is answered as not
      When the block "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then the block answered is not played as Advantage

    Scenario: The winner's net hoops are the percentage points they made less those made against them
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    Scenario: The loser's net hoops are the same less
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Alex Another" is answered with net hoops of -20

    # Sam made 9 more hoops than were made against them, and Chris only 3 more,
    # but Sam's were against a target of 13 and 20, and Chris's against 3 and 3,
    # so Chris made the greater share of the points and is ranked above.
    Scenario: Players level on matches won are ranked by net SF% and not by hoops
      Given the competition looked at is "Block G"
      And "Sam Someone" has beaten "Alex Another" 12 of 13 to 3 of 20 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

  Rule: Net SF% carried forward into an Advantage block counts, and hoops carried forward count for nothing

    An Advantage block's players are totalled in percentage points, so what
    they bring into it is their net SF% (`carry_forward.feature`), which is
    added to the net SF% of the games they play in it, and so counts in how
    they are ranked, as hoops carried forward do in any other block.

    Hoops carried forward cannot be added to percentage points: how many
    points a hoop is worth turns on a target the carry forward does not say.
    Adding them as they are would put a player ahead by hoops in a block
    ranked so that hoops do not decide it. So hoops carried forward are left
    out of a player's net SF% and so out of how they are ranked. What else a
    player carries forward counts as it does in any block. Everything carried
    forward is still answered as it was given, since it is kept, and the
    block would count the hoops again, and not the net SF%, were it no longer
    Advantage.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the block is to be the best of 1
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And the competition looked at is "Block G"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition

    Scenario: Net SF% carried forward adds to net SF%
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 50

    Scenario: Net SF% carried forward below 0 takes away from net SF%
      Given "Sam Someone" has been given a carry forward of net SF% of -30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of -10

    # Sam made 20 percentage points more than were made against them and Chris
    # 100, but Sam brings 100 more, so Sam is ranked above.
    Scenario: Net SF% carried forward ranks a player
      Given "Sam Someone" has been given a carry forward of net SF% of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Sam Someone"
      And the second player of the block ranked is "Chris Third"

    Scenario: Net SF% carried forward is answered as it was given
      Given "Sam Someone" has been given a carry forward of net SF% of -30
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward -30 net SF%

    Scenario: Hoops for carried forward do not add to net SF%
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    Scenario: Hoops against carried forward do not take away from net SF%
      Given "Sam Someone" has been given a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with net hoops of 20

    # Sam made 20 percentage points more than were made against them and Chris
    # 100, so Chris is ranked above, whatever hoops Sam carries forward.
    Scenario: Hoops carried forward do not rank a player
      Given "Sam Someone" has been given a carry forward of hoops for of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the block ranked is "Chris Third"
      And the second player of the block ranked is "Sam Someone"

    Scenario: Game wins carried forward still count in an Advantage block
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered with 3 games won

    Scenario: Hoops carried forward into an Advantage block are answered as they were given
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      When the block "block-g" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the block "Sam Someone" is answered as carrying forward 40 hoops for
