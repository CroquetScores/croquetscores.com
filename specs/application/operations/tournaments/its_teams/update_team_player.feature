@postgres
Feature: Changing what a player in a tournament's team is

  A manager of the tournament can correct a player in one of its teams: their
  name and their world ranking name, said again together, and the account
  they are signed in to is who changed them. The tournament, the team and the
  player are each named by their id. A tournament there is not is refused as
  `UpdateTeamPlayer.NoSuchTournament`, and a team or a player written as no id
  could be is refused with the id's own code. Only the tournament's managers
  can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  The name and the world ranking name are asked their own rules on the way in,
  as they are when a player is added (`add_team_player.feature`), and a
  request that breaks one is refused with `Request.Invalid` and the first rule
  it breaks. What the tournament, the team and the player ask is theirs to
  refuse (`domain/tournaments/tournament/update_team_player`): a team the
  tournament has and a player the team has, none of them archived, nor the
  tournament, and a name no other player in the team has. A player keeps
  their slug, so that a link to them still finds them, and an update that
  changes nothing records nothing. An update says again the world ranking
  player the player is tied to, as a tournament's player's does
  (`update_player.feature`).

  A player's games in a test name them by their id, so a player whose name is
  corrected is corrected in every score of theirs. That is said where the
  games are read, not again here.

  A forgotten account changes nobody, and is refused with `Account.Forgotten`.

  The update says the player again as they are, but for what the scenario says
  it changes, as a page would. The team a scenario is about is the one it
  added last. The scenarios run against Postgres, with the application's
  event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"
    And "organiser@example.com" has added the player "Sam Someone" to the team

  Rule: A sound change is kept

    Scenario: The player has their new name
      Given the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated is called "Samantha Someone"

    Scenario: The player has their new world ranking name
      Given the update gives the team player the world ranking name "Samuel Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated has the world ranking name "Samuel Someone"

    Scenario: The player is tied to the world ranking player they were updated with
      Given the update ties the player to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated is tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: What the update does not change is kept
      Given the update gives the team player the world ranking name "Samuel Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated is called "Sam Someone"

    Scenario: A player given no world ranking name is known in the rankings by their name
      Given the update calls the team player "Samantha Someone"
      And the update gives the team player no world ranking name
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated has the world ranking name "Samantha Someone"

    Scenario: The player keeps their slug
      Given the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the team player updated has the slug "sam-someone"

    Scenario: Changing the player is recorded as done by whoever asked
      Given the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: An update that changes nothing is not refused
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is not refused

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then nothing more is recorded of the tournament

  Rule: The name and the world ranking name must break none of their own rules

    Scenario Outline: A name that breaks a rule is refused for it
      Given the update calls the team player "<name>"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the player's details

      Examples:
        | name | code                |
        |      | PersonName.Missing  |
        | Sa   | PersonName.TooShort |
        | Bye  | TeamPlayer.NamedBye |

    Scenario: A world ranking name that breaks a rule is refused for it
      Given the update gives the team player the world ranking name "Sa"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "WorldRankingName.TooShort"
      And that rule is about the player's details

    Scenario: A player whose update breaks a rule is not changed
      Given the update calls the team player "Sa"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then "Sam Someone" is one of the team's players

  Rule: What the tournament, the team and the player ask is theirs to refuse

    Scenario: A name another player in the team has is refused as the team refuses it
      Given "organiser@example.com" has added the player "Alex Another" to the team
      And the update calls the team player "ALEX ANOTHER"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Team.PlayerNameTaken"

    Scenario: A name a player in another team has is not refused
      Given "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the player "Alex Another" to the team
      And the team looked at is "Australia"
      And the update calls the team player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is not refused

    Scenario: Updating an archived player is refused as the player refuses it
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "TeamPlayer.Archived"

    Scenario: Updating a player of an archived team is refused as the team refuses it
      Given "organiser@example.com" has archived the team "Australia"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Team.Archived"

    Scenario: A player refused is not changed
      Given "organiser@example.com" has archived the team "Australia"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then "Sam Someone" is one of the team's players

    Scenario: Updating a player the team does not have is refused as the team refuses it
      Given the team's player asked about is one the team does not have
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Team.NoSuchPlayer"

    Scenario: Updating a player of a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Updating a player in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Tournament.Archived"

  Rule: Only a player in a tournament there is can be changed

    Scenario: Updating a player in a tournament there is not is refused
      Given the tournament asked about is one there is not
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "UpdateTeamPlayer.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no id could be is refused
      Given the team's player asked about is written as "team-player/nothing"
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "organiser@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "someone@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the update calls the team player "Samantha Someone"
      When the reader signed in to the account for "scorer@example.com" updates the team's player "Sam Someone"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account changes nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      And the update calls the team player "Samantha Someone"
      When the reader signed in to that account updates the team's player "Sam Someone"
      Then it is refused with "Account.Forgotten"
