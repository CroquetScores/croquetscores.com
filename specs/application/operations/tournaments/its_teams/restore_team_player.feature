@postgres
Feature: Restoring an archived player in a tournament's team

  A manager of the tournament can restore an archived player in one of its
  teams, and the account they are signed in to is who restored them. The
  tournament, the team and the player are each named by their id. A
  tournament there is not is refused as `RestoreTeamPlayer.NoSuchTournament`,
  and a team or a player written as no id could be is refused with the id's
  own code. What the tournament and the team refuse, a team or a player they
  do not have, an archived team, an archived tournament, is theirs to refuse
  (`domain/tournaments/tournament/restore_team_player`). Only the
  tournament's managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A player restored keeps the place they were put in when archived, after the
  players the team had then, and before any it was given since. Restoring a
  player who is not archived records nothing.

  A forgotten account restores nobody, and is refused with
  `Account.Forgotten`.

  The team a scenario is about is the one it added last. The scenarios run
  against Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team
    And "organiser@example.com" has archived the team's player "Sam Someone"

  Rule: A player restored is kept restored

    Scenario: The player is kept not archived
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then the team's player "Sam Someone" is not archived

    Scenario: A player restored comes after the players the team had when they were archived
      Given "organiser@example.com" has restored the team's player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another" to the team
      And "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then the team's last player is "Sam Someone"

    Scenario: A player restored comes before a player added after they were archived
      Given "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then the team's last player is "Alex Another"

    Scenario: Restoring the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Restoring a player who is not archived is not refused
      Given "organiser@example.com" has restored the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is not refused

    Scenario: Restoring a player who is not archived records nothing
      Given "organiser@example.com" has restored the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: What the tournament and the team refuse is theirs to refuse

    Scenario: Restoring a player of an archived team is refused as the team refuses it
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Team.Archived"

    Scenario: Restoring a player the team does not have is refused as the team refuses it
      Given the team's player asked about is one the team does not have
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Team.NoSuchPlayer"

    Scenario: Restoring a player of a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Restoring a player in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Tournament.Archived"

    Scenario: A player refused is still archived
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then the team's player "Sam Someone" is archived

  Rule: Only a player in a tournament there is can be restored

    Scenario: Restoring a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "RestoreTeamPlayer.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no id could be is refused
      Given the team's player asked about is written as "team-player/nothing"
      When the reader signed in to the account for "organiser@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" restores the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account restores nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account restores the team's player "Sam Someone"
      Then it is refused with "Account.Forgotten"
