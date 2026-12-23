@postgres
Feature: A Swiss of a tournament, for anybody to read

  A Swiss's pages show it three ways, as a block's and a knockout's do: as a
  grid of its players ranked, each with their results (`swiss.feature`), as a
  summary (`swiss_summary.feature`) and in order of play
  (`order_of_play.feature`). The application answers all three: the Swiss,
  found by its slug, with its name; every player entered in it, in the
  Swiss's order, withdrawn ones among them, with the games they played, which
  count for nothing; the same players ranked; and every
  game of the Swiss in use, in the order they were added, each with when it
  was added.

  Each player is answered as the tournament's other pages show one: their
  name, what they represent, the flag they fly, where their own page is
  found, and whether they have withdrawn. With them are the games they have
  played, the games they have won, their net hoops, and their results: each
  game they played, in the order the games were added, with their opponent,
  by name and where their page is found, whether they won it, lost it or drew
  it, and by how many points, their own less their opponent's, the points
  being the number a score starts with, so that "7tp" is 7, and what follows
  the points of each score, the winner's first, as "tp", for the page to show
  the peels. A drawn game is played but won by neither.

  Whatever a player brings into the Swiss from play not scored in it
  (`change_carry_forward.feature`) is counted with what was: their game wins
  and game losses with the games they have played, their game wins with the
  games they have won, and their hoops for less their hoops against with
  their net hoops, except in a Swiss played as Advantage, where their net SF%
  is counted with their net hoops in place of the hoops, which count for
  nothing (rule below). Net SF% carried forward counts for nothing in a Swiss
  not played as Advantage, whose net hoops are hoops. A withdrawn player's
  carry forward counts for nothing, as
  the games they played do (`withdraw_player.feature`): they have left the
  Swiss, and what they brought into it goes with them.

  The players are ranked by the share of the games they have played that they
  have won, highest first, then by their net hoops, most first, and where
  both are the same, in the Swiss's order. A player who has played no game
  has no share, and is ranked after every player who has, since nothing yet
  says where they stand. A withdrawn player is ranked after everybody who has
  not withdrawn, whatever they played, since they have left the Swiss.

  The pages are a section of the tournament's, so the tournament is answered
  with it as with a block (`public_pages/public_block_of_tournament/`): its name,
  where it is found now, and its competitions in use with where each is
  found.

  Only a Swiss is answered here. A block, a knockout or a test is answered
  as one, and asking for one here is refused as
  `PublicSwissOfTournament.NotASwiss`.
  A slug no competition of the tournament has, or an archived competition's,
  is refused as `PublicSwissOfTournament.NoSuchCompetition`, and an address no
  tournament of the website has been found at, or an archived tournament's,
  as `PublicSwissOfTournament.NoSuchTournament`. An address the tournament has
  moved on from still finds it, and it is answered with where it is found
  now.

  A Swiss is for anybody to read, so nobody need be signed in to ask, and
  every scenario here asks with nobody signed in.

  Where a scenario says nothing else, its Swiss "Zed" allows drawn results and
  has "Sam Someone", "Alex Another" and "Chris Third" entered
  in it, in that order.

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
    And the competition is to allow drawn results
    And "organiser@example.com" has added the Swiss "Zed"
    And the competition looked at is "Zed"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: The Swiss is answered by its slug

    Scenario: The Swiss's name is answered
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered is called "Zed"

    Scenario: The tournament is answered with the Swiss
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is found at "2026/gc/spring-open"

  Rule: The Swiss is answered with the most hoops a game in it is played to

    Its page says so where it is not the usual for the sport
    (`swiss.feature`), so the Swiss is answered with the most it has and the
    sport's usual is the tournament's to say. A Swiss with no most is
    answered with none.

    Scenario: A Swiss added without saying is answered with the usual
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered has a maximum of 26 hoops

    Scenario: A Swiss added with a most is answered with it
      Given the competition is to be played to a most of 14 hoops
      And "organiser@example.com" has added the Swiss "Short Swiss"
      When the Swiss "short-swiss" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered has a maximum of 14 hoops

    Scenario: A Swiss added with no most is answered with none
      Given the competition is to be played to no most hoops
      And "organiser@example.com" has added the Swiss "Open Swiss"
      When the Swiss "open-swiss" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered has no maximum number of hoops

    Scenario: The sport's usual is answered with the Swiss
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered has the usual of 26 hoops

  Rule: Every player entered in the Swiss is answered, in the Swiss's order

    Scenario: The players are answered in the Swiss's order
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the Swiss answered is "Sam Someone"
      And the second player of the Swiss answered is "Alex Another"
      And the third player of the Swiss answered is "Chris Third"

    Scenario: A player is answered with where their page is found
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Alex Another" is answered as found at "2026/ac/spring-open/players/alex-another"

    Scenario: A withdrawn player is answered as withdrawn
      Given "Chris Third" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Chris Third" is answered as withdrawn

    Scenario: A player who has not withdrawn is not answered as withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is not answered as withdrawn

  Rule: A player is answered with the games they have played and won, and their net hoops

    Scenario: A game played counts for both players
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Alex Another" is answered with 1 game played

    Scenario: A game won is a game won
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 1 game won

    Scenario: A game lost is not a game won
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Alex Another" is answered with 0 games won

    Scenario: A drawn game is played but won by neither
      Given "Sam Someone" has beaten "Alex Another" 6 to 6 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games won

    Scenario: Net hoops are the points scored less the points scored against
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Chris Third" has beaten "Sam Someone" 7 to 6 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 2

    Scenario: An archived game counts for nothing
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games played

  Rule: A withdrawn game is among a player's results, and counts for nothing

    A withdrawn game was played, so it is among the results of each of its
    players, and among the games, said to be withdrawn, but it counts for
    nothing (`withdraw_game.feature`).

    Scenario: A withdrawn game is a result withdrawn
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was withdrawn

    Scenario: A game not withdrawn is a result not withdrawn
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was not withdrawn

    Scenario: A withdrawn game is not a game played
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Alex Another" is answered with 0 games played

    Scenario: A withdrawn game is not a game won
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games won

    Scenario: A withdrawn game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 0

    Scenario: A withdrawn game is answered among the games as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the Swiss answered was withdrawn

  Rule: A withdrawn player's games count for nothing, for them and for whoever they played

    A player who withdraws partway through a Swiss has played some of the
    others and not the rest, so counting the games they did play would rank
    the players they met above the players they did not for a reason that has
    nothing to do with how anybody played. So every game of theirs comes out
    of the reckoning on both sides, as a withdrawn game does, and comes back
    into it if their withdrawal is reversed. The games are still among the
    results and among the games, since they were played, and said to be
    withdrawn, so that the pages strike them through as they strike a
    withdrawn game. Where the games a player has played are to stand, the
    player is not withdrawn: the games not to count are withdrawn one at a
    time instead.

    Scenario: A withdrawn player's game is not a game played
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games played

    Scenario: A game against a withdrawn player is not a game played
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Alex Another" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games played

    Scenario: A game against a withdrawn player is not a game won
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Alex Another" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games won

    Scenario: A withdrawn player's game counts for nothing in net hoops
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Alex Another" is answered with net hoops of 0

    Scenario: A withdrawn player's game is still a result
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Alex Another" was against "Sam Someone"

    Scenario: A withdrawn player's game is a result withdrawn
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Alex Another" was withdrawn

    Scenario: A withdrawn player's game is answered among the games as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Alex Another" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the Swiss answered was withdrawn

    Scenario: A game of a player whose withdrawal was reversed counts again
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Sam Someone" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 1 game won

  Rule: A player is answered with their results, in the order the games were added

    Scenario: A result names the opponent
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was against "Alex Another"

    Scenario: A result says where the opponent's page is found
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was against a player found at "2026/ac/spring-open/players/alex-another"

    Scenario: A game won is a result won by its margin
      Given "Sam Someone" has beaten "Alex Another" 7tp to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was won
      And the first result of the player of the Swiss "Sam Someone" had a margin of 3

    Scenario: A game lost is a result lost by its margin
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Alex Another" was lost
      And the first result of the player of the Swiss "Alex Another" had a margin of -3

    Scenario: A drawn game is a result drawn
      Given "Sam Someone" has beaten "Alex Another" 6 to 6 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was drawn
      And the first result of the player of the Swiss "Sam Someone" had a margin of 0

    Scenario: A result is answered with the peeling its scores were written with
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Alex Another" was peeled "tp"

    Scenario: The results are in the order the games were added
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Chris Third" has beaten "Sam Someone" 7 to 6 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first result of the player of the Swiss "Sam Someone" was against "Alex Another"
      And the second result of the player of the Swiss "Sam Someone" was against "Chris Third"

    Scenario: A player who has played nothing has no results
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 results

    Scenario: An archived game is not among a player's results
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 results

  Rule: What a player carries forward is counted with what they played

    Scenario: Game wins carried forward are games played
      Given "Sam Someone" has been given a carry forward of game wins of 2
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 2 games played

    Scenario: Game losses carried forward are games played
      Given "Sam Someone" has been given a carry forward of game losses of 3
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 3 games played

    Scenario: Game wins carried forward are games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 2 games won

    Scenario: Hoops carried forward count in net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 10
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 10

    Scenario: Net SF% carried forward counts for nothing in a Swiss not played as Advantage
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 0

  Rule: What a withdrawn player carries forward counts for nothing

    Scenario: Game wins carried forward by a withdrawn player are not games played
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games played

    Scenario: Game losses carried forward by a withdrawn player are not games played
      Given "Sam Someone" has been given a carry forward of game losses of 3
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games played

    Scenario: Game wins carried forward by a withdrawn player are not games won
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 0 games won

    Scenario: Hoops carried forward by a withdrawn player are not in net hoops
      Given "Sam Someone" has been given a carry forward of hoops for of 10
      And "Sam Someone" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 0

    Scenario: What is carried forward counts again once the withdrawal is reversed
      Given "Sam Someone" has been given a carry forward of game wins of 2
      And "Sam Someone" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 2 games won

  Rule: The players are ranked by the share of their games they have won, then by their net hoops

    Scenario: A player with a greater share of their games won is ranked higher
      Given "Alex Another" has beaten "Sam Someone" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the Swiss ranked is "Alex Another"

    Scenario: A share is ranked rather than a count
      Given "Sam Someone" has beaten "Chris Third" 7 to 4 in the competition
      And "Alex Another" has beaten "Chris Third" 7 to 4 in the competition
      And "Alex Another" has beaten "Chris Third" 7 to 4 in the competition
      And "Alex Another" has beaten "Chris Third" 7 to 4 in the competition
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Chris Third" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the Swiss ranked is "Sam Someone"
      And the second player of the Swiss ranked is "Alex Another"

    Scenario: A withdrawn player is ranked after a player who has played no game
      Given "Alex Another" has withdrawn from the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the second player of the Swiss ranked is "Chris Third"
      And the third player of the Swiss ranked is "Alex Another"

    Scenario: Players with the same share are ranked by their net hoops
      Given "Alex Another" has beaten "Sam Someone" 7 to 6 in the competition
      And "Chris Third" has beaten "Sam Someone" 7 to 2 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the Swiss ranked is "Chris Third"
      And the second player of the Swiss ranked is "Alex Another"

    Scenario: A player who has played no game is ranked after every player who has
      Given "Alex Another" has beaten "Sam Someone" 7 to 2 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the second player of the Swiss ranked is "Sam Someone"
      And the third player of the Swiss ranked is "Chris Third"

    Scenario: Players alike in everything are ranked in the Swiss's order
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first player of the Swiss ranked is "Sam Someone"
      And the second player of the Swiss ranked is "Alex Another"
      And the third player of the Swiss ranked is "Chris Third"

  Rule: Every game of the Swiss in use is answered, in the order they were added

    Scenario: The games are answered in the order they were added
      Given "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And "Chris Third" has beaten "Sam Someone" 7 to 6 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the Swiss answered was won by "Sam Someone"
      And the second game of the Swiss answered was won by "Chris Third"

    Scenario: A game is answered with when it was added
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the Swiss answered was added at "2026-10-03T10:00:00Z"

    Scenario: A corrected game is answered with when it was added, not when it was corrected
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 7 to 5
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the Swiss answered was added at "2026-10-03T10:00:00Z"

  Rule: Only a Swiss of a tournament a reader is sent to is answered

    Scenario: A slug no competition has is refused
      When the Swiss "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NoSuchCompetition"

    Scenario: An archived Swiss is refused
      Given the competition is archived
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NoSuchCompetition"

    Scenario: A block is refused
      Given "organiser@example.com" has added the block "Block A"
      When the Swiss "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NotASwiss"

    Scenario: A knockout is refused
      Given "organiser@example.com" has added the knockout "Finals"
      When the Swiss "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NotASwiss"

    Scenario: A test is refused
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the test
      When the Swiss "aus-v-eng" of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicSwissOfTournament.NotASwiss"

    Scenario: An address no tournament has been found at is refused
      When the Swiss "zed" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicSwissOfTournament.NoSuchTournament"

  Rule: The Swiss is answered with whether it is played as Advantage Golf Croquet

    Its page says so (`swiss.feature`), and shows each margin in percentage
    points. Its players are ranked as they always are, by the share of their
    games they have won and then by their net hoops, which in an Advantage
    Swiss are the percentage points they made less those made against them,
    as in a block (`public_pages/public_block_of_tournament/`).

    Scenario: A Swiss played as Advantage is answered as such
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the Swiss "Golf Swiss"
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the Swiss answered is played as Advantage

    Scenario: A Swiss not played as Advantage is answered as not
      When the Swiss "zed" of the tournament at "2026/ac/spring-open" is asked for
      Then the Swiss answered is not played as Advantage

  Rule: Net SF% carried forward into an Advantage Swiss counts, and hoops carried forward count for nothing

    An Advantage Swiss's net hoops are percentage points, as an Advantage
    block's are, so net SF% carried forward is added to them and hoops carried
    forward, which cannot be, count for nothing, as in a block
    (`public_pages/public_block_of_tournament/`), where the reason is given. What
    else a player carries forward counts as it does in any Swiss.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the Swiss "Golf Swiss"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And the competition looked at is "Golf Swiss"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition

    Scenario: Net SF% carried forward adds to net hoops in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of net SF% of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 50

    Scenario: Net SF% carried forward below 0 takes away from net hoops in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of net SF% of -30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of -10

    # Sam and Chris have each won the one game they played, Sam by 20
    # percentage points and Chris by 100, but Sam brings 100 more, so Sam is
    # ranked above.
    Scenario: Net SF% carried forward ranks a player in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of net SF% of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the Swiss ranked is "Sam Someone"
      And the second player of the Swiss ranked is "Chris Third"

    Scenario: Hoops for carried forward do not add to net hoops in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of hoops for of 40
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 20

    Scenario: Hoops against carried forward do not take away from net hoops in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of hoops against of 30
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the Swiss "Sam Someone" is answered with net hoops of 20

    # Sam and Chris have each won the one game they played, Sam by 20
    # percentage points and Chris by 100, so Chris is ranked above, whatever
    # hoops Sam carries forward.
    Scenario: Hoops carried forward do not rank a player in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of hoops for of 100
      And "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in the competition
      And "Chris Third" has beaten "Alex Another" 3 of 3 to 0 of 3 in the competition
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the first player of the Swiss ranked is "Chris Third"
      And the second player of the Swiss ranked is "Sam Someone"

    Scenario: Game wins carried forward still count in an Advantage Swiss
      Given "Sam Someone" has been given a carry forward of game wins of 2
      When the Swiss "golf-swiss" of the tournament at "2026/gc/spring-golf" is asked for
      Then the player of the Swiss "Sam Someone" is answered with 2 games won
