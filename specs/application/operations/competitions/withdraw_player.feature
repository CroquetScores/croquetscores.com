@postgres
Feature: Withdrawing a competition's player, and reversing it

  A manager of the tournament withdraws a player who will play no more of a
  competition, and reverses the withdrawal of one who will, and the account
  they are signed in to is who did. The tournament, the competition and the
  player are each named by their id. A player withdrawn is put last, and keeps
  that place when their withdrawal is reversed
  (`domain/tournaments/competition/withdraw_player`), but for a knockout,
  where they keep their place in the draw, as the tournament says it is one.
  Withdrawing one who has withdrawn, or reversing the withdrawal of one who
  has not, records nothing. A player the competition does not have is the
  competition's to refuse, and so is a reversal that would leave a knockout
  with a game that counts in none of its matches.

  It is asked of the tournament first, as entering a player is
  (`enter_player.feature`): only a manager can, anybody else, a scorer among
  them, being refused with `Tournament.NotAManager`; an archived tournament is
  refused with `Tournament.Archived`, a competition the tournament does not
  have with `Tournament.NoSuchCompetition` and an archived one with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `WithdrawPlayer.NoSuchTournament` or `ReverseWithdrawal.NoSuchTournament`;
  and a forgotten account with `Account.Forgotten`.

  Reversing a withdrawal is specified here, beside withdrawing, as the
  TypeScript specified it, since each is the other undone; its handler is
  `reverse_withdrawal.rs`.

  Games are not yet operations of their own, so the scenarios make them as
  the tournament's manager would. They run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A"

  Rule: A player withdrawn is kept withdrawn, and last

    Scenario: The player withdrawn has withdrawn
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" has withdrawn

    Scenario: The player withdrawn comes after the players still playing
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then the first player of "Block A" is "Alex Another"

    Scenario: A player withdrawn from a knockout keeps their place in the draw
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Final Stage"
      Then the first player of "Final Stage" is "Sam Someone"

    Scenario: Withdrawing the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Withdrawing the player is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Withdrawing a withdrawn player records nothing
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then nothing more is recorded of the competition "Block A"

  Rule: A withdrawal reversed is kept reversed

    Scenario: The player whose withdrawal is reversed has not withdrawn
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" has not withdrawn

    Scenario: The player whose withdrawal is reversed keeps their place last
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then the first player of "Block A" is "Alex Another"

    Scenario: Reversing the withdrawal is recorded as done by whoever asked
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Reversing the withdrawal is recorded as happening when it was asked for
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: A player whose withdrawal from a knockout is reversed keeps their place in the draw
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Final Stage"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Final Stage"
      Then the first player of "Final Stage" is "Sam Someone"

    Scenario: Reversing the withdrawal of a player who has not withdrawn records nothing
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then nothing more is recorded of the competition "Block A"

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A player the competition does not have is refused as the competition refuses them
      When the reader signed in to the account for "organiser@example.com" withdraws a player the competition "Block A" does not have
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: Reversing the withdrawal of a player the competition does not have is refused
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of a player the competition "Block A" does not have
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A player written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" withdraws the player written as "competition-player/nothing" in "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: Reversing the withdrawal of a player written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player written as "competition-player/nothing" in "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A reversal that would leave a knockout's game counting in no match is refused
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered the player "Pat Player" in "Final Stage"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Final Stage"
      And the competition looked at is "Final Stage"
      And "Chris Third" has beaten "Pat Player" in the competition
      And "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Alex Another" in "Final Stage"
      Then it is refused with "Competition.WinnerHasPlayedOn"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, can have this done

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "WithdrawPlayer.NoSuchTournament"

    Scenario: A tournament there is not is refused a reversal
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "ReverseWithdrawal.NoSuchTournament"

    Scenario: A competition the tournament does not have is refused a reversal
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived tournament is refused a reversal
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived competition is refused a reversal
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament is refused a reversal
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused a reversal
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account does nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account withdraws the player "Sam Someone" in "Block A"
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account is refused a reversal
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account reverses the withdrawal of the player "Sam Someone" in "Block A"
      Then it is refused with "Account.Forgotten"
