@postgres
Feature: Removing a competition's player

  A manager of the tournament removes a player entered in a competition by
  mistake, and the account they are signed in to is who removed them. The
  tournament, the competition and the player are each named by their id. A
  player removed is gone, and can be entered again
  (`domain/tournaments/competition/remove_player`). What the competition
  refuses, a player it does not have, one who has withdrawn, one who has
  games in use, or anybody in a knockout that has a game, is the
  competition's to refuse. A player whose only games are archived is removed,
  and their archived games go with them. The tournament says what kind of
  competition it is.

  A bye has the id whose every digit is 0, as every bye does, so it is named
  by that id and its order in the competition. A bye named with no order is
  one the competition does not have.

  It is asked of the tournament first, as entering a player is
  (`enter_player.feature`): only a manager can, anybody else, a scorer among
  them, being refused with `Tournament.NotAManager`; an archived tournament is
  refused with `Tournament.Archived`, a competition the tournament does not
  have with `Tournament.NoSuchCompetition` and an archived one with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `RemovePlayer.NoSuchTournament`; and a forgotten account with
  `Account.Forgotten`.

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

  Rule: A player removed is no longer in the competition

    Scenario: The player removed is not one of the competition's players
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: The other players stay
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the competition "Block A" has the player "Alex Another"

    Scenario: The player removed can be entered again
      Given "organiser@example.com" has removed the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the competition "Block A" has the player "Sam Someone"

    Scenario: A player whose only game is archived is removed
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: The archived game of a player removed goes with them
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the competition "Block A" has no games

    Scenario: Removing the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Removing the player is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Removing the player records nothing of the tournament
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then nothing more is recorded of the tournament

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A withdrawn player is refused as the competition refuses them
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "CompetitionPlayer.Withdrawn"

    Scenario: A player with games is refused as the competition refuses them
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "CompetitionPlayer.HasGames"

    Scenario: A player refused is not removed
      Given the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then the competition "Block A" has the player "Sam Someone"

    Scenario: A player in a knockout with a game is refused as the competition refuses them
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the competition looked at is "Final Stage"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" removes the player "Chris Third" in "Final Stage"
      Then it is refused with "Competition.DrawFixed"

    Scenario Outline: Either player of a knockout whose only game is archived is removed
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final"
      And "organiser@example.com" has entered the player "Alex Another" in "Final"
      And the competition looked at is "Final"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" removes the player "<player>" in "Final"
      Then the competition "Final" does not have the player "<player>"

      Examples:
        | player       |
        | Sam Someone  |
        | Alex Another |

    Scenario: A player the competition does not have is refused as the competition refuses them
      When the reader signed in to the account for "organiser@example.com" removes a player the competition "Block A" does not have
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A player written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" removes the player written as "competition-player/nothing" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A bye is removed by its place in the order

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"

    Scenario: A bye removed is no longer in the competition
      When the reader signed in to the account for "organiser@example.com" removes the bye in the second place of "Final Stage"
      Then the competition "Final Stage" has 0 byes

    Scenario: The players stay when a bye is removed
      When the reader signed in to the account for "organiser@example.com" removes the bye in the second place of "Final Stage"
      Then the competition "Final Stage" has the player "Sam Someone"

    Scenario: A bye at an order the competition does not have is refused
      When the reader signed in to the account for "organiser@example.com" removes the bye with the order 15000 in "Final Stage"
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A bye in a knockout with a game is refused as the competition refuses it
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And the competition looked at is "Final Stage"
      And "Alex Another" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" removes the bye in the second place of "Final Stage"
      Then it is refused with "Competition.DrawFixed"

    Scenario: A bye named with no order is refused
      When the reader signed in to the account for "organiser@example.com" removes a bye with no order in "Final Stage"
      Then it is refused with "Competition.NoSuchPlayer"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, can have this done

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "RemovePlayer.NoSuchTournament"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" removes the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account does nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account removes the player "Sam Someone" in "Block A"
      Then it is refused with "Account.Forgotten"
