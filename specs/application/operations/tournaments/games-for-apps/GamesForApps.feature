@postgres
Feature: The games of a competition, for apps

  An app that follows a tournament asks for the games of one of its
  competitions, by the tournament's id and the competition's id, on the
  website being read. It is told who the competition is, and its games.

  The competition is told with its id, its name, its kind, which is a block,
  a Swiss, a knockout or a test, and when anything was last kept of it.

  Every game in use of a block, a Swiss or a knockout is told, in the order
  the games were added. An archived game is not told, as everywhere games are
  counted. Each game is told with its winner and its loser, each by the id the
  tournament keeps them by, which never changes, with the name the tournament
  calls them now and their score as it was typed; whether it was drawn; and
  when it was last changed, which is when it was added, corrected, moved,
  withdrawn, archived or restored.

  A game that counts for nothing is still told, and told as withdrawn: a game
  withdrawn itself, and in a block or a Swiss every game of a player who has
  withdrawn from it (`withdrawPlayer.feature`). A knockout's games each
  decided a match that stands, so a player withdrawing from a knockout
  withdraws none of the games they played.

  A game of a knockout is told with the round it was played in, the first
  being 1, as the knockout's draw says it. A game of any other competition is
  told with no round.

  A test is played as matches between two players, one of each team, so its
  games are told under the match each is in. Each match is told with its two
  players, the player of the test's first team on the first side, and the
  games of it in the order they were added. The matches are told in the order
  the first game of each was added.

  A tournament id the website has no tournament in use by is refused as
  `GamesForApps.NoSuchTournament`, and so is an archived tournament's, and one
  on another website. A competition id the tournament has no competition in
  use by is refused as `GamesForApps.NoSuchCompetition`, and so is an archived
  competition's, and the id of a competition of another tournament. An app
  that mistyped an address has no use for a finer answer. An id that is not
  text is refused as `GamesForApps.NotText`.

  What an app is told is read of the read models alone, and not of the
  events. An app asks by the ids it was given before, so where a scenario
  says an app knows the ids of a competition, it asks by the ids it had then,
  whatever has been done to the competition or its events since.

  The games of a competition are for anybody, so nobody need be signed in to
  ask, and every scenario here asks with nobody signed in.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
    And the competition is to allow drawn results
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"

  Rule: The competition is told with who it is

    Scenario: The competition asked for is told
      When an app asks for the games of "Block A" of "Spring Open"
      Then the competition told is the one asked for

    Scenario: The competition is told with its name
      When an app asks for the games of "Block A" of "Spring Open"
      Then the competition told is called "Block A"

    Scenario: A block is told as a block
      When an app asks for the games of "Block A" of "Spring Open"
      Then the competition told is a "block"

    Scenario: A Swiss is told as a Swiss
      Given "organiser@example.com" has added the Swiss "Swiss A" to "Spring Open"
      When an app asks for the games of "Swiss A" of "Spring Open"
      Then the competition told is a "swiss"

    Scenario: The competition is told with when anything was last kept of it
      When an app asks for the games of "Block A" of "Spring Open"
      Then the competition told last changed at "2026-09-26T10:00:00Z"

  Rule: Every game in use is told, in the order the games were added

    Scenario: A competition with no games tells none
      When an app asks for the games of "Block A" of "Spring Open"
      Then 0 games are told

    Scenario: A game is told
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is of "Sam Someone" beating "Alex Another"

    Scenario: The games are told in the order they were added
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Chris Third" has beaten "Sam Someone" 26 to 20 in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is of "Sam Someone" beating "Alex Another"
      And the second game told is of "Chris Third" beating "Sam Someone"

    Scenario: An archived game is not told
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then 0 games are told

    Scenario: The games of another competition are not told
      Given "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then 0 games are told

  Rule: Each game is told with its players, its scores and when it last changed

    Background:
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"

    Scenario: The winner is told by the id the tournament keeps them by
      When an app asks for the games of "Block A" of "Spring Open"
      Then the winner of the first game told is told by the id of "Sam Someone"

    Scenario: The loser is told by the id the tournament keeps them by
      When an app asks for the games of "Block A" of "Spring Open"
      Then the loser of the first game told is told by the id of "Alex Another"

    Scenario: The winner's score is told as it was typed
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told was won with "26"

    Scenario: The loser's score is told as it was typed
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told was lost with "17"

    Scenario: A player is told by the name the tournament calls them now
      Given "organiser@example.com" has renamed the player "Sam Someone" in "Spring Open" to "Sam Someone-Else"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is of "Sam Someone-Else" beating "Alex Another"

    Scenario: A game won is not drawn
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is not drawn

    Scenario: A drawn game is told as drawn
      Given "Chris Third" has beaten "Sam Someone" 17 to 17 in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the second game told is drawn

    Scenario: A game is told with when it was added
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told last changed at "2026-10-03T10:00:00Z"

    Scenario: A game is told with when it was last changed
      Given the moment "2026-10-03T11:00:00Z"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told last changed at "2026-10-03T11:00:00Z"

  Rule: A game that counts for nothing is told as withdrawn

    Scenario: A game that counts is not told as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is not withdrawn

    Scenario: A withdrawn game is told as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is withdrawn

    Scenario: A game of a player withdrawn from a block is told as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is withdrawn

    Scenario: A game of a player withdrawn from a Swiss is told as withdrawn
      Given "organiser@example.com" has added the Swiss "Swiss A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Swiss A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Swiss A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Swiss A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Swiss A" of "Spring Open"
      When an app asks for the games of "Swiss A" of "Spring Open"
      Then the first game told is withdrawn

  Rule: A game of a knockout is told with the round it was played in

    Background:
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And the knockout's first round is to be the best of 1
      And the knockout's second round is to be the best of 1
      And "organiser@example.com" has added the knockout "Finals" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Finals" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Finals" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Finals" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Finals" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Finals" of "Spring Open"

    Scenario: A knockout is told as a knockout
      When an app asks for the games of "Finals" of "Spring Open"
      Then the competition told is a "knockout"

    Scenario: A game of the first round is told as played in round 1
      When an app asks for the games of "Finals" of "Spring Open"
      Then the first game told was played in round 1

    Scenario: A game of the second round is told as played in round 2
      Given "Chris Third" has beaten "Pat Fourth" 26 to 17 in "Finals" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 20 in "Finals" of "Spring Open"
      When an app asks for the games of "Finals" of "Spring Open"
      Then the third game told was played in round 2

    Scenario: A game of a block is told with no round
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told was played in no round

    Scenario: A game of a player withdrawn from a knockout is not told as withdrawn
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Finals" of "Spring Open"
      When an app asks for the games of "Finals" of "Spring Open"
      Then the first game told is not withdrawn

  Rule: A test's games are told under the match each is in

    Background:
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the player "Pat Player" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Lee Leader" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the player "Kim Keeper" to the team "England" of "Spring Tests"
      And "organiser@example.com" has added the player "Jo Joiner" to the team "England" of "Spring Tests"
      And each match of the test is to be the best of 3
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And "organiser@example.com" has given the test "AUS v ENG" of "Spring Tests" 2 expected matches
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in "AUS v ENG" of "Spring Tests"

    Scenario: A test is told as a test
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the competition told is a "test"

    Scenario: A match is told
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then 1 match is told

    Scenario: The first team's player is told on the first side of a match
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in "AUS v ENG" of "Spring Tests"
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the first side of the first match told is "Pat Player"

    Scenario: The second team's player is told on the second side of a match
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the second side of the first match told is "Kim Keeper"

    Scenario: A side of a match is told by the id the tournament keeps them by
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the first side of the first match told is told by the id of "Pat Player" of the team "Australia"

    Scenario: The games between the same two players are told under one match
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in "AUS v ENG" of "Spring Tests"
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then 1 match is told
      And the first match told has 2 games

    Scenario: The games of a match are told in the order they were added
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in "AUS v ENG" of "Spring Tests"
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the first game of the first match told is of "Pat Player" beating "Kim Keeper"
      And the second game of the first match told is of "Kim Keeper" beating "Pat Player"

    Scenario: The matches are told in the order the first game of each was added
      Given "Jo Joiner" has beaten "Lee Leader" 26 to 17 in "AUS v ENG" of "Spring Tests"
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then the first side of the first match told is "Pat Player"
      And the first side of the second match told is "Lee Leader"

    Scenario: An archived game of a test is not told
      Given "organiser@example.com" has archived the score of "Pat Player" beating "Kim Keeper" in "AUS v ENG" of "Spring Tests"
      When an app asks for the games of "AUS v ENG" of "Spring Tests"
      Then 0 matches are told

  Rule: An id with no tournament or competition in use is refused

    Scenario: A tournament there is not is refused
      When an app asks for the games of a competition of a tournament there is not
      Then it is refused with "GamesForApps.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then it is refused with "GamesForApps.NoSuchTournament"

    Scenario: A tournament on another website is refused
      When an app on "gateballscores.com" asks for the games of "Block A" of "Spring Open"
      Then it is refused with "GamesForApps.NoSuchTournament"

    Scenario: A competition the tournament does not have is refused
      When an app asks for the games of a competition "Spring Open" does not have
      Then it is refused with "GamesForApps.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given an app knows the ids of "Block A" of "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When an app asks for the games of "Block A" of "Spring Open"
      Then it is refused with "GamesForApps.NoSuchCompetition"

    Scenario: A competition of another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When an app asks for the games of "Block A" of "Spring Open" under "Autumn Open"
      Then it is refused with "GamesForApps.NoSuchCompetition"

    Scenario: An id that is not text is refused
      When an app asks for the games of a competition by something that is not text
      Then it is refused with "GamesForApps.NotText"

  Rule: The games are told from the read models alone

    The read models keep what an app is told, so asking reads none of the
    tournament's or the competitions' events. Taking the events away and
    asking again shows that nothing here still reads them.

    Scenario: A game is told with no events kept
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And an app knows the ids of "Block A" of "Spring Open"
      And the events of the tournaments and the competitions are no longer kept
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is of "Sam Someone" beating "Alex Another"

    Scenario: A withdrawn player's game is told as withdrawn with no events kept
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      And an app knows the ids of "Block A" of "Spring Open"
      And the events of the tournaments and the competitions are no longer kept
      When an app asks for the games of "Block A" of "Spring Open"
      Then the first game told is withdrawn
