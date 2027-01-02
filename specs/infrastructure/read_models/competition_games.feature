@postgres
Feature: The games of a competition, kept for the API

  The API tells an app every game of a competition, who won it and who lost
  it. It asks the events nothing, so a read model keeps what a game is and the
  players of the competition, as the competition's own events say it.

  A game is kept with who won it and who lost it, by the id the competition
  gives its players, each score as it was typed, whether nobody won, whether it
  is archived, and whether it was withdrawn: played, but counting for nothing.
  The games are kept in the order they are shown, which is the order they were
  added in, but for a test's, which can be moved. A player is kept with their
  place in the competition's order, whether they have withdrawn and which
  withdrawal of the competition's theirs was, and what they carry forward,
  each count as it was given and nothing in a count never given, which is not
  the same as 0 (`carry_forward.feature`); and a knockout's byes are kept with
  their places. The rest of what the games are played out against is the
  tournament's (`read_models/tournament_contents/`).

  It is kept event by event, so that an event changes only the rows it is
  about. It is written from a competition's own events, which do not say which
  tournament it is in, so no stream has to come before another when the read
  models are made again, and the projection is safe to run twice.

  What is told of what is kept is worked out when it is asked for, and not
  kept. A game is told with who each of its players is, as whoever asks says
  them, and as withdrawn where it counts for nothing.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", and is played in the region "vic" of the country "au".

  Background:
    Given the competition games read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"
    And a block named "Block A" is made in "Spring Open"
    And the player "Sam Someone" is made in "Spring Open"
    And the player "Alex Another" is made in "Spring Open"
    And the player "Chris Third" is made in "Spring Open"
    And the player "Sam Someone" is entered in "Block A" of "Spring Open"
    And the player "Alex Another" is entered in "Block A" of "Spring Open"
    And the player "Chris Third" is entered in "Block A" of "Spring Open"

  Rule: A game is kept as the competition says it

    Scenario: A game added is kept
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the games kept are "the first"

    Scenario: A game is kept with who won it
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as won by "Sam Someone"

    Scenario: A game is kept with who lost it
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as lost by "Alex Another"

    Scenario: A game is kept with its scores as they were typed
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept with the scores "26" and "17"

    Scenario: A peel is kept in the score as it was typed
      Given "Sam Someone" beat "Alex Another" 26tp to 12 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept with the scores "26tp" and "12"

    Scenario: A game that somebody won is kept as not drawn
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as not drawn

    Scenario: A game that nobody won is kept as drawn
      Given a block named "Block D" that allows drawn results is made in "Spring Open"
      And the player "Sam Someone" is entered in "Block D" of "Spring Open"
      And the player "Alex Another" is entered in "Block D" of "Spring Open"
      And "Sam Someone" beat "Alex Another" 13 to 13 in "Block D" of "Spring Open" as "the first"
      When the games of "Block D" of "Spring Open" are read back
      Then the game "the first" is kept as drawn

    Scenario: The games are kept in the order they were added
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And "Alex Another" beat "Chris Third" 26 to 3 in "Block A" of "Spring Open" as "the second"
      And "Chris Third" beat "Sam Someone" 26 to 20 in "Block A" of "Spring Open" as "the third"
      When the games of "Block A" of "Spring Open" are read back
      Then the games kept are "the first", "the second" and "the third"

    Scenario: A game of another competition is not kept with this one's
      Given a block named "Block B" is made in "Spring Open"
      And the player "Sam Someone" is entered in "Block B" of "Spring Open"
      And the player "Alex Another" is entered in "Block B" of "Spring Open"
      And "Sam Someone" beat "Alex Another" 26 to 17 in "Block B" of "Spring Open" as "the other"
      When the games of "Block A" of "Spring Open" are read back
      Then no games are kept

  Rule: A game corrected, archived, restored or withdrawn is the same game

    Scenario: A game corrected is kept with the new scores
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is corrected to 26 to 20
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept with the scores "26" and "20"

    Scenario: A game corrected is still the one game
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is corrected to 26 to 20
      When the games of "Block A" of "Spring Open" are read back
      Then the games kept are "the first"

    Scenario: A game archived is kept as archived
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is archived
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as archived

    Scenario: A game restored is kept as not archived
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is archived
      And the game "the first" in "Block A" of "Spring Open" is restored
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as not archived

    Scenario: A game withdrawn is kept as withdrawn
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is withdrawn
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as withdrawn

    Scenario: A game's withdrawal reversed is kept as not withdrawn
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is withdrawn
      And the withdrawal of the game "the first" in "Block A" of "Spring Open" is reversed
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as not withdrawn

    Scenario: A game that was not withdrawn is kept as not withdrawn
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as not withdrawn

  Rule: A test's game moved is put in the place of the one beside it

    Background:
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is created by the account for "organiser@example.com"
      And "Spring Tests" is played by teams
      And a test between "Australia" and "England" is made in "Spring Tests"

    Scenario: The games of a test are kept in the order they were added
      Given the team players "Pat Player" and "Kim Keeper" play in the test of "Spring Tests"
      And the team players "Lee Long" and "Max Moore" play in the test of "Spring Tests"
      And "Pat Player" beat "Kim Keeper" 26 to 17 in the test of "Spring Tests" as "the first"
      And "Lee Long" beat "Max Moore" 26 to 9 in the test of "Spring Tests" as "the second"
      When the games of the test of "Spring Tests" are read back
      Then the games kept are "the first" and "the second"

    Scenario: A game moved down is kept after the one beside it
      Given the team players "Pat Player" and "Kim Keeper" play in the test of "Spring Tests"
      And the team players "Lee Long" and "Max Moore" play in the test of "Spring Tests"
      And "Pat Player" beat "Kim Keeper" 26 to 17 in the test of "Spring Tests" as "the first"
      And "Lee Long" beat "Max Moore" 26 to 9 in the test of "Spring Tests" as "the second"
      And the game "the first" in the test of "Spring Tests" is moved down
      When the games of the test of "Spring Tests" are read back
      Then the games kept are "the second" and "the first"

    Scenario: A game moved up is kept before the one beside it
      Given the team players "Pat Player" and "Kim Keeper" play in the test of "Spring Tests"
      And the team players "Lee Long" and "Max Moore" play in the test of "Spring Tests"
      And "Pat Player" beat "Kim Keeper" 26 to 17 in the test of "Spring Tests" as "the first"
      And "Lee Long" beat "Max Moore" 26 to 9 in the test of "Spring Tests" as "the second"
      And the game "the second" in the test of "Spring Tests" is moved up
      When the games of the test of "Spring Tests" are read back
      Then the games kept are "the second" and "the first"

  Rule: A game that names a player nobody keeps is not told

    Scenario: A game of a player the read models lack is refused
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back without who played them
      Then telling them is refused

  Rule: A player is kept as the competition says them

    Scenario: The players are kept in the competition's order
      When the players of "Block A" of "Spring Open" are read back
      Then the players kept are "Sam Someone", "Alex Another" and "Chris Third"

    Scenario: A player moved down is kept in their new place
      Given the player "Sam Someone" in "Block A" of "Spring Open" is moved down
      When the players of "Block A" of "Spring Open" are read back
      Then the players kept are "Alex Another", "Sam Someone" and "Chris Third"

    Scenario: A player who has not withdrawn is kept as not withdrawn
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept as not withdrawn

    Scenario: A player withdrawn is kept as withdrawn
      Given the player "Alex Another" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept as withdrawn

    Scenario: A player withdrawn is kept after the rest
      Given the player "Sam Someone" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" of "Spring Open" are read back
      Then the players kept are "Alex Another", "Chris Third" and "Sam Someone"

    Scenario: The players withdrawn are kept in the order they withdrew
      Given the player "Chris Third" in "Block A" of "Spring Open" is withdrawn
      And the player "Sam Someone" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" of "Spring Open" are read back
      Then the players withdrawn kept are "Chris Third" and then "Sam Someone"

    Scenario: A player's withdrawal reversed is kept as not withdrawn
      Given the player "Alex Another" in "Block A" of "Spring Open" is withdrawn
      And the withdrawal of the player "Alex Another" in "Block A" of "Spring Open" is reversed
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept as not withdrawn

    Scenario: A player removed is not kept
      Given the player "Chris Third" in "Block A" of "Spring Open" is removed
      When the players of "Block A" of "Spring Open" are read back
      Then the players kept are "Sam Someone" and "Alex Another"

    Scenario: A player is kept with what they carry forward
      Given the player "Alex Another" in "Block A" of "Spring Open" carries forward 2 match wins
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept carrying forward 2 match wins

    Scenario: A player is kept with the net SF% they carry forward
      Given the player "Alex Another" in "Block A" of "Spring Open" carries forward -30 net SF%
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept carrying forward -30 net SF%

    Scenario: A count not carried is kept as nothing
      Given the player "Alex Another" in "Block A" of "Spring Open" carries forward 2 match wins
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept carrying forward no game wins

    Scenario: A player who carries nothing forward is kept carrying nothing
      When the players of "Block A" of "Spring Open" are read back
      Then the player "Alex Another" is kept carrying forward no match wins

    Scenario: A player withdrawn counts their games for nothing where the block is told
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the player "Alex Another" in "Block A" of "Spring Open" is withdrawn
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is told as withdrawn

    Scenario: A game of players who have not withdrawn is not told as withdrawn
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is told as not withdrawn

  Rule: A knockout's byes are kept with their places

    Background:
      Given a knockout named "Finals" is made in "Spring Open"

    Scenario: A bye entered is kept
      Given a bye is entered in "Finals" of "Spring Open"
      When the byes of "Finals" of "Spring Open" are read back
      Then 1 bye is kept

    Scenario: A bye moved is kept in its new place
      Given the player "Sam Someone" is entered in "Finals" of "Spring Open"
      And a bye is entered in "Finals" of "Spring Open"
      And the bye of "Finals" of "Spring Open" is moved up
      When the byes of "Finals" of "Spring Open" are read back
      Then 1 bye is kept before the player "Sam Someone" of "Finals" of "Spring Open"

    Scenario: A bye removed is not kept
      Given a bye is entered in "Finals" of "Spring Open"
      And the bye of "Finals" of "Spring Open" is removed
      When the byes of "Finals" of "Spring Open" are read back
      Then no byes are kept

  Rule: A knockout's players withdrawn are kept in the order they withdrew

    A player who withdraws from a knockout keeps their place in its order, so
    the order of its players says nothing of when they withdrew, and of two
    drawn together who have both withdrawn the one who withdrew later goes
    through (`knockout_play.feature`). So the order they withdrew in is kept
    beside it, as the competition's own events say it.

    Background:
      Given a knockout named "Finals" is made in "Spring Open"
      And the player "Sam Someone" is entered in "Finals" of "Spring Open"
      And the player "Alex Another" is entered in "Finals" of "Spring Open"
      And the player "Chris Third" is entered in "Finals" of "Spring Open"

    Scenario: The players withdrawn are kept in the order they withdrew, not in their places
      Given the player "Chris Third" in "Finals" of "Spring Open" is withdrawn
      And the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      When the players of "Finals" of "Spring Open" are read back
      Then the players withdrawn kept are "Chris Third" and then "Sam Someone"

    Scenario: A player whose withdrawal is reversed is not kept among those withdrawn
      Given the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      And the player "Chris Third" in "Finals" of "Spring Open" is withdrawn
      And the withdrawal of the player "Sam Someone" in "Finals" of "Spring Open" is reversed
      When the players of "Finals" of "Spring Open" are read back
      Then the players withdrawn kept are "Chris Third"

    Scenario: A player who withdraws again is kept after those who withdrew since
      Given the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      And the player "Chris Third" in "Finals" of "Spring Open" is withdrawn
      And the withdrawal of the player "Sam Someone" in "Finals" of "Spring Open" is reversed
      And the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      When the players of "Finals" of "Spring Open" are read back
      Then the players withdrawn kept are "Chris Third" and then "Sam Someone"

    Scenario: The order they withdrew in is the same when projected twice
      Given the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      And the withdrawal of the player "Sam Someone" in "Finals" of "Spring Open" is reversed
      And the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      And the player "Chris Third" in "Finals" of "Spring Open" is withdrawn
      When the events of the competition "Finals" of "Spring Open" are projected again
      And the players of "Finals" of "Spring Open" are read back
      Then the players withdrawn kept are "Sam Someone" and then "Chris Third"

  Rule: The games of several competitions are read back together

    A page that lists or counts the games of a whole tournament needs what is
    kept of each of its competitions. Asked for one at a time, five questions
    each, the page of a league of 162 competitions asked the database over 800,
    and nearly all the time the page took was spent asking. So they are asked
    for together, in as many questions as one competition takes.

    What is kept of each is what it would be if it were asked for alone. One
    with nothing played in it is there, with no games, since a page has to tell
    that from one it did not ask for.

    Background:
      Given a block named "Block B" is made in "Spring Open"
      And the player "Chris Third" is entered in "Block B" of "Spring Open"
      And the player "Alex Another" is entered in "Block B" of "Spring Open"
      And a knockout named "Finals" is made in "Spring Open"
      And the player "Alex Another" is entered in "Finals" of "Spring Open"
      And the player "Sam Someone" is entered in "Finals" of "Spring Open"

    Scenario: Each competition has its own games
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And "Chris Third" beat "Alex Another" 26 to 3 in "Block B" of "Spring Open" as "the second"
      When the games of every competition of "Spring Open" are read back together
      Then 1 game is kept of "Block A"
      And the first game kept of "Block A" is "the first"
      And 1 game is kept of "Block B"
      And the first game kept of "Block B" is "the second"

    Scenario: The games of each are in the order they are shown, whichever was added first
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And "Chris Third" beat "Alex Another" 26 to 3 in "Block B" of "Spring Open" as "the second"
      And "Alex Another" beat "Chris Third" 26 to 9 in "Block A" of "Spring Open" as "the third"
      When the games of every competition of "Spring Open" are read back together
      Then the first game kept of "Block A" is "the first"
      And the second game kept of "Block A" is "the third"

    Scenario: Each competition has its own players, in its own order
      Given the player "Alex Another" in "Block B" of "Spring Open" is moved down
      When the games of every competition of "Spring Open" are read back together
      Then 2 players are kept of "Block B"
      And the first player kept of "Block B" is "Chris Third"
      And the second player kept of "Block B" is "Alex Another"
      And 2 players are kept of "Finals"
      And the first player kept of "Finals" is "Sam Someone"
      And the second player kept of "Finals" is "Alex Another"

    Scenario: Each competition has its own players withdrawn, in the order they withdrew
      Given the player "Sam Someone" in "Finals" of "Spring Open" is withdrawn
      And the player "Chris Third" in "Block B" of "Spring Open" is withdrawn
      And the player "Alex Another" in "Finals" of "Spring Open" is withdrawn
      When the games of every competition of "Spring Open" are read back together
      Then 2 players withdrawn are kept of "Finals"
      And the first player withdrawn kept of "Finals" is "Sam Someone"
      And the second player withdrawn kept of "Finals" is "Alex Another"
      And 1 player withdrawn is kept of "Block B"
      And the first player withdrawn kept of "Block B" is "Chris Third"

    Scenario: A bye is kept of its own knockout
      Given a knockout named "Plate" is made in "Spring Open"
      And a bye is entered in "Plate" of "Spring Open"
      When the games of every competition of "Spring Open" are read back together
      Then 1 bye is kept of "Plate"
      And no byes are kept of "Finals"

    Scenario: A knockout's draw is kept of it
      Given the tournament contents read model
      And a knockout named "Plate" is made in "Spring Open"
      When the games of every competition of "Spring Open" are read back together
      Then a draw is kept of "Plate"
      And no draw is kept of "Block A"

    Scenario: A competition with nobody in it is kept with no games
      Given a block named "Block C" is made in "Spring Open"
      And "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the games of every competition of "Spring Open" are read back together
      Then no games are kept of "Block C"

    Scenario: A competition not asked for is not answered
      Given the games of "Block A" of "Spring Open" are to be read back
      And the games of "Block B" of "Spring Open" are to be read back
      When those games are read back together
      Then nothing is answered of "Finals"

    Scenario: Asking for no competitions answers nothing
      When the games of no competitions are read back together
      Then no competitions are answered

    Scenario: Several competitions take as many questions as one
      Given the questions asked of the database for the games of "Block A" of "Spring Open" are counted
      When the games of every competition of "Spring Open" are read back together
      Then the database is asked as many questions as were counted

  Rule: Reading several competitions together reads no other competition's games

    Postgres plans a question afresh the first few times a connection asks it
    and may then settle on one plan for every asking, which can be a worse one.
    The site keeps its connections, so this is held to the same after many
    askings. What is held is how much is read and not how long it takes, which
    would say more about the computer the scenario ran on.

    Background:
      Given a block named "Block B" is made in "Spring Open"
      And "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And 5000 games of other competitions are kept

    Scenario: The first asking reads few games
      When the games of every competition of "Spring Open" are read back together
      Then no more than 10 games are read to answer it

    Scenario: It still reads few games once it has been asked for many times
      Given the games of every competition of "Spring Open" have been read back together 10 times on one connection
      When the games of every competition of "Spring Open" are read back together on that connection
      Then no more than 10 games are read to answer it

  Rule: Projecting the same events again changes nothing

    Scenario: A game projected twice is one game
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      When the events of the competition "Block A" of "Spring Open" are projected again
      And the games of "Block A" of "Spring Open" are read back
      Then the games kept are "the first"

    Scenario: A game corrected and projected twice keeps its correction
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is corrected to 26 to 20
      When the events of the competition "Block A" of "Spring Open" are projected again
      And the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept with the scores "26" and "20"

    Scenario: A game archived and projected twice is still archived
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the game "the first" in "Block A" of "Spring Open" is archived
      When the events of the competition "Block A" of "Spring Open" are projected again
      And the games of "Block A" of "Spring Open" are read back
      Then the game "the first" is kept as archived

    Scenario: A player projected twice is one player
      When the events of the competition "Block A" of "Spring Open" are projected again
      And the players of "Block A" of "Spring Open" are read back
      Then the players kept are "Sam Someone", "Alex Another" and "Chris Third"

  Rule: The read model is rebuilt from the events alone

    Every scenario here says the rebuild did not fail as well as what is kept
    afterwards, because a rebuild that fails is rolled back with the
    transaction it ran in, which leaves the tables as they were.

    Scenario: Games rebuilt are kept as they were
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And "Alex Another" beat "Chris Third" 26 to 3 in "Block A" of "Spring Open" as "the second"
      And the game "the first" in "Block A" of "Spring Open" is corrected to 26 to 20
      And the game "the second" in "Block A" of "Spring Open" is archived
      When the read model is rebuilt from the events
      And the games of "Block A" of "Spring Open" are read back
      Then it is rebuilt without failing
      And the games kept are "the first" and "the second"
      And the game "the first" is kept with the scores "26" and "20"
      And the game "the second" is kept as archived

    Scenario: Players rebuilt are kept as they were
      Given the player "Sam Someone" in "Block A" of "Spring Open" is moved down
      And the player "Alex Another" in "Block A" of "Spring Open" is withdrawn
      When the read model is rebuilt from the events
      And the players of "Block A" of "Spring Open" are read back
      Then it is rebuilt without failing
      And the player "Alex Another" is kept as withdrawn

    Scenario: A rebuild with the competitions' streams first is kept as it was
      Given "Sam Someone" beat "Alex Another" 26 to 17 in "Block A" of "Spring Open" as "the first"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And the games of "Block A" of "Spring Open" are read back
      Then it is rebuilt without failing
      And the games kept are "the first"
