@postgres
Feature: Moving a player in a tournament's team up or down

  A manager of the tournament can move a player in one of its teams up or
  down a place within the team, and the account they are signed in to is who
  moved them. The tournament, the team and the player are each named by their
  id, and the way to move them is up or down. A tournament there is not is
  refused as `MoveTeamPlayer.NoSuchTournament`, a team or a player written as
  no id could be is refused with the id's own code, and a way that is neither
  up nor down is refused with `Request.Invalid` and
  `MoveTeamPlayer.NoSuchDirection`. What the tournament, the team and the
  player refuse, a team or a player they do not have, an archived player or
  team, an archived tournament, is theirs to refuse
  (`domain/tournaments/tournament/move_team_player`). Only the tournament's
  managers can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A player moves among the team's players in use, so passes over an archived
  one. Moving the first player up or the last down records nothing, since
  there is nowhere for them to go.

  A forgotten account moves nobody, and is refused with `Account.Forgotten`.

  The team a scenario is about is the one it added last, unless it says
  otherwise. The scenarios run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team
    And "organiser@example.com" has added the player "Alex Another" to the team

  Rule: A player moved is kept in their new place in the team

    Scenario: A player moved up is kept first
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then the team's first player is "Alex Another"

    Scenario: A player moved down is kept second
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Sam Someone" down
      Then the team's second player is "Sam Someone"

    Scenario: Moving the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: A player moved up passes over an archived player
      Given "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team's player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Pat Player" up
      Then the team's first player is "Pat Player"

    Scenario: A player moved twice is moved two places
      Given "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has moved the team's player "Pat Player" up
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Pat Player" up
      Then the team's first player is "Pat Player"

    Scenario: Moving the first player up is not refused
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Sam Someone" up
      Then it is not refused

    Scenario: Moving the first player up records nothing
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Sam Someone" up
      Then nothing more is recorded of the tournament

    Scenario: Moving the last player down records nothing
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" down
      Then nothing more is recorded of the tournament

  Rule: The way to move them is up or down

    Scenario: A way that is neither is refused
      Given the way to move is written as "sideways"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" the way written
      Then it is refused with "Request.Invalid"
      And the first rule broken is "MoveTeamPlayer.NoSuchDirection"
      And that rule is about the way to move

    Scenario: A way written in capitals is refused
      Given the way to move is written as "UP"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" the way written
      Then it is refused with "Request.Invalid"

  Rule: What the tournament, the team and the player refuse is theirs to refuse

    Scenario: Moving an archived player is refused as the player refuses it
      Given "organiser@example.com" has archived the team's player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "TeamPlayer.Archived"

    Scenario: Moving a player of an archived team is refused as the team refuses it
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Team.Archived"

    Scenario: Moving a player the team does not have is refused as the team refuses it
      Given the team's player asked about is one the team does not have
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Team.NoSuchPlayer"

    Scenario: Moving a player of a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Moving a player in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Tournament.Archived"

    Scenario: A player refused is not moved
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then the team's first player is "Sam Someone"

  Rule: Only a player in a tournament there is can be moved

    Scenario: Moving a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "MoveTeamPlayer.NoSuchTournament"

  Rule: The team and the player are named by their ids

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no id could be is refused
      Given the team's player asked about is written as "team-player/nothing"
      When the reader signed in to the account for "organiser@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" moves the team's player "Alex Another" up
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account moves nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account moves the team's player "Alex Another" up
      Then it is refused with "Account.Forgotten"
