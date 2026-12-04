@postgres
Feature: Moving a tournament's player up or down

  A manager of the tournament can move one of its players up or down a place,
  and the account they are signed in to is who moved them. The tournament and
  the player are each named by their id, and the way to move them is up or
  down. A tournament there is not is refused as `MovePlayer.NoSuchTournament`,
  a way that is neither up nor down is refused with `Request.Invalid` and
  `MovePlayer.NoSuchDirection`, and what the tournament refuses, a player it
  does not have, one who is archived, or any in an archived tournament, is the
  tournament's to refuse (`domain/tournaments/tournament/move_player`). Only
  the tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A player is moved among those not archived, so one moved up passes over an
  archived player on the way. Moving the first player up or the last down
  records nothing, since there is nowhere for them to go.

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

  Rule: A player moved in the tournament keeps their place in a competition they are in

    Scenario: A player moved in the tournament is not moved in a competition
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" moves the player "Alex Another" up
      Then the first player of "Block A" is "Sam Someone"

  Rule: The way to move them is up or down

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
