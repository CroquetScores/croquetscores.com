@postgres
Feature: Moving a competition's player up, down or to a place

  A manager of the tournament moves one of a competition's players up or down
  a place, or straight to a place, and the account they are signed in to is
  who moved them. The tournament, the competition and the player are each
  named by their id, and the way to move is up, down or to a place, the
  place counted from the first. A way that is none of them is refused with
  `Request.Invalid` and `MoveCompetitionPlayer.NoSuchDirection`, and a move
  to a place with no place said with `Request.Invalid` and
  `MoveCompetitionPlayer.NoSuchPlace`. What the competition refuses, a player
  it does not have, one who has withdrawn, a place past the last, or anybody
  in a knockout that has a game, is the competition's to refuse
  (`domain/tournaments/competition/move_player`). The tournament says what
  kind of competition it is. Moving the first up or the last down, or a
  player to the place they have, records nothing, since there is nowhere for
  them to go.

  A move to a place is the same command as up and down, and not one of its
  own, since it is worked out the same way and refused for the same things:
  a second command would be a second handler and validator doing what this
  one does. An app that makes a draw of its own puts a player or a bye
  straight into the place it means, rather than one place at a time.

  It is called moving a competition's player, rather than moving a player, so
  that it is not taken for moving a tournament's player, which puts the player
  in the tournament's order and not in a competition's.

  A bye has the id whose every digit is 0, as every bye does, so it is named
  by that id and its order in the competition. A bye named with no order is
  one the competition does not have.

  It is asked of the tournament first, as entering a player is
  (`enter_player.feature`): only a manager can, anybody else, a scorer among
  them, being refused with `Tournament.NotAManager`; an archived tournament is
  refused with `Tournament.Archived`, a competition the tournament does not
  have with `Tournament.NoSuchCompetition` and an archived one with
  `Tournament.CompetitionArchived`; a tournament there is not as
  `MoveCompetitionPlayer.NoSuchTournament`; and a forgotten account with
  `Account.Forgotten`.

  Withdrawing a competition's players, and games, are not yet operations of
  their own, so the scenarios make them as the tournament's manager would.
  They run against Postgres, with the application's event store and read
  models.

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

  Rule: A player moved is kept in their new place

    Scenario: A player moved up is kept first
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" up
      Then the first player of "Block A" is "Alex Another"

    Scenario: A player moved down is kept second
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" down
      Then the first player of "Block A" is "Alex Another"

    Scenario: Moving the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" up
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Moving the player is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" up
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Moving the first player up records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" up
      Then nothing more is recorded of the competition "Block A"

    Scenario: Moving the last player down records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" down
      Then nothing more is recorded of the competition "Block A"

    Scenario: Moving the player records nothing of the tournament
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" up
      Then nothing more is recorded of the tournament

  Rule: A player or a bye moved to a place is kept there

    Scenario: A player moved to the first place is kept first
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" in "Block A" to the first place
      Then the first player of "Block A" is "Chris Third"

    Scenario: A bye moved to the first place is kept first
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" moves the bye in the second place of "Final Stage" to the first place
      Then the first player of "Final Stage" is a bye

    Scenario: Moving a player to the place they have records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" to the second place
      Then nothing more is recorded of the competition "Block A"

    Scenario: A place past the last is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" to the third place
      Then it is refused with "Competition.NoSuchPlace"

  Rule: The way to move is up, down or to a place

    Scenario: A way that is neither is refused
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" the way written
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveCompetitionPlayer.NoSuchDirection"
      And that rule is about the way to move
      And no other rule is broken

    Scenario: A way written in capitals is refused
      Given the way to move is written as "UP"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" the way written
      Then the first rule broken is "MoveCompetitionPlayer.NoSuchDirection"

    Scenario: A move to a place with no place said is refused
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" to no place
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveCompetitionPlayer.NoSuchPlace"
      And no other rule is broken

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A player in a knockout with a game is refused as the competition refuses them
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the competition looked at is "Final Stage"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" in "Final Stage" up
      Then it is refused with "Competition.DrawFixed"

    Scenario: A withdrawn player is refused as the competition refuses them
      Given the competition looked at is "Block A"
      And "Alex Another" has withdrawn from the competition
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" in "Block A" up
      Then it is refused with "CompetitionPlayer.Withdrawn"

    Scenario: A player the competition does not have is refused as the competition refuses them
      When the reader signed in to the account for "organiser@example.com" moves a player the competition "Block A" does not have up
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A player written as no id could be is refused
      When the reader signed in to the account for "organiser@example.com" moves the player written as "competition-player/nothing" in "Block A" up
      Then it is refused with "Id.Malformed"

  Rule: A bye is moved by its place in the order

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"

    Scenario: A bye moved up comes before the player above it
      When the reader signed in to the account for "organiser@example.com" moves the bye in the second place of "Final Stage" up
      Then the first player of "Final Stage" is a bye

    Scenario: A bye no longer at that place is refused
      When the reader signed in to the account for "organiser@example.com" moves the bye with the order 15000 in "Final Stage" up
      Then it is refused with "Competition.NoSuchPlayer"

    Scenario: A bye named with no order is refused
      When the reader signed in to the account for "organiser@example.com" moves a bye with no order in "Final Stage" up
      Then it is refused with "Competition.NoSuchPlayer"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, can have this done

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" up
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A (1)" up
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" up
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" in "Block A" up
      Then it is refused with "MoveCompetitionPlayer.NoSuchTournament"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves the player "Sam Someone" in "Block A" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the player "Sam Someone" in "Block A" up
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account does nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account moves the player "Sam Someone" in "Block A" up
      Then it is refused with "Account.Forgotten"
