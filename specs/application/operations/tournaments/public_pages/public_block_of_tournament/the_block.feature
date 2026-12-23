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
