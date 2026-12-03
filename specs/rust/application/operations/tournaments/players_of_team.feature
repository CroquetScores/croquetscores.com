@postgres
Feature: The players of a tournament's team, as a manager lists them

  A manager lists a team's players to find one, correct them, put them in
  order, archive them and restore them, on the team's page
  (`team-players.feature` of the TypeScript site). So the application answers
  with every player the team has, archived ones among them. Each is answered
  with their id, their name, their world ranking name, whether they are
  archived, and whether they have played any game in use.

  They are answered in the team's order, lowest first
  (`add_team_player.feature`), since that is the order a manager puts them in
  by moving them (`move_team_player.feature`). An archived player is put last
  when archived (`archive_team_player.feature`), so the archived come after
  those in use.

  Whether a player has played is not the tournament's to know. The
  application asks its games, as archiving a player does, so that a list
  offering to archive a player offers it only where archiving would be done.
  The games are those its tests keep (`games.feature`), and an archived game
  counts for nothing.

  The team is named by its id: one the tournament does not have is refused
  with `Tournament.NoSuchTeam`, and one written as no id could be with the
  id's own code. An archived team's players are answered as any team's are:
  the team's page refuses to open for an archived team, but the list is not
  the page. An archived tournament's are answered too, since reading them is
  not changing them.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers can ask, since the list is for
  managing the team's players, and an administrator, who may manage any
  tournament, and a world ranking officer of its sport, who changes its team
  players' world ranking names: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`. A tournament there is not is refused as
  `PlayersOfTeam.NoSuchTournament`.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`.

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
    And "organiser@example.com" has added the team "England"
    And "organiser@example.com" has added the player "Chris Third" to the team
    And "organiser@example.com" has added the team "Australia"

  Rule: Every player of the team is answered, in the team's order

    Scenario: A team with no players is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then no team players are answered

    Scenario: A player added is answered
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered

    Scenario: Every player added is answered
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then 2 team players are answered

    Scenario: A player of another team is not answered
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Chris Third" is not answered

    Scenario: The players are in the order they were added, whatever their names
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the first team player answered is "Sam Someone"

    Scenario: A player moved is answered in the place they were moved to
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the player "Alex Another" to the team
      And "organiser@example.com" has moved the team's player "Alex Another" up
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the first team player answered is "Alex Another"

    Scenario: An archived player comes after a player added after they were archived
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has archived the team's player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another" to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the last team player answered is "Sam Someone"

    Scenario: An archived tournament's team's players are answered
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered

    Scenario: An archived team's players are answered
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered

  Rule: Each player is answered with what they are

    Background:
      Given "organiser@example.com" has added the player "Sam Someone" to the team

    Scenario: A player is answered with their id
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered with their id

    Scenario: A player is answered with their world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And the player's name is to be "Alex Another"
      And "organiser@example.com" has added the player described to the team
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Alex Another" is answered with the world ranking name "Samuel Someone"

    Scenario: A player added with no world ranking name is answered with their name as it
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered with the world ranking name "Sam Someone"

    Scenario: An archived player is answered as archived
      Given "organiser@example.com" has archived the team's player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as archived

    Scenario: A player not archived is answered as not archived
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as not archived

  Rule: Each player is answered with whether they have played

    Background:
      Given "organiser@example.com" has added the player "Sam Someone" to the team
      And "organiser@example.com" has added the player "Alex Another" to the team
      And the tournament has a test between its teams

    Scenario: A player who has not played is answered as not having played
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as not having played

    Scenario: A player who has won a game in a test is answered as having played
      Given "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as having played

    Scenario: A player who has lost a game in a test is answered as having played
      Given "Chris Third" has beaten "Sam Someone" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as having played

    Scenario: A player who has not played while another has is answered as not having played
      Given "Sam Someone" has beaten "Chris Third" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Alex Another" is answered as not having played

    Scenario: A player whose only game is archived is answered as not having played
      Given "Sam Someone" has beaten "Chris Third" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then the team player "Sam Someone" is answered as not having played

  Rule: Only a team of a tournament there is can be listed, named by its id

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then it is refused with "PlayersOfTeam.NoSuchTournament"

    Scenario: A team the tournament does not have is refused
      Given the team asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then it is refused with "Tournament.NoSuchTeam"

    Scenario: A team written as no id could be is refused
      Given the team asked about is written as "team/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the team's players
      Then it is refused with "Id.Malformed"

  Rule: Only a manager, an administrator or a world ranking officer can list them

    A world ranking officer may change any team player's world ranking name
    (`ChangeTeamPlayerWorldRankingName.feature` of the TypeScript site), so it
    may list a team's players too, whatever part it has in the tournament.

    Scenario: A world ranking officer lists them
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And "organiser@example.com" has added the player "Sam Someone" to the team
      When the reader signed in to the account for "ranker@example.com" lists the team's players
      Then the team player "Sam Someone" is answered

    Scenario: An administrator lists them
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      And "organiser@example.com" has added the player "Sam Someone" to the team
      When the reader signed in to the account for "admin@example.com" lists the team's players
      Then the team player "Sam Someone" is answered

    Scenario: A world ranking officer of another sport is refused
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" lists the team's players
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the team's players
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" lists the team's players
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the team's players
      Then it is refused with "Account.Forgotten"
