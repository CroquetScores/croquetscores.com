@postgres
Feature: The teams of a tournament, as a manager lists them

  A manager lists a tournament's teams to find one, correct it, put the teams
  in order, archive them and restore them (`teams-tab.feature` of the
  TypeScript site), and to choose the two a test is between (`test.feature`).
  So the application answers with every team the tournament has, archived
  ones among them, in the tournament's order, lowest first
  (`domain/tournaments/tournament/add_team`). An archived team is put last
  when archived (`domain/tournaments/tournament/archive_team`), so the
  archived come after those in use.

  Each is answered with its id, its name, its short name, the flag it flies,
  if any, its slug, which is where its page is found under the tournament,
  and whether it is archived. Each is answered with whether it is in a test in
  use too, since such a team cannot be archived (`archive_team.feature`), so
  that a list offering to archive a team offers it only where archiving would
  be done. The tournament knows its tests, so it is the tournament that is
  asked.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers can ask, since the teams are theirs
  to manage, and an administrator, who may manage any tournament, and a world
  ranking officer of its sport, who changes its team players' world ranking
  names: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`. A tournament there is not is refused as
  `TeamsOfTournament.NoSuchTournament`. A Standard tournament has no teams,
  and is answered with none rather than refused, since asking what it has is
  not a mistake. An archived tournament's teams are answered as they were,
  since reading them is not changing them.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`.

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

  Rule: Every team is answered, in the tournament's order

    Scenario: A tournament with no teams is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then no teams are answered

    Scenario: A team added is answered
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered

    Scenario: Every team added is answered
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then 2 teams are answered

    Scenario: The teams are in the order they were added, whatever their names
      Given "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the first team answered is "England"

    Scenario: A team moved is answered in the place it was moved to
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has moved the team "England" up
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the first team answered is "England"

    Scenario: An archived team comes after those in use
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the first team answered is "England"

    Scenario: An archived team comes after a team added after it was archived
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has archived the team "Australia"
      And "organiser@example.com" has added the team "England"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the last team answered is "Australia"

    Scenario: An archived tournament's teams are answered
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered

    Scenario: A Standard tournament is answered with no teams
      Given the tournament is to be played as "Standard"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then no teams are answered

  Rule: Each team is answered with what it is

    Scenario: A team is answered with its id
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered with its id

    Scenario: A team is answered with its short name
      Given the team is to be known for short as "Oz"
      And "organiser@example.com" has added the team described
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered known for short as "Oz"

    Scenario: A team is answered with the flag it flies
      Given the team is to fly the flag "au"
      And "organiser@example.com" has added the team described
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered flying the flag "au"

    Scenario: A team flying no flag is answered flying none
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered flying no flag

    Scenario: A team is answered with its slug
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered with the slug "aus"

    Scenario: An archived team is answered as archived
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered as archived

    Scenario: A team not archived is answered as not archived
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered as not archived

  Rule: Each team is answered with whether it is in a test in use

    Scenario: A team in no test is answered as in none
      Given "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered as in no test

    Scenario Outline: A team in a test is answered as in one
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And the tournament has a test between its teams
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "<team>" is answered as in a test

      Examples:
        | team      |
        | Australia |
        | England   |

    Scenario: A team in no test is answered as in none while others are in one
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And the tournament has a test between its teams
      And "organiser@example.com" has added the team "Wales"
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Wales" is answered as in no test

    Scenario: A team whose only test is archived is answered as in none
      Given "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And the tournament has a test between its teams
      And the competition is archived
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then the team "Australia" is answered as in no test

  Rule: Only a manager, an administrator or a world ranking officer can list them

    A world ranking officer may change any team player's world ranking name
    (`ChangeTeamPlayerWorldRankingName.feature` of the TypeScript site), so it
    may list the teams too, whatever part it has in the tournament.

    Scenario: A world ranking officer lists them
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "ranker@example.com" lists the teams
      Then the team "Australia" is answered

    Scenario: An administrator lists them
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      And "organiser@example.com" has added the team "Australia"
      When the reader signed in to the account for "admin@example.com" lists the teams
      Then the team "Australia" is answered

    Scenario: A world ranking officer of another sport is refused
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" lists the teams
      Then it is refused with "Tournament.NotAManager"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the teams
      Then it is refused with "TeamsOfTournament.NoSuchTournament"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the teams
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" lists the teams
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the teams
      Then it is refused with "Account.Forgotten"
