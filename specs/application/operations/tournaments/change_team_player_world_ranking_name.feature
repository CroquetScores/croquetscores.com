@postgres
Feature: Changing a team player's world ranking name alone

  A player in a team's world ranking name is changed alone as a tournament
  player's is (`change_player_world_ranking_name.feature`): by an account that
  holds the world ranking officer's role for the tournament's sport, whatever
  part it has in the tournament, or by the tournament's managers
  (`domain/tournaments/tournament/change_team_player_world_ranking_name/change_team_player_world_ranking_name.feature`).
  The account the reader is signed in to is who changed it. Anybody else, a
  scorer among them, is refused with `Tournament.NotAManagerOrRankingOfficer`.
  A blank world ranking name leaves the player known in the rankings by their
  name, which is kept as their world ranking name, and changing it to what it
  is records nothing. A change refused records nothing either. The change
  ties the player to the world ranking player it gives, and to nobody where
  it gives none, as a tournament player's does.

  The tournament, the team and the player are named by their ids. A tournament
  there is not is refused as `ChangeTeamPlayerWorldRankingName.NoSuchTournament`,
  a team it does not have with `Tournament.NoSuchTeam`, and a player the team
  does not have with `Team.NoSuchPlayer`. An archived tournament, team or
  player can only be restored, so changing any of theirs is refused. The world
  ranking name is asked its own rules on the way in, and one that breaks one
  is refused with `Request.Invalid` and the first rule it breaks. A forgotten
  account changes nothing, and is refused with `Account.Forgotten`.

  The team a scenario is about is the one it added last, and the world ranking
  name is changed to "Samuel Someone", unless it says otherwise. The scenarios
  run against Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team
    And "ranker@example.com" has an account, confirmed
    And "ranker@example.com" has been given the role "AC World Ranking Officer"

  Rule: A world ranking officer or a manager changes it

    Scenario: A world ranking officer changes a team player's world ranking name
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A manager changes a team player's world ranking name
      When the reader signed in to the account for "organiser@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: The change ties the team's player to the world ranking player it gives
      Given the change ties the player to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Sam Someone" is tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: What a world ranking officer changes is recorded as theirs
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "ranker@example.com"

    Scenario: What the change is recorded as happening at is when it was asked for
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Changing it is the one thing recorded
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then one thing more is recorded of the tournament

    Scenario: The player is still called what they were
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then "Sam Someone" is one of the team's players

    Scenario: The team's other players keep their world ranking names
      Given "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Alex Another" has the world ranking name "Alex Another"

    Scenario: A blank world ranking name leaves the player known by their name
      Given "ranker@example.com" has changed the world ranking name of the team's player "Sam Someone"
      And the world ranking name is to be ""
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: Changing it to what it is records nothing
      Given the world ranking name is to be "Sam Someone"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: Nobody else changes it

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: An account the role was taken from is refused
      Given "ranker@example.com" has had the role "AC World Ranking Officer" taken away
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer of another sport is refused
      Given "golfer@example.com" has an account, confirmed
      And "golfer@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "golfer@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A player refused keeps their world ranking name
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the team's player "Sam Someone" has the world ranking name "Sam Someone"

  Rule: The world ranking name must break none of its own rules

    Scenario: A world ranking name that breaks a rule is refused for it
      Given the world ranking name is to be "Sa"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "WorldRankingName.TooShort"

    Scenario: The rule broken is about the world ranking name
      Given the world ranking name is to be "Sa"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then the first rule broken is "WorldRankingName.TooShort"
      And that rule is about the world ranking name

    Scenario: A world ranking name that breaks a rule changes nothing
      Given the world ranking name is to be "Sa"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived team is refused
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Team.Archived"

    Scenario: An archived player is refused
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "TeamPlayer.Archived"

    Scenario: A change the tournament refuses records nothing
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

    Scenario: A sport with no world rankings is refused
      Given the tournament has been moved to the sport "rc"
      When the reader signed in to the account for "organiser@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.NoWorldRankings"

    Scenario: A team the tournament does not have is refused
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: A player the team does not have is refused
      Given the team's player asked about is one the team does not have
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Team.NoSuchPlayer"

  Rule: Only a tournament there is, and a team and a player written as theirs, can be asked about

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "ChangeTeamPlayerWorldRankingName.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: A team written as no team's id is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no team player's id is refused
      Given the team's player asked about is written as "team-player/nothing"
      When the reader signed in to the account for "ranker@example.com" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "ranker@example.com" is taken hold of
      And the account for "ranker@example.com" has been forgotten
      When the reader signed in to that account changes the world ranking name of the team's player "Sam Someone"
      Then it is refused with "Account.Forgotten"
