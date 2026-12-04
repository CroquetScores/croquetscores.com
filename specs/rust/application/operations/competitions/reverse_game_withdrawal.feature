@postgres
Feature: Reversing the withdrawal of a score

  A manager or a scorer of the tournament reverses the withdrawal of a score,
  whoever withdrew it, since a score is the tournament's and not the scorer's,
  and the account they are signed in to is who reversed it. The tournament,
  the competition and the game are each named by their ids. The game then
  counts again, where it could be added now (the competition's
  `withdraw_game.feature`).
  Reversing the withdrawal of one that is not withdrawn records nothing. What
  the competition refuses (a game it does not have, a game of a knockout or a
  test, an archived game, a game whose players have played their match again
  without it, or one of whose players has withdrawn) is the competition's to
  refuse. The block is the best of 3, so that its match can be decided without
  the game withdrawn.

  It is asked of the tournament first, as withdrawing the score is
  (`withdraw_game.feature`): only a manager or a scorer can, anybody else
  being refused with `Tournament.NotAManagerOrScorer`; an archived tournament
  is refused with `Tournament.Archived`, a competition the tournament does not
  have with `Tournament.NoSuchCompetition` and an archived one with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `ReverseGameWithdrawal.NoSuchTournament`; an id written as no id could be
  with `Id.Malformed`; and a forgotten account with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And the block is to be the best of 3
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A"
    And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
    And "organiser@example.com" has withdrawn the game of "Sam Someone" beating "Alex Another" in "Block A"

  Rule: A score whose withdrawal is reversed counts again

    Scenario: The score whose withdrawal is reversed is not withdrawn
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then the game of "Sam Someone" beating "Alex Another" in "Block A" is not withdrawn

    Scenario: A scorer of the tournament reverses the withdrawal of a score
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then the game of "Sam Someone" beating "Alex Another" in "Block A" is not withdrawn

    Scenario: Reversing a withdrawal another made is recorded as done by whoever asked
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "scorer@example.com"

    Scenario: A reversing is recorded at the moment it was asked for
      Given the moment "2026-09-27T09:30:00Z"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-27T09:30:00.000Z"

    Scenario: Reversing the withdrawal of a score not withdrawn records nothing
      Given "organiser@example.com" has reversed the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then nothing more is recorded of the competition "Block A"

    Scenario: A score whose withdrawal is reversed decides its match again
      Given "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 10 in "Block A"
      And "organiser@example.com" has reversed the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the game of "Alex Another" beating "Sam Someone" 26 to 20 in "Block A"
      Then it is refused with "Competition.MatchDecided"

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A score the competition does not have is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of a game "Block A" does not have
      Then it is refused with "Competition.NoSuchGame"

    Scenario: A game written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game written as "game/nothing" in "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A score of a knockout is refused as the competition refuses it
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Pat Fourth"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage"
      And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Final Stage"
      Then it is refused with "Competition.NotABlockOrSwiss"

    Scenario: An archived score is refused as the competition refuses it
      Given "organiser@example.com" has archived the game of "Sam Someone" beating "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Game.Archived"

    Scenario: A score of a player who has withdrawn is refused as the competition refuses it
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "CompetitionPlayer.Withdrawn"

    Scenario: A score refused as the competition refuses it stays withdrawn
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then the game of "Sam Someone" beating "Alex Another" in "Block A" is withdrawn

    Scenario: A score of a match decided without it since is refused as the competition refuses it
      Given "organiser@example.com" has added the game of "Alex Another" beating "Sam Someone" 26 to 20 in "Block A"
      And "organiser@example.com" has added the game of "Alex Another" beating "Sam Someone" 26 to 5 in "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Competition.MatchDecided"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, has the withdrawal of a score reversed

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: A competition written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before the competition is looked for
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "ReverseGameWithdrawal.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager or a scorer of the tournament can ask for this

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in the tournament is refused before the tournament is asked whether it is archived
      Given "someone@example.com" has an account, confirmed
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account reverses nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account reverses the withdrawal of the game of "Sam Someone" beating "Alex Another" in "Block A"
      Then it is refused with "Account.Forgotten"
