@postgres
Feature: Moving a tournament's player up, down or to a place

  A manager of the tournament can move one of its players up or down a place,
  or straight to a place, and the account they are signed in to is who moved
  them. The tournament and the player are each named by their id, and the way
  to move them is up, down or to a place, the place counted from the first
  among those in use. A tournament there is not is refused as
  `MovePlayer.NoSuchTournament`, a way that is none of them is refused with
  `Request.Invalid` and `MovePlayer.NoSuchDirection`, and a move to a place
  with no place said with `Request.Invalid` and `MovePlayer.NoSuchPlace`.
  What the tournament refuses, a player it does not have, one who is
  archived, a place past the last of those in use, or any in an archived
  tournament, is the tournament's to refuse
  (`domain/tournaments/tournament/move_player`). Only
  the tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A player is moved among those not archived, so one moved up passes over an
  archived player on the way. Moving the first player up or the last down,
  or a player to the place they have, records nothing, since there is
  nowhere for them to go.

  A move to a place is the same command as up and down, and not one of its
  own, as it is for a competition's player (`move_competition_player.feature`):
  it is worked out the same way and refused for the same things, and a
  second command would be a second handler and validator doing what this one
  does. A player dragged on the Players tab is put where they were let go in
  one move, rather than one place at a time.

  A player moved in the tournament is not moved in the competitions they are
  already in: each competition's order is its own once its players are in it.
  The tournament's order is where a competition's starts, and a player entered
  after being moved is entered in the place they were moved to
  (`operations/competitions/enter_player.feature`).

  A forgotten account moves nobody, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"

  Rule: A player moved is kept in their new place

    Scenario: A player moved up is kept first
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the tournament's first player is "Alex Another"

    Scenario: The player passed by one moved up is kept second
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the tournament's second player is "Sam Someone"

    Scenario: A player moved down is kept second
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" down
      Then the tournament's second player is "Sam Someone"

    Scenario: Moving the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Moving the player is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: A player moved up passes over an archived player
      Given "organiser@example.com" has archived the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" up
      Then the tournament's first player is "Chris Third"

    Scenario: A player moved twice is kept where the second move put them
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has moved the player "Chris Third" up
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" up
      Then the tournament's first player is "Chris Third"

    Scenario: A player moved down twice is kept last
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has moved the player "Sam Someone" down
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" down
      Then the tournament's third player is "Sam Someone"

    Scenario: Moving the first player up is not refused
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" up
      Then it is not refused

    Scenario: Moving the first player up records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" up
      Then nothing more is recorded of the tournament

    Scenario: Moving the last player down is not refused
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" down
      Then it is not refused

    Scenario: Moving the last player down records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" down
      Then nothing more is recorded of the tournament

  Rule: A player moved to a place is kept there

    Scenario: A player moved to the first place is kept first
      Given "organiser@example.com" has added the player "Chris Third"
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" to the first place
      Then the tournament's first player is "Chris Third"

    Scenario: The players passed by one moved to a place come a place later
      Given "organiser@example.com" has added the player "Chris Third"
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" to the first place
      Then the tournament's third player is "Alex Another"

    Scenario: A player moved to a place lower down is kept there
      Given "organiser@example.com" has added the player "Chris Third"
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" to the third place
      Then the tournament's third player is "Sam Someone"

    Scenario: A player moved to a place passes over an archived player
      Given "organiser@example.com" has archived the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      When the reader signed in to the account for "organiser@example.com" moves the player "Chris Third" to the first place
      Then the tournament's first player is "Chris Third"

    Scenario: Moving a player to a place is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" to the first place
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Moving a player to the place they have records nothing
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" to the second place
      Then nothing more is recorded of the tournament

    Scenario: A place past the last of those in use is refused as the tournament refuses it
      When the reader signed in to the account for "organiser@example.com" moves the player "Sam Someone" to the third place
      Then it is refused with "Tournament.NoSuchPlace"

  Rule: A player moved in the tournament keeps their place in a competition they are in

    Scenario: A player moved in the tournament is not moved in a competition
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the first player of "Block A" is "Sam Someone"

  Rule: The way to move them is up, down or to a place

    Scenario: A way that is neither is refused
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" the way written
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MovePlayer.NoSuchDirection"
      And that rule is about the way to move
      And no other rule is broken

    Scenario: A way written in capitals is refused
      Given the way to move is written as "UP"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" the way written
      Then it is refused with "Request.Invalid"

    Scenario: A way that is neither moves nobody
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" the way written
      Then nothing more is recorded of the tournament

    Scenario: A move to a place with no place said is refused
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" to no place
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MovePlayer.NoSuchPlace"
      And that rule is about the place
      And no other rule is broken

    Scenario: A move to a place with no place said moves nobody
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" to no place
      Then nothing more is recorded of the tournament

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Moving an archived player is refused as the tournament refuses it
      Given "organiser@example.com" has archived the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "TournamentPlayer.Archived"

    Scenario: Moving a player the tournament does not have is refused as the tournament refuses it
      Given the player asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: Moving a player in an archived tournament is refused as the tournament refuses it
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "Tournament.Archived"

    Scenario: A player the tournament refuses to move is left where they were
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the tournament's second player is "Alex Another"

  Rule: Only a player named by their id, in a tournament there is, can be moved

    Scenario: Moving a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "MovePlayer.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no id could be is refused
      Given the player asked about is written as "tournament-player/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "Id.Malformed"

    Scenario: A player written as another kind of id is refused
      Given the player asked about is written as "player/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then it is refused with "Id.WrongKind"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves the player "Alex Another" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the player "Alex Another" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" moves the player "Alex Another" up
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account moves nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account moves the player "Alex Another" up
      Then it is refused with "Account.Forgotten"
