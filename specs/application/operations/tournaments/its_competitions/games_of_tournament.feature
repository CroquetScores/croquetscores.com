@postgres
Feature: The games of a tournament, for anybody to read

  A tournament's page is where a reader follows it, and lists every game
  played in it, the most recently added first. The application answers them,
  with what every page of the tournament shows of it: its name, its subtitle
  in Markdown as it is kept, where it is found now, its competitions in use
  with where each is found, and its manager's notes and its commentaries,
  each by its id with when it last changed. Whether it is played by teams is
  answered too, since a team has no players' page of its own, and so are its
  sport, the country it is played in and its first and last days, which the
  page is described by to whatever shows a link to it.

  Each game is answered with its winner and its loser, each by the name the
  tournament calls them now, with what they represent, their handicap and the
  flag they fly where they have one, and where their own page is found; with
  each score as it was typed; whether it was drawn; the competition it was
  played in; and the moment it was added, which a correction does not move.
  In a test, a player represents their team and flies its flag, since a
  team's players are known by their team, and has no handicap.

  A game counts for as long as it is in use: an archived game is not
  answered, as everywhere games are counted, and nor are the games of an
  archived competition, which is set aside.

  A withdrawn game, and every game in a block or a Swiss either of whose
  players has withdrawn from it, was played, so it is answered, but it is
  answered as withdrawn, since it counts for nothing and the page strikes it
  through. A knockout's games are not, since each decided a match that
  stands.

  The tournament is asked for by its address on the website being read, as
  "2026/ac/spring-open", as a reader's browser names it. An address the
  tournament has moved on from still finds it, since a link to it may have
  been kept, and it is answered with where it is found now. An address no
  tournament of the website has been found at is refused as
  `GamesOfTournament.NoSuchTournament`, and so is one whose tournament is
  archived, since an archived tournament is not one a reader is sent to.

  A tournament's games are for anybody, so nobody need be signed in to ask,
  and every scenario here asks with nobody signed in, on croquetscores.com
  unless it says otherwise.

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

  Rule: The tournament is answered as every one of its pages shows it

    Scenario: The tournament's name is answered
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: Where the tournament is found is answered
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is found at "2026/ac/spring-open"

    Scenario: The tournament's sport is answered
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is of the sport "ac"

    Scenario: The country the tournament is played in is answered
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is played in the country "au"

    Scenario: The tournament's first day is answered
      Given the tournament is to start at "2026-11-01T00:00:00Z"
      And the tournament is to finish at "2026-11-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the games of the tournament at "2026/ac/autumn-open" are asked for
      Then the tournament answered starts on "2026-11-01"

    Scenario: The tournament's last day is answered
      Given the tournament is to start at "2026-11-01T00:00:00Z"
      And the tournament is to finish at "2026-11-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the games of the tournament at "2026/ac/autumn-open" are asked for
      Then the tournament answered finishes on "2026-11-04"

    Scenario: A competition is answered with where it is found
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the competition "Block A" is answered as found at "2026/ac/spring-open/competitions/block-a"

    Scenario: An archived competition is not answered
      Given the competition is archived
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then 0 competitions of the tournament are answered

    Scenario: A Standard tournament is answered as not played by teams
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the games answered is not played by teams

  Rule: A tournament is found at an address it has moved on from

    Background:
      Given the tournament has been moved to the sport "gc"

    Scenario: A tournament is found at its old address
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is called "Spring Open"

    Scenario: A tournament found at its old address is answered with where it is found now
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is found at "2026/gc/spring-open"

  Rule: An address with no tournament a reader is sent to is refused

    Scenario: An address no tournament has been found at is refused
      When the games of the tournament at "2026/ac/autumn-open" are asked for
      Then it is refused with "GamesOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then it is refused with "GamesOfTournament.NoSuchTournament"

    Scenario: A tournament restored is answered
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is called "Spring Open"

    Scenario: A tournament on another website is refused
      When the games of the tournament on "gateballscores.com" at "2026/ac/spring-open" are asked for
      Then it is refused with "GamesOfTournament.NoSuchTournament"

  Rule: Every game in use is answered, the most recently added first

    Scenario: A tournament with no games answers none
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then 0 games are answered

    Scenario: A game is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Sam Someone" beating "Alex Another"

    Scenario: The game added most recently is first
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Chris Third" beating "Sam Someone"
      And the second game answered is of "Sam Someone" beating "Alex Another"

    Scenario: Of games added at the same moment, the one added later is first
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Chris Third" beating "Sam Someone"
      And the second game answered is of "Sam Someone" beating "Alex Another"

    Scenario: The game added most recently is first, whatever competition it was played in
      Given "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And the moment "2026-10-03T10:00:00Z"
      And "Alex Another" has beaten "Sam Someone" 26 to 20 in the competition
      And the competition looked at is "Block A"
      And the moment "2026-10-03T11:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Sam Someone" beating "Alex Another"
      And the second game answered is of "Alex Another" beating "Sam Someone"

    Scenario: A game corrected is still listed where it was added
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in the competition
      And the moment "2026-10-03T12:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 10
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the second game answered is of "Sam Someone" beating "Alex Another"

    Scenario: An archived game is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the last game is archived
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then 0 games are answered

    Scenario: The games of an archived competition are not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the competition is archived
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then 0 games are answered

  Rule: Each game is answered with what a reader is shown of it

    Background:
      Given the moment "2026-10-03T10:00:00Z"

    Scenario: The winner's score is answered as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won with "26"

    Scenario: The loser's score is answered as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was lost with "17"

    Scenario: A game corrected is answered with its scores now
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 10
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was lost with "10"

    Scenario: The competition it was played in is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was played in "Block A"

    Scenario: When it was added is answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was added at "2026-10-03T10:00:00Z"

    Scenario: A game won is not drawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is not drawn

    Scenario: A drawn game is answered as drawn
      Given "Sam Someone" has beaten "Alex Another" 17 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is drawn

  Rule: A game that counts for nothing is answered as withdrawn

    Scenario: A withdrawn game is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was withdrawn

    Scenario: A game whose winner has withdrawn from the block is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has withdrawn from the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was withdrawn

    Scenario: A game whose loser has withdrawn from the block is answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was withdrawn

    Scenario: A game whose loser has withdrawn from the Swiss is answered as withdrawn
      Given "organiser@example.com" has added the Swiss "Swiss A"
      And the competition looked at is "Swiss A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was withdrawn

    Scenario: A game that counts is not answered as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was not withdrawn

    Scenario: A game whose players are playing on is not answered as withdrawn when another withdraws
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has withdrawn from the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was not withdrawn

    Scenario: A game in a knockout is not answered as withdrawn when its loser withdraws
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final"
      And the competition looked at is "Final"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was not withdrawn

  Rule: Each player is answered as the tournament describes them now

    Background:
      Given the player is to represent "Canterbury Croquet Club"
      And the player is to have the handicap "2.5"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Dana Fourth"
      And "Dana Fourth" is entered in the competition

    Scenario: A player is answered by the name the tournament calls them now
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the tournament's player "Sam Someone" has been renamed "Samantha Someone"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Samantha Someone" beating "Alex Another"

    Scenario: An archived player's game is answered with their name
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the tournament's player "Alex Another" has been archived
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Sam Someone" beating "Alex Another"

    Scenario: A winner is answered with what they represent
      Given "Dana Fourth" has beaten "Sam Someone" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won by a player representing "Canterbury Croquet Club"

    Scenario: A loser is answered with what they represent
      Given "Sam Someone" has beaten "Dana Fourth" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was lost by a player representing "Canterbury Croquet Club"

    Scenario: A player who represents nothing is answered representing nothing
      Given "Sam Someone" has beaten "Dana Fourth" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won by a player representing nothing

    Scenario: A player is answered with their handicap
      Given "Dana Fourth" has beaten "Sam Someone" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won by a player with the handicap "2.5"

    Scenario: A player is answered with the flag they fly
      Given "Dana Fourth" has beaten "Sam Someone" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won by a player flying the flag "nz"

    Scenario: A player is answered with where their page is found
      Given "Dana Fourth" has beaten "Sam Someone" 26 to 17 in the competition
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was won by a player found at "2026/ac/spring-open/players/dana-fourth"

  Rule: In a test, a player represents their team and flies its flag

    The players a scenario adds are added to the team it added last.

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And the team's name is to be "England"
      And the team is to be known for short as "ENG"
      And the team is to fly the flag "england"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition

    Scenario: A game of a test is answered
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered is of "Pat Player" beating "Kim Keeper"

    Scenario: A player in a test represents their team
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered was won by a player representing "Australia"

    Scenario: A player in a test flies their team's flag
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered was lost by a player flying the flag "england"

    Scenario: A player in a test has no handicap
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered was won by a player with no handicap

    Scenario: A player in a test is answered with where their page is found
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered was lost by a player found at "2026/ac/spring-tests/players/kim-keeper"

    Scenario: A tournament played by teams is answered as played by teams
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the tournament of the games answered is played by teams

    Scenario: A test is answered with where it is found
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the competition "AUS v ENG" is answered as found at "2026/ac/spring-tests/tests/aus-v-eng"

  Rule: A tournament of many competitions asks the database no more than one of few

    The page is the one a reader follows a tournament on, and the largest
    leagues have over 150 competitions. Their games are asked for together
    (`read_models/competition_games.feature`), so that what the page asks does
    not grow with them.

    Scenario: Ten more competitions ask nothing more
      Given the questions asked of the database for the games of the tournament at "2026/ac/spring-open" are counted
      And a game is played in each of 10 more blocks of "Spring Open"
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the database is asked as many questions as were counted

  Rule: The games are read of the read models, and ask the events nothing

    The kept events are what the read models are made of, and a page that
    asked them as well could say something the read models do not, so that the
    site and the API disagreed. So the events are taken away once the read
    models are made, and the games are still answered.

    Scenario: A game is answered with the events gone
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the kept events are gone
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered is of "Sam Someone" beating "Alex Another"

    Scenario: A withdrawn player's game is answered as withdrawn with the events gone
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has withdrawn from the competition
      And the kept events are gone
      When the games of the tournament at "2026/ac/spring-open" are asked for
      Then the first game answered was withdrawn

    Scenario: A player of a test is answered with their team's flag with the events gone
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And the team's name is to be "England"
      And the team is to be known for short as "ENG"
      And the team is to fly the flag "england"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      And the kept events are gone
      When the games of the tournament at "2026/ac/spring-tests" are asked for
      Then the first game answered was lost by a player flying the flag "england"
