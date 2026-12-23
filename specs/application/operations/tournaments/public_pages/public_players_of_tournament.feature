@postgres
Feature: The players of a tournament, for anybody to read

  A tournament's players' page lists its players, each leading to their own
  page. The application answers them: every player of the tournament who is not
  archived, in alphabetical order of their names, so that a reader can find one
  by name, each with their name, what the world rankings know them by, their
  handicap, what they represent and the flag they fly where they have any, and
  where their own page is found, which is the tournament's address followed by
  "players" and the player's slug (`add_player.feature`). An archived player is
  set aside, and is not one a reader is sent to.

  The page is a section of the tournament's, so the tournament is answered
  with it: its name, its subtitle in Markdown as it is kept, where it is found
  now, its competitions in use with where each is found, which is what the
  page's section bar leads to, and its manager's notes and its commentaries,
  each by its id with when it last changed, since every page of a tournament
  marks its Notes and Commentary sections while a reader has one there they
  have not read as it is now.

  A tournament played by teams has no players of its own, only its teams'
  (`add_player.feature`), so its players are answered team by team instead:
  each of its teams not archived, in the tournament's order of its teams, by
  its name, with each of its players not archived, in alphabetical order of
  their names, by their name, what the world rankings know them by, and where
  their own page is found, which is the tournament's address followed by
  "players" and the player's slug (`add_team_player.feature`), as a
  tournament's own player's is. Such a tournament is answered as played by
  teams, and with no players of its own.

  An address no tournament of the website has been found at, or whose
  tournament is archived, is refused as
  `PublicPlayersOfTournament.NoSuchTournament`. An address the tournament has
  moved on from still finds it, and it is answered with where it is found now.

  A tournament's players are for anybody, so nobody need be signed in to ask,
  and every scenario here asks with nobody signed in. They are asked for by the
  tournament's address on the website being read, as a reader's browser names
  it: croquetscores.com, unless the scenario says another.

  Archiving, restoring and renaming a tournament's player are not yet
  operations of their own, so the scenarios do them as the tournament's
  manager would, and keep them. They run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every player not archived is answered, in alphabetical order

    Scenario: A player is answered
      Given "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first public player answered is "Sam Someone"

    Scenario: The players are answered in alphabetical order of their names
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "chris Third"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first public player answered is "Alex Another"
      And the second public player answered is "chris Third"
      And the third public player answered is "Sam Someone"

    Scenario: An archived player is not answered
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament's player "Sam Someone" has been archived
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then 0 public players are answered

    Scenario: A player restored is answered
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament's player "Sam Someone" has been archived
      And the tournament's player "Sam Someone" has been restored
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first public player answered is "Sam Someone"

    Scenario: A tournament with no players answers none
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then 0 public players are answered

  Rule: Each player is answered with what a reader is shown of them

    Scenario: A player is answered by the name the tournament calls them now
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament's player "Sam Someone" has been renamed "Samantha Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first public player answered is "Samantha Someone"

    Scenario: A player is answered with what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the public player "Sam Someone" is answered representing "Canterbury Croquet Club"

    Scenario: A player is answered with what the world rankings know them by
      Given the player is to have the world ranking name "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the player "Sam Someone" is answered known by the world rankings as "Samuel Someone"

    Scenario: A player is answered with their handicap
      Given the player is to have the handicap "1.5"
      And "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the public player "Sam Someone" is answered with the handicap "1.5"

    Scenario: A player is answered with the flag they fly
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the public player "Sam Someone" is answered flying the flag "nz"

    Scenario: A player is answered with where their page is found
      Given "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the player "Sam Someone" is answered as found at "2026/ac/spring-open/players/sam-someone"

    Scenario: A player renamed is still found where they were
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament's player "Sam Someone" has been renamed "Samantha Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the player "Samantha Someone" is answered as found at "2026/ac/spring-open/players/sam-someone"

  Rule: The tournament is answered as its page's section bar shows it

    Scenario: The tournament's name is answered
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A competition is answered with where it is found
      Given "organiser@example.com" has added the block "Block A"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the competition "Block A" is answered as found at "2026/ac/spring-open/competitions/block-a"

    Scenario: An archived competition is not answered
      Given "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And the competition is archived
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then 0 competitions of the tournament are answered

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is found at "2026/gc/spring-open"

    Scenario: A player of a tournament found at its old address is found at its address now
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament has been moved to the sport "gc"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the player "Sam Someone" is answered as found at "2026/gc/spring-open/players/sam-someone"

    Scenario: A Standard tournament is answered as not played by teams
      Given "organiser@example.com" has added the player "Sam Someone"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the players answered is not played by teams

  Rule: A tournament played by teams is answered team by team

    The players a scenario adds are added to the team it added last.

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has added the player "Pam Partner" to the team

    Scenario: A tournament played by teams is answered as one
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the tournament of the players answered is played by teams

    Scenario: A tournament played by teams is answered with no players of its own
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then 0 public players are answered

    Scenario: The teams are answered in the tournament's order, by their names
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the first team of the players answered is "England"
      And the second team of the players answered is "Australia"

    Scenario: A team's players are answered in alphabetical order of their names
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the first player of the team "Australia" among the players answered is "Pam Partner"
      And the second player of the team "Australia" among the players answered is "Pat Player"

    Scenario: A team's player is answered with what the world rankings know them by
      Given the player is to have the world ranking name "Samuel Someone"
      And the player's name is to be "Sam Someone"
      And "organiser@example.com" has added the player described to the team
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the player "Sam Someone" of the team "Australia" is answered known by the world rankings as "Samuel Someone"

    Scenario: A team's player is answered with where their page is found
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the player "Pam Partner" of the team "Australia" is answered as found at "2026/ac/spring-tests/players/pam-partner"

    Scenario: A team's player of a tournament found at its old address is found at its address now
      Given the tournament has been moved to the sport "gc"
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then the player "Pam Partner" of the team "Australia" is answered as found at "2026/gc/spring-tests/players/pam-partner"

    Scenario: An archived team is not answered
      Given "organiser@example.com" has added the team "New Zealand"
      And "organiser@example.com" has archived the team "New Zealand"
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then 2 teams of the players are answered

    Scenario: An archived player of a team is not answered
      Given "organiser@example.com" has archived the team's player "Pat Player"
      When the public players of the tournament at "2026/ac/spring-tests" are asked for
      Then 1 player of the team "Australia" is among the players answered

  Rule: The page is read of the read models, and asks the events nothing

    The kept events are what the read models are made of, and a page that
    asked them as well could say something the read models do not, so that the
    site and the API disagreed. So the tournament's events are taken away once
    the read models are made, and the page is still answered.

    Scenario: The players are answered with the events gone
      Given "organiser@example.com" has added the player "Sam Someone"
      And the kept events are gone
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first public player answered is "Sam Someone"

  Rule: An address with no tournament a reader is sent to is refused

    Scenario: An address no tournament has been found at is refused
      When the public players of the tournament at "2026/ac/autumn-open" are asked for
      Then it is refused with "PublicPlayersOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicPlayersOfTournament.NoSuchTournament"

    Scenario: A tournament on another website is refused
      When the public players of the tournament on "gateballscores.com" at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicPlayersOfTournament.NoSuchTournament"
