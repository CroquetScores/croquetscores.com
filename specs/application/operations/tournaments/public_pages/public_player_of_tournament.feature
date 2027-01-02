@postgres
Feature: A player of a tournament, for anybody to read

  A player's page shows what they have played in their tournament. The
  application answers it: the player, found by their slug
  (`add_player.feature`), with their name; every game of theirs in use, the
  most recently added first; and every competition they are entered in that is
  in use, in reverse of the tournament's order, so that the last added comes
  first, as a knockout added at the end of a tournament's blocks is the one a
  reader is following.

  Each game is answered as the player played it: whether they beat their
  opponent, lost to them or drew with them; the opponent, by the name the
  tournament calls them now and where their own page is found; the player's
  score and then the opponent's, each as it was typed; and the competition it
  was played in. An archived game is not answered, nor are the games of an
  archived competition, as everywhere games are counted.

  A withdrawn game, and every game in a block or a Swiss the player or their
  opponent has withdrawn from, was played, so it is answered, but it is
  answered as withdrawn, since it counts for nothing and the page strikes it
  through.

  The page is a section of the tournament's, so the tournament is answered
  with it: its name, its subtitle in Markdown as it is kept, where it is found
  now, its competitions in use with where each is found, which is what the
  page's section bar leads to, and its manager's notes and its commentaries,
  each by its id with when it last changed.

  A tournament played by teams has no players of its own, only its teams',
  and a player in one of its teams is answered as a tournament's own player
  is: found by their slug (`add_team_player.feature`), with their name, their
  games in the tests, each against a player of the other team, answered with
  that team's short name, since a reader of a test knows a team by it; and the
  tests their team plays in that are in use, since a team's players are not
  entered in a test one by one but play in it for their team. A player of an
  archived team is not one a reader is sent to, any more than an archived
  player is. The player is answered as playing in a tournament played by
  teams or not, since the page names a team's player's team.

  A slug no player of the tournament has, or an archived player's, is refused
  as `PublicPlayerOfTournament.NoSuchPlayer`. An address no tournament of the
  website has been found at, or an archived tournament's, is refused as
  `PublicPlayerOfTournament.NoSuchTournament`. An address the tournament has
  moved on from still finds it, and it is answered with where it is found now.

  A player is for anybody to read, so nobody need be signed in to ask, and
  every scenario here asks with nobody signed in, on croquetscores.com.

  Entering players, and adding, correcting, withdrawing and archiving games,
  are other operations, so the scenarios do them as the tournament's manager
  would, and keep them: a game whose scores are equal is drawn. They run
  against Postgres, with the application's event store and read models.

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
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition

  Rule: The player is answered by their slug

    Scenario: The player's name is answered
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the player answered is called "Sam Someone"

    Scenario: The player is answered by the name the tournament calls them now
      Given the tournament's player "Sam Someone" has been renamed "Samantha Someone"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the player answered is called "Samantha Someone"

    Scenario: The tournament is answered with the player
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is found at "2026/gc/spring-open"

    Scenario: A Standard tournament is answered as not played by teams
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the player answered plays in a tournament not played by teams

  Rule: Every game of the player's in use is answered, the most recently added first

    Scenario: A game the player won is answered as beating their opponent
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was won
      And the first game answered was against "Alex Another"

    Scenario: A game the player lost is answered as losing to their opponent
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was lost
      And the first game answered was against "Alex Another"

    Scenario: A drawn game is answered as drawn with their opponent
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was drawn
      And the first game answered was against "Alex Another"

    Scenario: The game added most recently is first
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Chris Third"
      And the second game answered was against "Alex Another"

    Scenario: The game added most recently is first, whatever competition it was played in
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Chris Third" is entered in the competition
      And the moment "2026-10-03T10:00:00Z"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      And the competition looked at is "Block A"
      And the moment "2026-10-03T11:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Alex Another"

    Scenario: Of games added at the same moment, the one added later is first
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Chris Third"

    Scenario: A game corrected is still listed where it was added
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      And the moment "2026-10-03T12:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 10
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Chris Third"
      And the second game answered was against "Alex Another"

    Scenario: A game corrected is answered with its scores now
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 10
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered has the player's score "26"
      And the first game answered has the opponent's score "10"

    Scenario: A game the player did not play is not answered
      Given "Alex Another" has beaten "Chris Third" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the player are answered

    Scenario: An archived game is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the last game is archived
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the player are answered

    Scenario: The games of an archived competition are not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the competition is archived
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the player are answered

  Rule: Each game is answered with the player's score first

    Scenario: The player's score is answered first when they won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered has the player's score "26"
      And the first game answered has the opponent's score "17"

    Scenario: The player's score is answered first when they lost
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered has the player's score "17"
      And the first game answered has the opponent's score "26"

    Scenario: The opponent is answered with where their page is found
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against a player found at "2026/ac/spring-open/players/alex-another"

    Scenario: The opponent is answered by the name the tournament calls them now
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the tournament's player "Alex Another" has been renamed "Alexis Another"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Alexis Another"

    Scenario: A tournament's own player's opponent is answered with no team
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against a player of no team

    Scenario: The competition a game was played in is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was played in "Block A"

  Rule: A game that counts for nothing is answered as withdrawn

    Scenario: A withdrawn game is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was withdrawn

    Scenario: A game of the player's own after they withdrew is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was withdrawn

    Scenario: A game against a withdrawn opponent is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was withdrawn

    Scenario: A game that counts is not answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was not withdrawn

    Scenario: A game in a knockout is not answered as withdrawn when its loser withdraws
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final"
      And the competition looked at is "Final"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the player answered was not withdrawn

  Rule: Every competition the player is entered in that is in use is answered, the last of the tournament's first

    Scenario: A competition the player is entered in is answered
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first competition of the player answered is "Block A"

    Scenario: The competitions are answered in reverse of the tournament's order
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first competition of the player answered is "Block B"
      And the second competition of the player answered is "Block A"

    Scenario: A competition the player is not entered in is not answered
      Given "organiser@example.com" has added the block "Block B"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then 1 competition of the player is answered

    Scenario: An archived competition is not answered
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And the competition is archived
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then 1 competition of the player is answered

    Scenario: A competition is answered with where it is found
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the competition of the player "Block A" is answered as found at "2026/ac/spring-open/competitions/block-a"

  Rule: A player in a team is answered as a tournament's own player is

    The players a scenario adds are added to the team it added last.

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"

    Scenario: A team's player is answered by their slug
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the player answered is called "Pat Player"

    Scenario: A team's player is answered as playing in a tournament played by teams
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the player answered plays in a tournament played by teams

    Scenario: A game a team's player won in a test is answered as beating their opponent
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game answered was won
      And the first game answered was against "Kim Keeper"

    Scenario: A game a team's player lost in a test is answered as losing to their opponent
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game answered was lost
      And the first game answered was against "Kim Keeper"

    Scenario: A team's player's game is answered with their score first
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game answered has the player's score "17"
      And the first game answered has the opponent's score "26"

    Scenario: A team's player's opponent is answered with where their page is found
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game answered was against a player found at "2026/ac/spring-tests/players/kim-keeper"

    Scenario: A team's player's opponent is answered with their team's short name
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game answered was against a player of the team "ENG"

    Scenario: The test a team's player's game was played in is answered
      Given "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first game of the player answered was played in "AUS v ENG"

    Scenario: A test the team plays in is answered as the player's competition
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first competition of the player answered is "AUS v ENG"

    Scenario: A test the team plays in is answered for its second team's player too
      When the player "kim-keeper" of the tournament at "2026/ac/spring-tests" is asked for
      Then the first competition of the player answered is "AUS v ENG"

    Scenario: A test the team does not play in is not answered
      Given the team is to be known for short as "NZ"
      And "organiser@example.com" has added the team "New Zealand"
      And the test's first team is to be "England"
      And the test's second team is to be "New Zealand"
      And "organiser@example.com" has added the test
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then 1 competition of the player is answered

    Scenario: An archived player of a team is refused
      Given "organiser@example.com" has archived the team's player "Kim Keeper"
      When the player "kim-keeper" of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchPlayer"

    Scenario: A player of an archived team is refused
      Given "organiser@example.com" has added the team "New Zealand"
      And "organiser@example.com" has added the player "Nat Newman" to the team
      And "organiser@example.com" has archived the team "New Zealand"
      When the player "nat-newman" of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchPlayer"

  Rule: A player of many competitions asks the database no more than a player of few

    Every competition the player may be in is looked in for their games, and
    those are asked for together (`read_models/competition_games.feature`).

    Scenario: Ten more competitions ask nothing more
      Given the questions asked of the database for the player "sam-someone" of the tournament at "2026/ac/spring-open" are counted
      And "Sam Someone" plays a game in each of 10 more blocks of "Spring Open"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the database is asked as many questions as were counted

  Rule: The page is read of the read models, and asks the events nothing

    The kept events are what the read models are made of, and a page that
    asked them as well could say something the read models do not, so that the
    site and the API disagreed. So the tournament's events are taken away once
    the read models are made, and the page is still answered.

    Scenario: A player's games are answered with the events gone
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the kept events are gone
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game answered was against "Alex Another"

    Scenario: A player of a team is answered with the events gone
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And the kept events are gone
      When the player "pat-player" of the tournament at "2026/ac/spring-tests" is asked for
      Then the player answered is called "Pat Player"

  Rule: A player a reader is not sent to is refused

    Scenario: A slug no player has is refused
      When the player "pat-player" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchPlayer"

    Scenario: An archived player is refused
      Given "organiser@example.com" has added the player "Pat Player"
      And the tournament's player "Pat Player" has been archived
      When the player "pat-player" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchPlayer"

    Scenario: An address no tournament has been found at is refused
      When the player "sam-someone" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the player "sam-someone" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchTournament"

    Scenario: A tournament on another website is refused
      When the player "sam-someone" of the tournament on "gateballscores.com" at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicPlayerOfTournament.NoSuchTournament"
