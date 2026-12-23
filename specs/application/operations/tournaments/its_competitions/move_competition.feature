@postgres
Feature: Moving a tournament's competition up, down or to a place

  A manager of the tournament can move one of its competitions up or down a
  place among those not archived, or straight to a place among them, and the
  account they are signed in to is who moved it. The tournament and the
  competition are each named by their id, and the way to move it is up, down
  or to a place, the place counted from the first among those in use. A
  tournament there is not is refused as `MoveCompetition.NoSuchTournament`, a
  competition written as no id could be with the id's own code, a way that is
  none of them with `Request.Invalid` and `MoveCompetition.NoSuchDirection`,
  a move to a place with no place said with `Request.Invalid` and
  `MoveCompetition.NoSuchPlace`, and what the tournament refuses, a
  competition it does not have, one that is archived, a place past the last
  of those in use, or any in an archived tournament, is the tournament's to
  refuse (`domain/tournaments/tournament/move_competition`). Only the tournament's
  managers can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  Moving the first competition up or the last down, or a competition to the
  place it has, records nothing, since there is nowhere for it to go.

  A move to a place is the same command as up and down, and not one of its
  own, for the reason `move_player.feature` gives. A competition dragged on
  the Competitions tab is put where it was let go in one move, rather than
  one place at a time.

  A forgotten account moves nothing, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the block "Block B"

  Rule: A competition moved is kept in its new place

    Scenario: A competition moved up is kept first
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then the tournament's first competition is "Block B"

    Scenario: A competition moved down is kept second
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block A" down
      Then the tournament's second competition is "Block A"

    Scenario: A competition moved again is moved a place further
      Given "organiser@example.com" has added the block "Block C"
      And "organiser@example.com" has moved the competition "Block C" up
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block C" up
      Then the tournament's first competition is "Block C"

    Scenario: A competition moved up passes over an archived competition
      Given "organiser@example.com" has archived the competition "Block B"
      And "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block C" up
      Then the tournament's first competition is "Block C"

    Scenario: Moving the competition is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Moving the competition is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Moving the first competition up is not refused
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block A" up
      Then it is not refused

    Scenario: Moving the first competition up records nothing
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block A" up
      Then nothing more is recorded of the tournament

    Scenario: Moving the last competition down is not refused
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" down
      Then it is not refused

    Scenario: Moving the last competition down records nothing
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" down
      Then nothing more is recorded of the tournament

  Rule: A competition moved to a place is kept there

    Scenario: A competition moved to the first place is kept first
      Given "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block C" to the first place
      Then the tournament's first competition is "Block C"

    Scenario: The competitions passed by one moved to a place come a place later
      Given "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block C" to the first place
      Then the tournament's third competition is "Block B"

    Scenario: A competition moved to a place lower down is kept there
      Given "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block A" to the third place
      Then the tournament's third competition is "Block A"

    Scenario: A competition moved to a place passes over an archived competition
      Given "organiser@example.com" has archived the competition "Block B"
      And "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block C" to the first place
      Then the tournament's first competition is "Block C"

    Scenario: Moving a competition to a place is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" to the first place
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Moving a competition to the place it has records nothing
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" to the second place
      Then nothing more is recorded of the tournament

    Scenario: A place past the last of those in use is refused as the tournament refuses it
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block A" to the third place
      Then it is refused with "Tournament.NoSuchPlace"

  Rule: The way to move it is up, down or to a place

    Scenario: A way that is neither is refused
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" the way written
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveCompetition.NoSuchDirection"
      And that rule is about the way to move

    Scenario: A way written in capitals is refused
      Given the way to move is written as "UP"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" the way written
      Then it is refused with "Request.Invalid"

    Scenario: A way that is neither moves nothing
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" the way written
      Then nothing more is recorded of the tournament

    Scenario: A move to a place with no place said is refused
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" to no place
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveCompetition.NoSuchPlace"
      And that rule is about the place

    Scenario: A move to a place with no place said moves nothing
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" to no place
      Then nothing more is recorded of the tournament

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Moving an archived competition is refused as the tournament refuses it
      Given "organiser@example.com" has archived the competition "Block B"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B (1)" up
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Moving a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: Moving a competition in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then it is refused with "Tournament.Archived"

  Rule: Only a competition named by its id, in a tournament there is, can be moved

    Scenario: Moving a competition in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then it is refused with "MoveCompetition.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the competition "Block B" up
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves the competition "Block B" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the competition "Block B" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" moves the competition "Block B" up
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account moves nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account moves the competition "Block B" up
      Then it is refused with "Account.Forgotten"
