@postgres
Feature: A tournament, as an app is told of it

  The apps that keep a tournament's scores on a phone ask the site for a
  tournament by its id, and are answered with what the read models keep of it
  (`TournamentContents.feature`): its name, its address and the rest, with its
  competitions, its players and its teams in use. They are asked and not the
  events, so that an app asking often costs the site a read and not a
  rebuilding of the tournament. What each is answered with, and in what order,
  is the read models' to say; this says that the tournament is answered as they
  keep it.

  It is for anybody, since tournaments are public, so nobody need be signed in
  to ask, and every scenario here asks with nobody signed in.

  A tournament there is not, one on another website, one archived, and what is
  no id at all are all refused alike, as
  `TournamentForApps.NoSuchTournament`: an app that mistyped an address has no
  use for a finer answer. A website or a tournament that is not text is refused
  as `TournamentForApps.NotText` before anything is read.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The tournament is answered as the read models keep it

    Scenario: The tournament is answered with its name
      When an app asks for the tournament "Spring Open"
      Then the tournament answered for the app is called "Spring Open"

    Scenario: The tournament is answered with its address
      When an app asks for the tournament "Spring Open"
      Then the tournament answered for the app is at the address "2026/ac/spring-open"

    Scenario: A competition in use is answered
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When an app asks for the tournament "Spring Open"
      Then the tournament answered for the app has the competition "Block A"

    Scenario: An archived competition is not answered
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When an app asks for the tournament "Spring Open"
      Then the tournament answered for the app has no competitions

    Scenario: A player in use is answered
      Given "organiser@example.com" has added the player "Pat Player" to "Spring Open"
      When an app asks for the tournament "Spring Open"
      Then the tournament answered for the app has the player "Pat Player"

    Scenario: A team in use is answered
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      When an app asks for the tournament "Spring Tests"
      Then the tournament answered for the app has the team "Australia"

  Rule: What is no tournament here is refused alike

    Scenario: A tournament there is not is refused
      When an app asks for a tournament there is not
      Then it is refused with "TournamentForApps.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When an app asks for the tournament "Spring Open"
      Then it is refused with "TournamentForApps.NoSuchTournament"

    Scenario: A tournament on another website is refused
      Given the request came to "gateballscores.com"
      When an app asks for the tournament "Spring Open"
      Then it is refused with "TournamentForApps.NoSuchTournament"

    Scenario: What is no id at all is refused
      When an app asks for the tournament written as "not an id"
      Then it is refused with "TournamentForApps.NoSuchTournament"

  Rule: Only text can be asked about

    Scenario: A tournament that is not text is refused
      When an app asks for a tournament that is not text
      Then it is refused with "TournamentForApps.NotText"

    Scenario: A website that is not text is refused
      Given the request came to a website that is not text
      When an app asks for the tournament "Spring Open"
      Then it is refused with "TournamentForApps.NotText"
