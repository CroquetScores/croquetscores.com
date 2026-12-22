@postgres
Feature: Archiving a tournament's player

  A manager of the tournament can archive a tournament's player, and the
  account they are signed in to is who archived them. The tournament and the
  player are each named by their id. A tournament there is not is refused as
  `ArchivePlayer.NoSuchTournament`, and a player the tournament does not have
  is the tournament's to refuse. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`
  (`only_managers.feature`).

  A player who has played any games in use, in any of the tournament's
  competitions, archived competitions among them, cannot be archived, and
  whether they have is not the tournament's to know (the domain's
  `archive_player.feature`). The application asks its games (`games.feature`),
  which are the games its competitions keep. An archived game counts for
  nothing, so a player whose only games are archived is archived, and removed
  from each competition with those games (`remove_archived_player.feature`).
  Archiving a player who is archived records nothing.

  A player archived is in no competition, so archiving one removes them from
  every competition they are in, archived competitions among them, and
  withdrawn or not (`remove_archived_player.feature`). Each competition records
  the removal as done by whoever archived the player. Archiving the player
  and every removal are one command, so they are kept in the one transaction
  (`docs/SETUP.md`): all of them are kept, or none is, and a player is never
  archived while still in a competition, nor removed from one while not
  archived. A player the tournament refuses to archive is left in every
  competition they are in, and a player one of the competitions refuses to
  remove is not archived. A knockout that has a game in use has its draw
  fixed (`add_game.feature`), so a player in one cannot be archived; they can
  be withdrawn from it instead. Nothing is kept of the places they had:
  restoring the player does not put them back (`restore_player.feature`). The
  tab asks the manager first, naming the competitions (`players_tab.feature`);
  the application does not, since what it is asked it has been asked.

  A forgotten account archives nobody, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"

  Rule: A player who has played no games is kept archived

    Scenario: The player is kept archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the tournament's player "Sam Someone" is archived

    Scenario: The tournament's other players are not archived
      Given "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the tournament's player "Alex Another" is not archived

    Scenario: Archiving the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Archiving an archived player records nothing
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: A player archived is removed from every competition they are in

    Background:
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Alex Another"

    Scenario: A player archived is removed from a competition they are in
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: A player archived is removed from each competition they are in
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block B" does not have the player "Sam Someone"

    Scenario: A player archived is removed from the first competition when they are in others
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: A player archived is removed from an archived competition
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A (1)" does not have the player "Sam Someone"

    Scenario: A player archived is removed from a competition they withdrew from
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" has withdrawn from the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: The other players are left in the competition
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" has the player "Alex Another"

    Scenario: The removal is recorded as done by whoever archived the player
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: A competition the player is not in records nothing
      Given "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And the competition looked at is "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then nothing more is recorded of the competition

    Scenario: A competition records nothing when the tournament refuses the archiving
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then nothing more is recorded of the competition

    Scenario: A player the tournament refuses to archive is left in their competitions
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" has the player "Sam Someone"

  Rule: A player who has played in any of the tournament's competitions cannot be archived

    Background:
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And the competition looked at is "Block A"

    Scenario: A player who has played is refused as the player refuses them
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "TournamentPlayer.HasGames"

    Scenario: A player who has lost a game is refused
      Given "Alex Another" has beaten "Sam Someone" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "TournamentPlayer.HasGames"

    Scenario: A player who has played is not archived
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the tournament's player "Sam Someone" is not archived

    Scenario: A player who has played is left in their competitions
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" has the player "Sam Someone"

    Scenario: A player whose only game is archived is archived
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the tournament's player "Sam Someone" is archived

    Scenario: A player whose only game is archived is removed from the competition
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the competition "Block A" does not have the player "Sam Someone"

    Scenario: A player who has played in only one of the competitions is refused
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "TournamentPlayer.HasGames"

    Scenario: A player who has played only in an archived competition is refused
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "TournamentPlayer.HasGames"

    Scenario: A player who has not played while others have is archived
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then the tournament's player "Chris Third" is archived

  Rule: A player in a knockout that has a game in use cannot be archived

    Background:
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the competition looked at is "Final Stage"
      And "Sam Someone" has beaten "Alex Another" in the competition

    Scenario: A player in a knockout with a game is refused as the knockout refuses to remove them
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then it is refused with "Competition.DrawFixed"

    Scenario: A player refused by a knockout is not archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then the tournament's player "Chris Third" is not archived

    Scenario: A player refused by a knockout is left in a competition that would have removed them
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then the competition "Block A" has the player "Chris Third"

    Scenario: A competition that would have removed the player records nothing when a knockout refuses
      Given the competition looked at is "Block A"
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then nothing more is recorded of the competition

    Scenario: A player in a knockout whose only game is archived is archived
      Given the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the player "Chris Third"
      Then the tournament's player "Chris Third" is archived

  Rule: Only a player there is, in a tournament there is, can be archived

    Scenario: Archiving a player the tournament does not have is refused as the tournament refuses it
      Given the player asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: Archiving a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      And the player asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "ArchivePlayer.NoSuchTournament"

    Scenario: A player written as another kind of id is refused
      Given the player asked about is written as "player/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then it is refused with "Id.WrongKind"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" archives the player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account archives nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the player "Sam Someone"
      Then it is refused with "Account.Forgotten"
