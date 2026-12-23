@postgres
Feature: A tournament's players are kept with the world ranking players they are

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `players.feature`, beside it.

  Background:
    Given the tournament contents read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: A player is kept with the id of the world ranking player of their name

    The world rankings' players are kept in a table for each sport
    (`postgres/world_ranking_players.feature`), and a player is looked for, by
    the name the rankings know them by, in the table of their tournament's
    sport. One found is kept with the id the site gave them, as the player of
    that sport; one not found is kept with none, as is any player of a sport
    the rankings keep no players for.

    A name can be two players, as two golf croquet players of one name in
    different countries are. The player is then told apart by who they
    represent, where that is a country that one of them is from, and where it
    is not, by the country the tournament is played in. Where neither says
    which, the player is kept with none, since a guess would give the games of
    one player to another. A team's player is told apart by their team, which
    is called by a country's name or its letters where it is that country's.

    The id is looked for again whenever what it is looked for by changes: the
    player's world ranking name or what they represent, and the tournament's
    sport or country. A player archived by the rankings is still found, since
    the site has met them.

    Background:
      Given a tournament "Golf Open" to start on "2026-10-03"
      And "Golf Open" to be for the sport "gc"
      And "Golf Open" to be played in the country "england"
      And "Golf Open" to be played in the region "ber"
      And "Golf Open" is created by the account for "organiser@example.com"

    Scenario: An association croquet player the rankings know is kept with their number
      Given the association croquet rankings know player 3 as "Sam Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as association croquet player 3
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A player is looked for by their world ranking name
      Given the association croquet rankings know player 3 as "Samuel Someone"
      And the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as association croquet player 3
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A player the rankings do not know is kept with no number
      Given the association croquet rankings know player 3 as "Sam Someone"
      And the player "Pat Player" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Pat Player" is held as no association croquet player
      And the player "Pat Player" is held as no golf croquet player

    Scenario: A golf croquet player the rankings know is kept with their number
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 4
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A player is not looked for among the other sport's players
      Given the golf croquet rankings know player 4 as "Sam Someone"
      And golf croquet player 4 is from "england"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as no association croquet player
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A player of a sport the rankings keep no players for is kept with no number
      Given a tournament "Gateball Open" to start on "2026-10-03"
      And "Gateball Open" to be for the sport "gb"
      And "Gateball Open" is created by the account for "organiser@example.com"
      And the association croquet rankings know player 3 as "Sam Someone"
      And the player "Sam Someone" is added to "Gateball Open"
      When the players of "Gateball Open" are read back
      Then the player "Sam Someone" is held as no association croquet player
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A player the rankings have archived is still found
      Given the association croquet rankings know player 3 as "Sam Someone"
      And the association croquet rankings have archived player 3
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as association croquet player 3
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A name two players share is told apart by the country the player represents
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And the player "Ivor Brand" is to represent "Wales"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 5
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A country is understood in the letters the golf croquet list uses
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And the player "Ivor Brand" is to represent "WAL"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 5
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A name two players share is told apart by the tournament's country where the player represents no country
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And the player "Ivor Brand" is to represent "Surrey Croquet Club"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 4
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A name two players share is told apart by the tournament's country where the player represents nobody
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 4
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A name two players share is kept with no number where nothing tells them apart
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "wales"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "nz"
      And the player "Ivor Brand" is to represent "Surrey Croquet Club"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as no association croquet player
      And the player "Ivor Brand" is held as no golf croquet player

    Scenario: A name only one player has is found whatever the player represents
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the player "Ivor Brand" is to represent "Wales"
      And the player "Ivor Brand" is added to "Golf Open"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 4
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A player given another world ranking name is looked for again
      Given the association croquet rankings know player 3 as "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is given the world ranking name "Samuel Someone"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as association croquet player 3
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A player made to represent another country is looked for again
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "nz"
      And the player "Ivor Brand" is to represent "England"
      And the player "Ivor Brand" is added to "Golf Open"
      And the player "Ivor Brand" is made to represent "New Zealand"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 5
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A player is looked for again when the tournament is played in another country
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And the player "Ivor Brand" is added to "Golf Open"
      And "Golf Open" is updated to be played in the country "wales"
      When the players of "Golf Open" are read back
      Then the player "Ivor Brand" is held as golf croquet player 5
      And the player "Ivor Brand" is held as no association croquet player

    Scenario: A player is looked for again when the tournament is for another sport
      Given the association croquet rankings know player 3 as "Sam Someone"
      And the player "Sam Someone" is added to "Spring Open"
      And "Spring Open" is updated to be for the sport "gb"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as no association croquet player
      And the player "Sam Someone" is held as no golf croquet player

    Scenario: A team's player is looked for among the sport's players
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And "Golf Open" is played by teams
      And the team "Fairways" is added to "Golf Open" with the short name "FWY"
      And the player "Ivor Brand" is added to the team "Fairways" of "Golf Open"
      When the players of the team "Fairways" of "Golf Open" are read back
      Then the team's player "Ivor Brand" is held as golf croquet player 4
      And the team's player "Ivor Brand" is held as no association croquet player

    Scenario: A team's player is told apart by the country their team is called
      Given the golf croquet rankings know player 4 as "Ivor Brand"
      And golf croquet player 4 is from "england"
      And the golf croquet rankings know player 5 as "Ivor Brand"
      And golf croquet player 5 is from "wales"
      And "Golf Open" is played by teams
      And the team "Wales" is added to "Golf Open" with the short name "WAL"
      And the player "Ivor Brand" is added to the team "Wales" of "Golf Open"
      When the players of the team "Wales" of "Golf Open" are read back
      Then the team's player "Ivor Brand" is held as golf croquet player 5
      And the team's player "Ivor Brand" is held as no association croquet player

  Rule: A player is kept with the world ranking player they are tied to

    A player whose world ranking name was chosen as one of the world ranking
    players is tied to them, by the site's id for them
    (`domain/tournaments/tournament/add_player`), and is kept with that id, so
    that the dialog that corrects them is told it and keeps it. A player tied
    to nobody is kept with none. The tie is kept as the tournament says it
    and is not looked for: the id of the world ranking player of their name is
    kept beside it, looked for as it always is. Every player kept before
    players were tied was tied to nobody, as their events say, so nothing is
    filled in for them. A player anonymised is kept tied to nobody, as they are
    kept as no player of either sport's rankings, since the tie says who in the
    rankings they are (`domain/tournaments/tournament/anonymise_player`).

    Scenario: A player added tied to a world ranking player is kept with them
      Given the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A player added tied to nobody is kept with none
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held tied to no world ranking player

    Scenario: A player updated to be tied to nobody is kept with none
      Given the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is updated to be tied to no world ranking player
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held tied to no world ranking player

    Scenario: A team's player added tied to a world ranking player is kept with them
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to the team "Australia" of "Spring Open"
      When the players of the team "Australia" of "Spring Open" are read back
      Then the team's player "Sam Someone" is held tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: An anonymised player is kept with no world ranking player
      Given the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is anonymised
      When the players of "Spring Open" are read back
      Then the player who was "Sam Someone" is held tied to no world ranking player

    Scenario: An anonymised team's player is kept with no world ranking player
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to the team "Australia" of "Spring Open"
      And the player "Sam Someone" of the team "Australia" of "Spring Open" is anonymised
      When the players of the team "Australia" of "Spring Open" are read back
      Then the team's player who was "Sam Someone" is held tied to no world ranking player

    Scenario: A player whose world ranking name followed a rename is kept with the new name, still tied
      Given the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to "Spring Open"
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Samuel Someone" is followed in "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the world ranking name "Samuel Someone"
      And the player "Sam Someone" is held tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A team's player whose world ranking name followed a rename is kept with the new name
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Sam Someone" is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is added to the team "Australia" of "Spring Open"
      And the rename of "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e" to "Samuel Someone" is followed in "Spring Open"
      When the players of the team "Australia" of "Spring Open" are read back
      Then the team's player "Sam Someone" is held with the world ranking name "Samuel Someone"
