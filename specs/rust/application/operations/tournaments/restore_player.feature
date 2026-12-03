@postgres
Feature: Restoring a tournament's archived player

  A manager of the tournament can restore a tournament's archived player, and
  the account they are signed in to is who restored them. The tournament and
  the player are each named by their id. A tournament there is not is refused
  as `RestorePlayer.NoSuchTournament`, and a player the tournament does not
  have is the tournament's to refuse, as is a tournament that is archived. A
  player written as no tournament player's id could be is refused with the
  id's own code. Restoring a player who is not archived records nothing. Only the tournament's managers can: anybody else, a scorer
  among them, is refused with `Tournament.NotAManager`
  (`only_managers.feature`).

  Archiving the player removed them from every competition they were in
  (`archive_player.feature`), and nothing was kept of the places they had, so
  restoring them does not put them back: they are entered again as anybody
  is.

  A forgotten account restores nobody, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"

  Rule: A player restored is kept not archived

    Scenario: The player is kept not archived
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then the tournament's player "Sam Someone" is not archived

    Scenario: Restoring the player is recorded as done by whoever asked
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Restoring the player is the tournament's one event
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then one thing more is recorded of the tournament

    Scenario: Restoring a player who is not archived records nothing
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: A player restored is not put back in the competitions they were removed from

    Scenario: A restored player is not in a competition they were in before being archived
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then the competition "Block A" does not have the player "Sam Someone"

  Rule: Only a player there is, in a tournament there is, can be restored

    Scenario: Restoring a player the tournament does not have is refused as the tournament refuses it
      Given the player asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the player asked about
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: Restoring a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the player asked about
      Then it is refused with "RestorePlayer.NoSuchTournament"

    Scenario: A player written as another kind of id is refused
      Given the player asked about is written as "player/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the player asked about
      Then it is refused with "Id.WrongKind"

  Rule: An archived tournament is refused as the tournament refuses it

    Scenario: Restoring a player in an archived tournament is refused
      Given "organiser@example.com" has archived the player "Sam Someone"
      And the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" restores the player "Sam Someone"
      Then it is refused with "Tournament.Archived"

  Rule: Only a manager of the tournament can ask for this

    Background:
      Given "organiser@example.com" has archived the player "Sam Someone"

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" restores the player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: The player stays archived for a reader who is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the player "Sam Someone"
      Then the tournament's player "Sam Someone" is archived

  Rule: A forgotten account restores nobody

    Scenario: A forgotten account is refused
      Given "organiser@example.com" has archived the player "Sam Someone"
      And the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the player "Sam Someone"
      Then it is refused with "Account.Forgotten"
