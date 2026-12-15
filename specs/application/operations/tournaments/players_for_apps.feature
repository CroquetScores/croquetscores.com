@postgres
Feature: The players of a competition, for apps

  An app that follows a tournament asks for the players of one of its
  competitions, by the tournament's id and the competition's id, on the
  website being read. It is told them in the competition's order, which in a
  knockout is its draw, so that an app that makes the draw can see what the
  site has, and put a player or a bye in another place
  (`move_competition_player.feature`).

  Every player entered is told, the withdrawn among them, and every bye, each
  with their place, the first being 1. A place counts every entry, byes and
  withdrawn players included, since a withdrawn player keeps their place in a
  knockout's draw, and it is the place an app names to put a player or a bye
  somewhere else. A player is told by their id in the competition and by the
  id the tournament keeps them by, with the name the tournament calls them
  now, and whether they have withdrawn. A bye is told as a bye, with no name
  and with its order, since every bye has the same id and its order is what
  names it to the actions on a competition's players.

  A tournament id the website has no tournament in use by is refused as
  `PlayersForApps.NoSuchTournament`, and so is an archived tournament's. A
  competition id the tournament has no competition in use by is refused as
  `PlayersForApps.NoSuchCompetition`, and so is an archived competition's, as
  the games of a competition are (`games_for_apps.feature`).

  What an app is told is read of the read models alone, and not of the
  events. The players of a competition are for anybody, as its games are,
  since the draw is already on the knockout's page, so nobody need be signed
  in to ask, and every scenario here asks with nobody signed in.

  Entering players and byes, moving and withdrawing them are other
  operations, so the scenarios do them as the tournament's manager would.
  They run against Postgres, with the application's event store and read
  models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And "organiser@example.com" has added the knockout "Final Stage"
    And the competition looked at is "Final Stage"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition
    And a bye is entered in the competition

  Rule: The players are told in the competition's order, each with their place

    Scenario: Every player and bye entered is told
      When an app asks for the players of the competition
      Then 4 players are told

    Scenario: The first in the order is told first
      When an app asks for the players of the competition
      Then the first player told is "Sam Someone"

    Scenario: A player is told with their place
      When an app asks for the players of the competition
      Then the player told as "Alex Another" has the place 2

    Scenario: A player moved is told in the place they were moved to
      Given "Sam Someone" is moved down in the competition
      When an app asks for the players of the competition
      Then the first player told is "Alex Another"

    Scenario: A player is told by the id the tournament keeps them by
      When an app asks for the players of the competition
      Then the player told as "Sam Someone" is told by the id of "Sam Someone"

    Scenario: A withdrawn player is told as withdrawn
      Given "Alex Another" has withdrawn from the competition
      When an app asks for the players of the competition
      Then the player told as "Alex Another" has withdrawn

    Scenario: A withdrawn player keeps their place
      Given "Alex Another" has withdrawn from the competition
      When an app asks for the players of the competition
      Then the player told as "Alex Another" has the place 2

  Rule: A bye is told in its place

    Scenario: A bye is told in its place
      When an app asks for the players of the competition
      Then the fourth player told is a bye

    Scenario: A bye is told with its order
      When an app asks for the players of the competition
      Then the bye told has the order 40000

    Scenario: A bye is told with no name
      When an app asks for the players of the competition
      Then the bye told has no name

  Rule: An id with no tournament or competition in use is refused

    Scenario: A tournament there is not is refused
      When an app asks for the players of a competition of a tournament there is not
      Then it is refused with "PlayersForApps.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When an app asks for the players of the competition
      Then it is refused with "PlayersForApps.NoSuchTournament"

    Scenario: A competition the tournament does not have is refused
      When an app asks for the players of a competition the tournament does not have
      Then it is refused with "PlayersForApps.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given the competition is archived
      When an app asks for the players of the competition
      Then it is refused with "PlayersForApps.NoSuchCompetition"

  Rule: The players are told from the read models alone

    The read models keep what an app is told, so asking reads none of the
    tournament's or the competitions' events. Taking the events away and
    asking again shows that nothing here still reads them.

    Scenario: A player is told with no events kept
      Given the kept events are gone
      When an app asks for the players of the competition
      Then the first player told is "Sam Someone"

    Scenario: A bye is told with no events kept
      Given the kept events are gone
      When an app asks for the players of the competition
      Then the fourth player told is a bye
