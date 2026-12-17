@postgres
Feature: Changing what a competition's player carries forward

  A manager of the tournament gives a player in one of its competitions what
  they carry forward into it
  (`domain/tournaments/competition/change_carry_forward`), and the account
  they are signed in to is who did. The tournament, the competition and the
  player are each named by their id. The carry forward says all seven counts
  again, so a count left out is taken away. Each count is asked its own rules
  on the way in, and one that breaks a rule is refused with `Request.Invalid`
  and every rule broken, each about the count it is about. Giving a player
  the carry forward they already have records nothing.

  Whether the competition has standings is the competition's to say, and it
  says so as the tournament tells it what kind of competition it is: a
  knockout is refused with `Competition.NoStandings`. A withdrawn player, and
  a player the competition does not have, are the competition's to refuse.

  It is asked of the tournament first, as withdrawing a player is
  (`withdraw_player.feature`): only a manager can, anybody else, a scorer
  among them, being refused with `Tournament.NotAManager`; an archived
  tournament is refused with `Tournament.Archived`, a competition the
  tournament does not have with `Tournament.NoSuchCompetition` and an
  archived one with `Tournament.CompetitionArchived`; a tournament there is
  not as `ChangeCarryForward.NoSuchTournament`; and a forgotten account with
  `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"

  Rule: A sound carry forward is kept

    Scenario: The player carries forward what they were given
      Given the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries forward match wins of 3

    Scenario Outline: Each count is carried forward as it was given
      Given the carry forward is to have <count> of 4
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries forward <count> of 4

      Examples:
        | count         |
        | match losses  |
        | game wins     |
        | game losses   |
        | hoops for     |
        | hoops against |
        | net SF%       |

    Scenario: Net SF% below 0 is carried forward as it was given
      Given the carry forward is to have net SF% of -30
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries forward net SF% of -30

    Scenario: A count left out is taken away
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" a carry forward of match wins of 3
      And the carry forward is to have game wins of 7
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries forward nothing in match wins

    Scenario: The count sent in place of another is kept
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" a carry forward of match wins of 3
      And the carry forward is to have game wins of 7
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries forward game wins of 7

    Scenario: Changing the carry forward is recorded as done by whoever asked
      Given the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Changing the carry forward is recorded as happening when it was asked for
      Given the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Giving the carry forward the player already has records nothing
      Given "organiser@example.com" has given the player "Sam Someone" in "Block A" a carry forward of match wins of 3
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then nothing more is recorded of the competition "Block A"

  Rule: Each count must break none of its own rules

    Scenario Outline: A count that breaks a rule is refused for it
      Given the carry forward is to have <count> of <number>
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the carry forward's <count>

      Examples:
        | count         | number | code                              |
        | match wins    | -1     | CarryForward.MatchWinsBelowZero   |
        | hoops against | 1.5    | CarryForward.HoopsAgainstNotWhole |
        | net SF%       | 1.5    | CarryForward.NetSfNotWhole        |

    Scenario: Every count that breaks a rule is told of
      Given the carry forward is to have match wins of -1
      And the carry forward is to have game losses of 2.5
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CarryForward.MatchWinsBelowZero"
      And the next rule broken is "CarryForward.GameLossesNotWhole"
      And no other rule is broken

    Scenario: A carry forward that breaks a rule is not kept
      Given the carry forward is to have match wins of -1
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then the player "Sam Someone" in "Block A" carries nothing forward

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A player in a knockout is refused as the competition refuses them
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Final Stage"
      Then it is refused with "Competition.NoStandings"

    Scenario: A withdrawn player is refused as the player refuses them
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "CompetitionPlayer.Withdrawn"

    Scenario: A player the competition does not have is refused as the competition refuses them
      Given the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of a player the competition "Block A" does not have
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A player written as no id could be is refused
      Given the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player written as "competition-player/nothing" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, can have this done

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "organiser@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "ChangeCarryForward.NoSuchTournament"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "someone@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the carry forward is to have match wins of 3
      When the reader signed in to the account for "scorer@example.com" changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account does nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      And the carry forward is to have match wins of 3
      When the reader signed in to that account changes the carry forward of the player "Sam Someone" in "Block A"
      Then it is refused with "Account.Forgotten"
