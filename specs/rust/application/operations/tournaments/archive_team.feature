@postgres
Feature: Archiving a tournament's team

  A manager of the tournament can archive one of its teams, and the account
  they are signed in to is who archived it. The tournament and the team are
  each named by their id. A tournament there is not is refused as
  `ArchiveTeam.NoSuchTournament`, and what the tournament refuses, a team it
  does not have, a team in a test in use, any in an archived tournament, is
  the tournament's to refuse (`domain/tournaments/tournament/archive_team`).
  The tournament knows its own tests, so the application asks nothing else
  first. Only the tournament's managers can: anybody else, a scorer among
  them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  A team archived keeps its players, and they are archived with it in all but
  name: nothing can be done to them until the team is restored. That is the
  tournament's own doing, and is said where the tournament is
  (`domain/tournaments/team.feature`), not again here. Archiving a team that
  is archived records nothing.

  A forgotten account archives nothing, and is refused with
  `Account.Forgotten`.

  Adding a test and archiving one are not yet operations of their own, so the
  scenarios make them to the tournament as its manager would, and keep them.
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

  Rule: A team in no test in use is kept archived

    Scenario: The team is kept archived
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then the team "Australia" is archived

    Scenario: The other teams are not archived
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then the team "England" is not archived

    Scenario: Archiving the team is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Archiving an archived team is not refused
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is not refused

    Scenario: Archiving an archived team records nothing
      Given "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then nothing more is recorded of the tournament

    Scenario: A team whose only test is archived is kept archived
      Given the tournament has a test between its teams
      And the competition is archived
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then the team "Australia" is archived

  Rule: What the tournament refuses is the tournament's to refuse

    Scenario: Archiving a team in a test is refused as the tournament refuses it
      Given the tournament has a test between its teams
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is refused with "Team.InATest"

    Scenario: A team refused is not archived
      Given the tournament has a test between its teams
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then the team "Australia" is not archived

    Scenario: Archiving a team the tournament does not have is refused as the tournament refuses it
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: Archiving a team in an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is refused with "Tournament.Archived"

  Rule: Only a team in a tournament there is can be archived

    Scenario: Archiving a team in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is refused with "ArchiveTeam.NoSuchTournament"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" archives the team "Australia"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" archives the team "Australia"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" archives the team "Australia"
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account archives nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account archives the team "Australia"
      Then it is refused with "Account.Forgotten"
