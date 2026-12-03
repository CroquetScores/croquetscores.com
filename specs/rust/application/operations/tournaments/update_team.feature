@postgres
Feature: Changing what a tournament's team is

  A manager of the tournament can correct one of its teams: its name, its
  short name and the flag it flies, said again together, and the account they
  are signed in to is who changed it. The tournament and the team are each
  named by their id. A tournament there is not is refused as
  `UpdateTeam.NoSuchTournament`, and a team the tournament does not have is
  the tournament's to refuse. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  Each value is asked its own rules on the way in, as it is when a team is
  added (`add_team.feature`), and a request that breaks one is refused with
  `Request.Invalid` and the first rule it breaks. What the tournament asks, a
  name and a short name no other team has, a team not archived, a tournament
  not archived, is the tournament's to refuse
  (`domain/tournaments/tournament/update_team`), and so is giving each test
  the team is in its new name.

  A forgotten account changes nothing, and is refused with `Account.Forgotten`.

  The update says the team again as it is, but for what the scenario says it
  changes. Archiving a team and adding a test are not yet operations of their
  own, so the scenarios make those changes to the tournament as its manager
  would, and keep them. They run against Postgres, with the application's
  event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to be played as "Teams"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has added the team "Australia"

  Rule: A sound change is kept

    Scenario: The team has its new name
      Given the update calls the team "Australia A"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the team updated is called "Australia A"

    Scenario: The team has its new short name
      Given the update has the team known for short as "Oz"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the team updated is known for short as "Oz"

    Scenario: The team flies its new flag
      Given the update has the team fly the flag "au"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the team updated flies the flag "au"

    Scenario: The team can be updated to fly no flag
      Given the update has the team fly the flag "au"
      And "organiser@example.com" has updated the team "Australia"
      And the update has the team fly no flag
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the team updated flies no flag

    Scenario: What the update does not change is kept
      Given the update has the team fly the flag "au"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the team updated is called "Australia"

    Scenario: A test the team is in is called by its new short name
      Given "organiser@example.com" has added the team "England"
      And the tournament has a test between its teams
      And the update has the team known for short as "Oz"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the competition looked at is called "Oz v ENG"

    Scenario: Changing the team is recorded as done by whoever asked
      Given the update calls the team "Australia A"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: An update that changes nothing is not refused
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is not refused

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then nothing more is recorded of the tournament

  Rule: Each value must break none of its own rules

    Scenario: A short name that breaks a rule is refused for it
      Given the update has the team known for short as "Australasia"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TeamShortName.TooLong"
      And that rule is about the team's details

    Scenario: A team that breaks a rule is not changed
      Given the update has the team known for short as "Australasia"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then nothing more is recorded of the tournament

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: A name another team has is refused as the tournament refuses it
      Given "organiser@example.com" has added the team "England"
      And the update calls the team "England"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Tournament.TeamNameTaken"

    Scenario: A short name another team has is refused as the tournament refuses it
      Given "organiser@example.com" has added the team "England"
      And the update has the team known for short as "eng"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Tournament.TeamShortNameTaken"

    Scenario: Updating an archived team is refused as the tournament refuses it
      Given the team "Australia" has been archived
      And the update calls the team "Australia A"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Team.Archived"

    Scenario: Updating a team the tournament does not have is refused as the tournament refuses it
      Given the update calls the team "Australia A"
      And the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Updating a team in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the update calls the team "Australia A"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Tournament.Archived"

  Rule: Only a team in a tournament there is can be changed

    Scenario: Updating a team in a tournament there is not is refused
      Given the update calls the team "Australia A"
      And the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "UpdateTeam.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the update calls the team "Australia A"
      And the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the team "Australia"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      And the update calls the team "Australia A"
      When the reader signed in to the account for "someone@example.com" updates the team "Australia"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      And the update calls the team "Australia A"
      When the reader signed in to the account for "scorer@example.com" updates the team "Australia"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      And the update calls the team "Australia A"
      When the reader signed in to that account updates the team "Australia"
      Then it is refused with "Account.Forgotten"
