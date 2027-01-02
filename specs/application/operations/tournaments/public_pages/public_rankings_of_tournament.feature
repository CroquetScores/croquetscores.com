@postgres
Feature: A tournament's results, as the world rankings are sent them

  The world rankings are sent a tournament's results as a file, which the
  address "/2026/ac/spring-open/rankings" gives, in the shape each sport's
  rankings officers read. The application answers what goes into it: the
  tournament, with its name and the days it was played, and its competitions,
  each with its results in the order they happened.

  A result is what one line of the file says somebody beat somebody, and it
  is two things. A game of a block, a Swiss or a test is a result of its own,
  of one game, since those competitions were never reported by the match. A
  match of a knockout is a result of the games it was played in, in the order
  they were played, since a knockout's matches were. The file for Golf
  Croquet and American 6 Wicket takes each game of a result, and the one for
  Association Croquet takes each result, so both are answered the same here
  and each takes what it needs.

  Every game of a knockout in use is in the answer, in the match it was played
  in, whether or not the match is decided: a match with some of its games
  played is a result of those, won by whoever has won more of them, the first
  game's winner where they are level. A match a player has withdrawn from is
  won by the other, since the knockout decides it so, whoever has won more of
  its games. A knockout not yet finished has all of the games it has.

  A result is answered with its winner, its loser, and the score each had in
  each game as it was typed. The winner of a knockout's match is the player
  who won it, who may have lost a game of it, so a game is answered with the
  match's winner first whoever won the game. A player is answered by their
  world ranking name, which is what the rankings know them by and so what the
  file is to say, and is their name where none was given.

  Every game played is a result but an archived one, which is set aside and
  counts for nothing anywhere. A withdrawn game, and the games of a player
  who has withdrawn, are results, though they count for nothing in the
  tournament's own standings: the rankings have always been sent every game
  that was played, and it is the rankings officers who decide what a
  withdrawn game is worth, not this page. A match decided by a bye or a
  walkover was not played, has no game, and so is not a result.

  A block is answered with its winner too, which is the player the block
  places first where only one is placed first, and nobody where players
  cannot be told apart for first. It is worked out as the block's own page
  works out its places (`public_pages/public_block_of_tournament/`), so that the
  file and the page do not disagree about who won, and a withdrawn game or
  player counts for nothing in it though the game is still a result. A
  competition that does not place its players, a knockout, a Swiss or a test,
  is answered with no winner of its own, and the file guesses.

  A competition with no result is not answered, so that a file has no heading
  with nothing beneath it, and neither is one that is archived. The ones that
  are come in the tournament's order. Nobody is asked to sign in: the
  rankings file was always for anybody who knew the address, as the
  tournament's own pages are, and every scenario asks with nobody signed in.

  Only a competition that counts towards the world rankings is in the answer,
  since those are the only results the rankings are ever sent. Each says for
  itself whether it does: a drawn game is therefore never a result, as a
  competition allowing them does not count, and neither does one played under
  handicap, one of a sport with no world rankings, or one its manager has said
  is not to. Asked for the rankings of a tournament of a sport with none, or
  none of whose competitions in use counts, the application does not refuse:
  it answers the tournament, with no competitions however many games it has,
  and the reason there are none for the page that says why. The reason is the
  sport where the sport has none, and otherwise that none of its competitions
  counts. A tournament with no competition yet has none to leave out, so its
  rankings are available and empty.

  Each game is put on a day, which is the day it was added, by the clock where
  the tournament is played. That clock is the time zone of the region the
  tournament is played in, where its region has one of its own, and otherwise
  of its country; a country with several is given its most easterly, the
  earliest in the day, so that the United States with no state is New York's
  time and not Los Angeles's.

  An address no tournament of the website has been found at, or an archived
  tournament's, is refused as `PublicRankingsOfTournament.NoSuchTournament`.
  An address the tournament has moved on from still finds it, and it is
  answered with where it is found now.

  Where a scenario says nothing else, the tournament is for the sport "ac",
  is played in Victoria, Australia, starts on 3 October 2026 and finishes on
  5 October 2026, and its block "Block A" counts towards the world rankings
  and is the best of 1 with "Sam Someone", "Alex Another" and "Chris Third"
  entered in it. A game a scenario plays is played in the competition it
  looked at last.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-05T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And the block is to be the best of 1
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: The tournament is answered with its name and the days it was played

    Scenario: The tournament's name is answered
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the rankings answered are of the tournament called "Spring Open"

    Scenario: The day the tournament starts is answered
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the rankings answered starts on "2026-10-03"

    Scenario: The day the tournament finishes is answered
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the rankings answered finishes on "2026-10-05"

    Scenario: The sport is answered
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the rankings answered is for the sport "ac"

    Scenario: The country is answered by its name
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the rankings answered is played in "Australia"

    Scenario: A tournament played by players is answered as not played by teams
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the rankings answered is not played by teams

  Rule: A game of a block is a result of its own, in the order they were added

    Scenario: A game is a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered is "Block A"
      And the first competition of the rankings answered has 1 result

    Scenario: The result's winner is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Sam Someone"

    Scenario: The result's loser is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the loser of the first result is "Alex Another"

    Scenario: The winner's score is answered as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner's score in the first game of the first result is "26tp"

    Scenario: The loser's score is answered as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the loser's score in the first game of the first result is "17"

    Scenario: A game of a block is won by the result's winner
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first game of the first result is won by the result's winner

    Scenario: The results are in the order the games were added
      Given "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Alex Another"
      And the winner of the second result is "Sam Someone"

    Scenario: Where matches are the best of 3 each game is still a result of its own
      Given the block is to be the best of 3
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered has 2 results

  Rule: A block is answered with the player it places first

    Scenario: The player with the greatest share of their matches won is the winner
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the competition "Block A" is answered as "Sam Someone"

    Scenario: Players level on the share are told apart by the block's tie break
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the competition "Block A" is answered as "Chris Third"

    Scenario: The winner is answered by their world ranking name
      Given the player is to have the world ranking name "Patrick Fourth"
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" is entered in the competition
      And "Pat Fourth" has beaten "Sam Someone" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the competition "Block B" is answered as "Patrick Fourth"

    Scenario: Players the block's tie break cannot tell apart have no winner
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then nobody is answered as the winner of the competition "Block B"

    Scenario: Players who beat one another in a ring have no winner
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then nobody is answered as the winner of the competition "Block B"

    Scenario: A game of a player who has withdrawn counts for nothing towards the winner
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the competition "Block A" is answered as "Alex Another"

    Scenario: A game of a player who has withdrawn is still a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered has 1 result

    Scenario: A knockout is answered with no winner of its own
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no winner is answered for the competition "Finals"

  Rule: A game of a Swiss or of a test is a result of its own

    Scenario: A game of a Swiss is a result
      Given "organiser@example.com" has added the Swiss "Zed"
      And the competition looked at is "Zed"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered is "Zed"
      And the first competition of the rankings answered has 1 result

    Scenario: A Swiss is answered with no winner of its own
      Given "organiser@example.com" has added the Swiss "Zed"
      And the competition looked at is "Zed"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no winner is answered for the competition "Zed"

  Rule: A match of a knockout is a result of the games it was played in

    Background:
      Given its first round is to be the best of 3
      And its second round is to be the best of 1
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition

    Scenario: A match is a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered is "Finals"
      And the first competition of the rankings answered has 1 result

    Scenario: The result has the games the match was played in
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first result has 2 games

    Scenario: The match's winner is the result's winner
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Sam Someone"

    Scenario: The match's loser is the result's loser
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the loser of the first result is "Alex Another"

    Scenario: A game the match's winner lost is answered with the winner's score first
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner's score in the first game of the first result is "17"
      And the loser's score in the first game of the first result is "26"

    Scenario: A game the match's winner lost is answered as not won by them
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first game of the first result is not won by the result's winner

    Scenario: A game the match's winner won is answered as won by them
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the second game of the first result is won by the result's winner

    Scenario: A game the match's winner won is answered with their score first
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner's score in the second game of the first result is "26"
      And the loser's score in the second game of the first result is "3"

    Scenario: A match not yet decided is a result of the games played
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered has 1 result

    Scenario: A match not yet decided is won by whoever has won more of its games
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Alex Another"

    Scenario: A match not yet decided is won by whoever has won more, whoever won its first game
      Given its first round is to be the best of 5
      And the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Plate"
      And the competition looked at is "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 20 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Sam Someone"

    Scenario: A match not yet decided and level is won by the winner of its first game
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Sam Someone"

    Scenario: A match a player has withdrawn from is won by the other, whoever has won more
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Alex Another"

    Scenario: A match not yet played is not a result
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no competition is answered

    Scenario: A match decided by a bye is not a result
      Given "organiser@example.com" has added the knockout "Plate"
      And the competition looked at is "Plate"
      And "Sam Someone" is entered in the competition
      And a bye is entered in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no competition is answered

  Rule: A game of a test is answered as a block's is

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"

    Scenario: A game of a test is a result
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-tests" are asked for
      Then the first competition of the rankings answered is "AUS v ENG"
      And the first competition of the rankings answered has 1 result

    Scenario: A player of a test is answered by their world ranking name
      Given the world ranking name is to be "Kimberley Keeper"
      And "organiser@example.com" has changed the world ranking name of the team's player "Kim Keeper"
      And "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-tests" are asked for
      Then the winner of the first result is "Kimberley Keeper"

    Scenario: A test is answered with no winner of its own
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-tests" are asked for
      Then no winner is answered for the competition "AUS v ENG"

    Scenario: A tournament played by teams is answered as played by teams
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-tests" are asked for
      Then the tournament of the rankings answered is played by teams

  Rule: A tournament played by teams is played by teams before it has a team

    Scenario: A team tournament with no team is answered as played by teams
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the rankings of the tournament at "2026/ac/spring-tests" are asked for
      Then the tournament of the rankings answered is played by teams

  Rule: A game is on the day it was added, by the clock where the tournament is played

    The rankings file puts each game on a day, which is the day it was added: a
    later correction, withdrawal or move does not take it to another day, since
    the day is where those entering the results kept the game. It is the day
    where the tournament is played, which is not always the day where the
    site's clock is.

    Scenario: A game added is on the day it was added
      Given the moment "2026-10-03T02:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the day of the first game of the first result is "2026-10-03"

    Scenario: A game corrected on another day stays on the day it was added
      Given the moment "2026-10-03T02:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-04T02:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 18
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the day of the first game of the first result is "2026-10-03"

    Scenario: A game withdrawn on another day stays on the day it was added
      Given the moment "2026-10-03T02:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-04T02:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the day of the first game of the first result is "2026-10-03"

    Scenario: The day is the day where the tournament is played
      Given the moment "2026-10-03T20:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the day of the first game of the first result is "2026-10-04"

    Scenario: A game of a knockout is on the day it was added
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And the moment "2026-10-03T20:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the day of the first game of the first result is "2026-10-04"

  Rule: The clock is the region's where it has one of its own, and otherwise the country's

    Background:
      Given the tournament is to be played in the country "us"

    Scenario: A region with a clock of its own is on its clock
      Given the tournament is to be played in the region "was"
      And "organiser@example.com" has created the tournament "Seattle Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And the moment "2026-10-03T05:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/seattle-open" are asked for
      Then the day of the first game of the first result is "2026-10-02"

    Scenario: A country of several clocks with no region is on its most easterly
      Given "organiser@example.com" has created the tournament "Boston Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And the moment "2026-10-03T05:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/boston-open" are asked for
      Then the day of the first game of the first result is "2026-10-03"

    Scenario: A country of several clocks with no region is behind Greenwich where it is
      Given "organiser@example.com" has created the tournament "Boston Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And the moment "2026-10-03T03:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/boston-open" are asked for
      Then the day of the first game of the first result is "2026-10-02"

  Rule: Only an archived game is not a result

    Scenario: An archived game is not a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no competition is answered

    Scenario: A withdrawn game is a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered has 1 result

    Scenario: A game of a player who has withdrawn is a result
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered has 1 result

  Rule: A competition with no result is not answered, and the rest are in the tournament's order

    Scenario: A competition no game has been played in is not answered
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no competition is answered

    Scenario: An archived competition is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "organiser@example.com" has archived the competition "Block A"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then no competition is answered

    Scenario: An archived competition is not counted
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "organiser@example.com" has archived the competition "Block B"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then 1 competition is counted in the rankings answered

    Scenario: The competitions are in the tournament's order
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered is "Block A"
      And the second competition of the rankings answered is "Block B"

  Rule: A player is answered by their world ranking name

    Scenario: A player is answered by the world ranking name they were given
      Given the player is to have the world ranking name "Samuel Someone"
      And "organiser@example.com" has added the player "Sid Someone"
      And the competition looked at is "Block A"
      And "Sid Someone" is entered in the competition
      And "Sid Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Samuel Someone"

    Scenario: A player is answered by the world ranking name it was changed to
      Given the world ranking name is to be "Christopher Third"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      And "Chris Third" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Christopher Third"

    Scenario: A player given none is answered by their name
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the winner of the first result is "Sam Someone"

  Rule: Only a competition that counts towards the world rankings is in the answer

    Scenario Outline: A tournament of a sport the rankings are sent counts
      Given the sport "<sport>"
      And "organiser@example.com" has created the tournament "Sport Open"
      When the rankings of the tournament at "2026/<sport>/sport-open" are asked for
      Then the rankings answered are available

      Examples:
        | sport |
        | ac    |
        | gc    |
        | a6w   |

    Scenario: A tournament with no competition yet has rankings, with nothing in them
      Given "organiser@example.com" has created the tournament "New Open"
      When the rankings of the tournament at "2026/ac/new-open" are asked for
      Then the rankings answered are available

    Scenario: A competition its manager has said is not to count is not answered
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the first competition of the rankings answered is "Block A"
      And there is no second competition in the rankings answered

    Scenario: A competition played under handicap is not answered
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then there is no second competition in the rankings answered

    Scenario: The competitions that count are counted for the file
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then 1 competition is counted in the rankings answered

    Scenario: A tournament none of whose competitions counts has none
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has created the tournament "None Open"
      And "organiser@example.com" has added the block "Block A"
      When the rankings of the tournament at "2026/ac/none-open" are asked for
      Then the rankings answered are not available

    Scenario: The reason is that none of its competitions counts
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has created the tournament "None Open"
      And "organiser@example.com" has added the block "Block A"
      When the rankings of the tournament at "2026/ac/none-open" are asked for
      Then the reason the rankings answered are not available is "none of its competitions counts"

    Scenario: A tournament of games none of which counts has none, however many games it has
      Given the competition is to be played under handicap
      And "organiser@example.com" has created the tournament "Handicap Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the rankings of the tournament at "2026/ac/handicap-open" are asked for
      Then the rankings answered are not available

    Scenario: A tournament whose only competition allows drawn results has none
      Given the competition is to allow drawn results
      And "organiser@example.com" has created the tournament "Draws Open"
      And "organiser@example.com" has added the block "Block A"
      When the rankings of the tournament at "2026/ac/draws-open" are asked for
      Then the reason the rankings answered are not available is "none of its competitions counts"

    Scenario: Ricochet has none
      Given the sport "rc"
      And "organiser@example.com" has created the tournament "Ricochet Open"
      When the rankings of the tournament at "2026/rc/ricochet-open" are asked for
      Then the reason the rankings answered are not available is "the sport"

    Scenario: Where the sport has none the sport is the reason, whatever its competitions say
      Given the sport "rc"
      And "organiser@example.com" has created the tournament "Ricochet Open"
      And the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block A"
      When the rankings of the tournament at "2026/rc/ricochet-open" are asked for
      Then the reason the rankings answered are not available is "the sport"

  Rule: A tournament of many competitions asks the database no more than one of few

    The results are of every competition in use that counts towards the world
    rankings, whose games are asked for together
    (`read_models/competition_games.feature`).

    Scenario: Ten more competitions ask nothing more
      Given the questions asked of the database for the rankings of the tournament at "2026/ac/spring-open" are counted
      And a game is played in each of 10 more blocks of "Spring Open"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the database is asked as many questions as were counted

  Rule: Only a tournament of the website a reader is sent to is answered

    Scenario: An address no tournament has been found at is refused
      When the rankings of the tournament at "2026/ac/no-such-open" are asked for
      Then it is refused with "PublicRankingsOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicRankingsOfTournament.NoSuchTournament"

    Scenario: A tournament of another website is refused
      When the rankings of the tournament on "gateballscores.com" at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicRankingsOfTournament.NoSuchTournament"

    Scenario: An address the tournament has moved on from still finds it
      Given the tournament has been moved to the sport "gc"
      When the rankings of the tournament at "2026/ac/spring-open" are asked for
      Then the rankings answered are of the tournament found at "2026/gc/spring-open"
