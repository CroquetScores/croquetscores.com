@postgres
Feature: Moving a test's score up or down

  A manager or a scorer of the tournament moves the score of one of a test's
  games up or down a place, to list the test's scores as they were played,
  and the account they are signed in to is who moved it. The tournament, the
  test and the game are each named by their ids, and the way to move it is up
  or down; a way that is neither is refused with `Request.Invalid` and
  `MoveGame.NoSuchDirection`. The game swaps places with the game in use next
  to it (the competition's `move_game.feature`), and moving the first up or
  the last down records nothing. What the competition refuses (a game it does
  not have, an archived game, or a game of a competition that is not a test)
  is the competition's to refuse.

  It is asked of the tournament first, as withdrawing a score is
  (`withdraw_game.feature`): only a manager or a scorer can, since listing the
  scores as they were played is part of entering them, anybody else being
  refused with `Tournament.NotAManagerOrScorer`; an archived tournament is
  refused with `Tournament.Archived`, a competition the tournament does not
  have with `Tournament.NoSuchCompetition` and an archived test with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `MoveGame.NoSuchTournament`; an id written as no id could be with
  `Id.Malformed`; and a forgotten account with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Pat Player" to the team
    And "organiser@example.com" has added the player "Jo Jones" to the team
    And "organiser@example.com" has added the team "England"
    And "organiser@example.com" has added the player "Kim Keeper" to the team
    And "organiser@example.com" has added the player "Lee Lowe" to the team
    And the test is to be expected to have 21 matches
    And "organiser@example.com" has added the test
    And "organiser@example.com" has added the game of "Pat Player" beating "Kim Keeper" 26 to 17 in "AUS v ENG"
    And "organiser@example.com" has added the game of "Jo Jones" beating "Lee Lowe" 26 to 3 in "AUS v ENG"

  Rule: A score moved is kept in its new place

    Scenario: A score moved up is kept first
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then the first game of "AUS v ENG" is of "Jo Jones" beating "Lee Lowe"

    Scenario: A score moved down is kept second
      When the reader signed in to the account for "organiser@example.com" moves the game of "Pat Player" beating "Kim Keeper" in "AUS v ENG" down
      Then the second game of "AUS v ENG" is of "Pat Player" beating "Kim Keeper"

    Scenario: A scorer of the tournament moves a score
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then the first game of "AUS v ENG" is of "Jo Jones" beating "Lee Lowe"

    Scenario: Moving a score another entered is recorded as done by whoever asked
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then the last thing the competition "AUS v ENG" recorded was caused by the account for "scorer@example.com"

    Scenario: A moving is recorded at the moment it was asked for
      Given the moment "2026-09-27T09:30:00Z"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then the last thing the competition "AUS v ENG" recorded happened at "2026-09-27T09:30:00.000Z"

    Scenario: Moving the first score up is not refused
      When the reader signed in to the account for "organiser@example.com" moves the game of "Pat Player" beating "Kim Keeper" in "AUS v ENG" up
      Then it is not refused

    Scenario: Moving the first score up records nothing
      When the reader signed in to the account for "organiser@example.com" moves the game of "Pat Player" beating "Kim Keeper" in "AUS v ENG" up
      Then nothing more is recorded of the competition "AUS v ENG"

    Scenario: Moving the last score down is not refused
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" down
      Then it is not refused

    Scenario: Moving the last score down records nothing
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" down
      Then nothing more is recorded of the competition "AUS v ENG"

  Rule: The way to move it is up or down

    Scenario: A way that is neither is refused
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" the way written
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveGame.NoSuchDirection"
      And that rule is about the way to move
      And no other rule is broken

    Scenario: A way written in capitals is refused
      Given the way to move is written as "UP"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" the way written
      Then the first rule broken is "MoveGame.NoSuchDirection"

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A score the test does not have is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" moves a game "AUS v ENG" does not have up
      Then it is refused with "Competition.NoSuchGame"

    Scenario: A game written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" moves the game written as "game/nothing" in "AUS v ENG" up
      Then it is refused with "Id.Malformed"

    Scenario: An archived score is refused as the game refuses it
      Given "organiser@example.com" has archived the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Game.Archived"

    Scenario: An archived score refused stays where it was
      Given "organiser@example.com" has archived the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then the first game of "AUS v ENG" is of "Pat Player" beating "Kim Keeper"

    Scenario: A score of a competition that is not a test is refused as the competition refuses it
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Sam Someone" beating "Alex Another" in "Block A" up
      Then it is refused with "Competition.NotATest"

  Rule: Only a test there is, and one not archived, in a tournament there is and not archived, has a score moved

    A test with a match started is not archived, so the scenario that
    archives one archives its games first.

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: A competition written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Id.Malformed"

    Scenario: An archived test is refused
      Given "organiser@example.com" has archived the game of "Pat Player" beating "Kim Keeper" in "AUS v ENG"
      And "organiser@example.com" has archived the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG"
      And "organiser@example.com" has archived the competition "AUS v ENG"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG (1)" up
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before the competition is looked for
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "MoveGame.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Id.Malformed"

  Rule: Only a manager or a scorer of the tournament can ask for this

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in the tournament is refused before the tournament is asked whether it is archived
      Given "someone@example.com" has an account, confirmed
      And "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "someone@example.com" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account moves nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account moves the game of "Jo Jones" beating "Lee Lowe" in "AUS v ENG" up
      Then it is refused with "Account.Forgotten"
