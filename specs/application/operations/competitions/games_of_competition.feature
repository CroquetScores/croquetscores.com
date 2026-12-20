@postgres
Feature: The games of a competition, as its tournament's managers and scorers list them

  A manager or a scorer lists a competition's games to see what has been
  played, and to archive a game entered by mistake and restore it, so both
  are answered. The application answers with every game in the competition,
  archived ones among them, in the order they were added, which is the order
  they were played in (`add_game.feature`).

  Each is answered with its id, the winner and their score, the loser and
  their score, and whether it is archived. Each player is answered by what the
  tournament calls them now, so that a player whose name is corrected is
  corrected in every game of theirs. And each game is answered with whether
  it can be archived, as the competition would say if asked
  (`archive_game.feature`), so that a list offering to archive a game offers
  it only where archiving would be done. So too whether it is withdrawn, and
  whether it can be withdrawn (`withdraw_game.feature`), which only a block's
  or a Swiss's game can, and only one not archived, not withdrawn, and
  neither of whose players has withdrawn. And each is answered with whether
  its players can be changed, as correcting it would say
  (`correct_game.feature`), so that a correction offers other players only
  where they could be taken.

  A test's games are between its teams' players, and each of them is answered
  by what their team calls them now, as a tournament's player is by what the
  tournament calls them. Each is answered with the team they play for as well,
  by its id, so that a test's page can set each team's players on that team's
  side whichever of them won. A player of a block, a knockout or a Swiss plays
  for no team, and is answered with none.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers and scorers can ask: anybody else is
  refused with `Tournament.NotAManagerOrScorer`. A competition the tournament
  does not have is refused with `Tournament.NoSuchCompetition`, a tournament
  there is not as `GamesOfCompetition.NoSuchTournament`, an id written as no
  id could be with `Id.Malformed`, and a forgotten account with
  `Account.Forgotten`. An archived tournament and an archived competition are
  answered as they were, since reading is not changing.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A"
    And "organiser@example.com" has entered the player "Chris Third" in "Block A"

  Rule: Every game is answered, in the order it was added

    Scenario: A competition with no games is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then no games are answered

    Scenario: A game added is answered
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" 26 to 17 is answered

    Scenario: The games are answered in the order they were added
      Given "organiser@example.com" has added the game of "Chris Third" beating "Sam Someone" 26 to 3 in "Block A"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game of the competition answered is of "Chris Third" beating "Sam Someone"

    Scenario: An archived game is answered in the place it was added in
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has added the game of "Chris Third" beating "Sam Someone" 26 to 3 in "Block A"
      And "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game of the competition answered is of "Sam Someone" beating "Alex Another"

    Scenario: A game of another competition is not answered
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block B"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then no games are answered

  Rule: Each game is answered with what it is

    Scenario: A game is answered with its winner's score and its loser's
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered is 26 to 17

    Scenario: A game's player is answered by what the tournament calls them now
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And the tournament's player "Sam Someone" has been renamed "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Samantha Someone" beating "Alex Another" 26 to 17 is answered

    Scenario: An archived game is answered as archived
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as archived

    Scenario: A game not archived is answered as not archived
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as not archived

    Scenario: A withdrawn game is answered as withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has withdrawn the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as withdrawn

    Scenario: A game not withdrawn is answered as not withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as not withdrawn

  Rule: Each game is answered with whether it can be archived

    Scenario: A game in a block is answered as one that can be archived
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that can be archived

    Scenario: An archived game is answered as one that cannot be archived
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be archived

    Scenario: A game of a knockout's match whose winner has played on is answered as one that cannot be archived
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Final Stage"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be archived

    Scenario: The game in a knockout's next round is answered as one that can be archived
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Final Stage"
      Then the game of "Sam Someone" beating "Chris Third" is answered as one that can be archived

  Rule: Each game is answered with whether it can be withdrawn

    Scenario: A game in a block is answered as one that can be withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that can be withdrawn

    Scenario: A withdrawn game is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has withdrawn the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be withdrawn

    Scenario: A game whose loser has withdrawn is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be withdrawn

    Scenario: A game whose winner has withdrawn is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be withdrawn

    Scenario: An archived game is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be withdrawn

    Scenario: A game in a knockout is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Final Stage"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one that cannot be withdrawn

  Rule: Each game is answered with whether its players can be changed

    A correction that names other players is refused where the game is
    archived, or where it is a knockout's and its match's winner has played on,
    as archiving it would be. Which players could take its place is for the
    correction to say once they are named, so a game answered as one whose
    players can be changed may still refuse the two that are sent.

    Scenario: A game in a block is answered as one whose players can be changed
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one whose players can be changed

    Scenario: An archived game is answered as one whose players cannot be changed
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one whose players cannot be changed

    Scenario: A game of a knockout's match whose winner has played on is answered as one whose players cannot be changed
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Final Stage"
      Then the game of "Sam Someone" beating "Alex Another" is answered as one whose players cannot be changed

    Scenario: The game in a knockout's next round is answered as one whose players can be changed
      Given "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      And "organiser@example.com" has added the game of "Chris Third" beating "Pat Fourth" 26 to 20 in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Chris Third" 26 to 3 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Final Stage"
      Then the game of "Sam Someone" beating "Chris Third" is answered as one whose players can be changed

  Rule: Only a manager or a scorer of a tournament there is can list them

    Scenario: A scorer of the tournament is answered
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "scorer@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" 26 to 17 is answered

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the games of "Block A"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" lists the games of "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: A competition written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then it is refused with "GamesOfCompetition.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then it is refused with "Id.Malformed"

  Rule: An archived tournament or competition is answered as it was

    Scenario: The games of an archived competition are answered
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A (1)"
      Then the game of "Sam Someone" beating "Alex Another" 26 to 17 is answered

    Scenario: The games of a competition of an archived tournament are answered
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" 26 to 17 is answered

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the games of "Block A"
      Then it is refused with "Account.Forgotten"

  Rule: A test's game is answered with its players as their teams call them now, and the team each plays for

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And "organiser@example.com" has added the test

    Scenario: A game in a test is answered
      Given "organiser@example.com" has added the game of "Pat Player" beating "Kim Keeper" 26 to 17 in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Pat Player" beating "Kim Keeper" 26 to 17 is answered

    Scenario: A game's player in a test is answered by what their team calls them now
      Given "organiser@example.com" has added the game of "Pat Player" beating "Kim Keeper" 26 to 17 in "AUS v ENG"
      And the team looked at is "Australia"
      And the update calls the team player "Patricia Player"
      And "organiser@example.com" has updated the team's player "Pat Player"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Patricia Player" beating "Kim Keeper" 26 to 17 is answered

    Scenario: A game in a test is answered as one that can be archived
      Given "organiser@example.com" has added the game of "Pat Player" beating "Kim Keeper" 26 to 17 in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Pat Player" beating "Kim Keeper" is answered as one that can be archived

    Scenario: A game in a test is answered as one that cannot be withdrawn
      Given "organiser@example.com" has added the game of "Pat Player" beating "Kim Keeper" 26 to 17 in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Pat Player" beating "Kim Keeper" is answered as one that cannot be withdrawn

    Scenario: A test's game is answered with its winner's team
      Given "organiser@example.com" has added the game of "Kim Keeper" beating "Pat Player" 26 to 17 in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Kim Keeper" beating "Pat Player" is answered with the winner playing for "England"

    Scenario: A test's game is answered with its loser's team
      Given "organiser@example.com" has added the game of "Kim Keeper" beating "Pat Player" 26 to 17 in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" lists the games of "AUS v ENG"
      Then the game of "Kim Keeper" beating "Pat Player" is answered with the loser playing for "Australia"

  Rule: A game of a competition that is not a test is answered with its players playing for no team

    Scenario: A block's game is answered with its players playing for no team
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the game of "Sam Someone" beating "Alex Another" is answered with neither player playing for a team

  Rule: A game in an Advantage competition is answered with its hoops and targets

    A game kept as "83% (5/6)" is answered with that, as any score is, and with
    the hoops and the target it was entered as, read back from it, so that a
    correction begins on what was typed and not on a percentage.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block G"
      And "organiser@example.com" has entered the player "Alex Another" in "Block G"

    Scenario: A game is answered with its scores as they are kept
      Given "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 5 of 6 to 5 of 8 in "Block G"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block G"
      Then the first game answered is kept as "83% (5/6)" to "63% (5/8)"

    Scenario: A game is answered with the hoops and targets it was entered as
      Given "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 5 of 6 to 5 of 8 in "Block G"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block G"
      Then the first game answered has 5 of 6 to 5 of 8

  Rule: A game in any other competition is answered with no hoops and targets

    A score typed in a competition that is not Advantage that happens to look
    like a scoring fraction is the scorer's own text, and no hoops or target.

    Scenario: A game in a competition that is not Advantage is answered with no hoops and targets
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered has no hoops and targets

    Scenario: A score typed as a scoring fraction in a competition that is not Advantage is answered with no hoops and targets
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" typed as "83% (5/6)" to "63% (5/8)" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered has no hoops and targets

  Rule: A game in an Advantage competition is answered with whether its winner was declared

    So that a correction begins on what was typed: the hoops and the target as
    typed, and the winner's "w" where there was one.

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block G"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block G"
      And "organiser@example.com" has entered the player "Alex Another" in "Block G"

    Scenario: A game whose winner was declared is answered as such
      Given "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 3w of 6 to 4 of 8 in "Block G"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block G"
      Then the first game answered is kept as "50% (3/6) w" to "50% (4/8)"
      And the first game answered has 3 of 6 to 4 of 8
      And the first game answered has its winner declared

    Scenario: A game whose winner was not declared is answered as such
      Given "organiser@example.com" has added the Advantage game of "Sam Someone" beating "Alex Another" 5 of 6 to 5 of 8 in "Block G"
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block G"
      Then the first game answered does not have its winner declared
