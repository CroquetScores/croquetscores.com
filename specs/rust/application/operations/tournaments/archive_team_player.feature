@postgres
Feature: Archiving a player in a tournament's team

  A manager of the tournament can archive a player in one of its teams, and
  the account they are signed in to is who archived them. The tournament, the
  team and the player are each named by their id. A tournament there is not
  is refused as `ArchiveTeamPlayer.NoSuchTournament`, and a team or a player
  written as no id could be is refused with the id's own code. Only the
  tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A player who has played any game in use, in any of the tournament's tests,
  cannot be archived, and is refused with `TeamPlayer.HasGames`. Whether they
  have is not the tournament's to know
  (`domain/tournaments/tournament/archive_team_player`), so the application
  asks its games (`games.feature`). An archived game counts for nothing, so a
  player whose only game is archived is archived. What the tournament and the
  team refuse is theirs to refuse: a team the tournament has and a player the
  team has, neither the team nor the tournament archived.

  An archived player is put after the team's other players. A player in a
  team is in no competition, so there is nothing to take them out of, and
  archiving them is the tournament's one event. Archiving a player who is
  archived records nothing.

  A forgotten account archives nobody, and is refused with
  `Account.Forgotten`.

  The team a scenario is about is the one it added last, unless it says
  otherwise. Adding a test and its games are not yet operations of their own,
  so the scenarios make them as the tournament's manager would, and keep them.
  They run against Postgres, with the application's event store and read
  models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the team "England"
    And "organiser@example.com" has added the player "Chris Third" to the team
    And the team looked at is "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team
    And the tournament has a test between its teams

  Rule: A player in a team who has played no games is kept archived

    Scenario: The player is kept archived
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's player "Sam Someone" is archived

    Scenario: The team's other players are not archived
      Given "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's player "Alex Another" is not archived

    Scenario: An archived player is put after the team's other players
      Given "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's last player is "Sam Someone"

    Scenario: Archiving the player is the tournament's one event
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then one thing more is recorded of the tournament

    Scenario: Archiving the player records nothing of the test
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then nothing more is recorded of the competition

    Scenario: Archiving the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Archiving an archived player is not refused
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is not refused

    Scenario: Archiving an archived player records nothing
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

    Scenario: A player whose only game is archived is kept archived
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's player "Sam Someone" is archived

  Rule: A player in a team who has played in any of the tournament's tests cannot be archived

    Scenario: A player who has won a game is refused as the player refuses them
      Given "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "TeamPlayer.HasGames"

    Scenario: A player who has lost a game is refused as the player refuses them
      Given "Chris Third" has beaten "Sam Someone" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "TeamPlayer.HasGames"

    Scenario: A player who has played is not archived
      Given "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's player "Sam Someone" is not archived

    Scenario: A player who has not played is archived while another has
      Given "organiser@example.com" has added the player "Alex Another" to the team
      And "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Alex Another"
      Then the team's player "Alex Another" is archived

  Rule: What the tournament and the team refuse is theirs to refuse

    Scenario: Archiving a player the team does not have is refused as the team refuses it
      Given the team's player asked about is one the team does not have
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Team.NoSuchPlayer"

    Scenario: Archiving a player of an archived team is refused as the team refuses it
      Given "organiser@example.com" has added the team "Scotland"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And "organiser@example.com" has archived the team "Scotland"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Kim Keeper"
      Then it is refused with "Team.Archived"

    Scenario: Archiving a player of a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Archiving a player in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Tournament.Archived"

    Scenario: A player refused is not archived
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then the team's player "Sam Someone" is not archived

  Rule: Only a player in a tournament there is can be archived

    Scenario: Archiving a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "ArchiveTeamPlayer.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no id could be is refused
      Given the team's player asked about is written as "team-player/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" archives the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account archives nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the team's player "Sam Someone"
      Then it is refused with "Account.Forgotten"
