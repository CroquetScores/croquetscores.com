@postgres
Feature: Adding a player to a tournament's team

  A manager of the tournament can add a player to one of its teams, and the
  account they are signed in to is who added them. The tournament and the
  team are each named by their id. A tournament there is not is refused as
  `AddTeamPlayer.NoSuchTournament`, and a team written as no id could be is
  refused with the id's own code. The player is given a new id, and the answer
  is that id. Only the tournament's managers can: anybody else, a scorer among
  them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  The player's name and world ranking name are asked their own rules on the
  way in (`domain/tournaments/team_player.feature`), and a request that breaks
  one is refused with `Request.Invalid` and the first rule it breaks. What the
  tournament and the team ask is theirs to refuse
  (`domain/tournaments/tournament/add_team_player`): a team the tournament
  has, a team and a tournament not archived, and a name no other player in the
  team has, archived or not, however capitalised. A player in another team may
  have the name, since the teams are told apart, but not the slug, since every
  team's players are found at the one address. A player given no world ranking
  name is known in the rankings by their name, and one may be added tied to
  a world ranking player, as a tournament's player may
  (`add_player.feature`).

  A forgotten account adds nobody, and is refused with `Account.Forgotten`.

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

  Rule: A sound player is added to the team and kept

    Scenario: The player is one of the team's players
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then "Sam Someone" is one of the team's players

    Scenario: The answer is the player's id
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is answered with the id of the team's player "Sam Someone"

    Scenario: The player is called what they were added called
      Given the player's name is to be "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then "Alex Another" is one of the team's players

    Scenario: The player has the world ranking name they were added with
      Given the player is to have the world ranking name "Samuel Someone"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team player added has the world ranking name "Samuel Someone"

    Scenario: The player is tied to the world ranking player they were added with
      Given the player is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team player added is tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A player added with no world ranking name is known in the rankings by their name
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team player added has the world ranking name "Sam Someone"

    Scenario: A player is given a slug of their name
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team player added has the slug "sam-someone"

    Scenario: A player is put after the team's other players
      Given "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team's last player is "Sam Someone"

    Scenario: The player is added to the team asked about, not another
      Given "organiser@example.com" has added the team "England"
      And the team looked at is "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then "Sam Someone" is one of the team's players

    Scenario: Adding the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

  Rule: The name and the world ranking name must break none of their own rules

    Scenario Outline: A name that breaks a rule is refused for it
      Given the player's name is to be "<name>"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the player

      Examples:
        | name | code                |
        |      | PersonName.Missing  |
        | Sa   | PersonName.TooShort |
        | Bye  | TeamPlayer.NamedBye |

    Scenario: A world ranking name that breaks a rule is refused for it
      Given the player is to have the world ranking name "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Request.Invalid"
      And the first rule broken is "WorldRankingName.TooShort"
      And that rule is about the player

    Scenario: A player who breaks a rule is not added
      Given the player's name is to be "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team has no players

    Scenario: A player who breaks a rule records nothing
      Given the player's name is to be "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then nothing more is recorded of the tournament

  Rule: What the tournament and the team ask is theirs to refuse

    Scenario: A name another player in the team has is refused as the team refuses it
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And the player's name is to be "SAM SOMEONE"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Team.PlayerNameTaken"

    Scenario: A name an archived player in the team has is refused as the team refuses it
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Team.PlayerNameTaken"

    Scenario: A name a player in another team has is not refused
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the team "England"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is not refused

    Scenario: A slug a player in another team has is not given again
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the team "England"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team player added has the slug "sam-someone-01"

    Scenario: Adding a player to an archived team is refused as the team refuses it
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Team.Archived"

    Scenario: A player refused is not added
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then the team has no players

    Scenario: Adding a player to a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Adding a player to a team in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Tournament.Archived"

  Rule: Only a team in a tournament there is can have a player added

    Scenario: Adding a player to a team in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "AddTeamPlayer.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Id.Malformed"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the player to the team
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no id could be is refused
      When the reader signed in to the account written as "account/nothing" adds the player to the team
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the player to the team
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the player to the team
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account adds nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the player to the team
      Then it is refused with "Account.Forgotten"
