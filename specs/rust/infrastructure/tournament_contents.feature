@postgres
Feature: What is in a tournament, kept for the API and the pages

  The API tells an app what is in a tournament, and the players' pages lead
  to each of its players. Neither asks the events, so a read model keeps what
  is in it, as the tournament's own events say it.

  A player is kept with their name, the name the world rankings know them by,
  which is their name where none was given, their handicap, who they
  represent, the flag they fly, the slug their page is found by, and whether
  they are archived. Only the players are kept so far: the teams and their
  players, and the competitions, which the TypeScript site keeps beside them,
  come with the operations that add them.

  It is kept event by event, so that an event changes only the rows it is
  about, and it is written from the tournament's own events and none other, so
  no stream has to come before another when the read model is made again. The
  projection is safe to run twice, as rebuilding the read model does.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", and is played in the region "vic" of the country "au".

  Background:
    Given the tournament contents read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: A player is kept as the tournament says them

    Scenario: A player added is kept
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then 1 player is held
      And the player "Sam Someone" is held

    Scenario: A player is kept by their name, which is the world ranking name where none was given
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the world ranking name "Sam Someone"

    Scenario: A player added with a world ranking name keeps it
      Given the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the world ranking name "Samuel Someone"

    Scenario: A player added with a handicap keeps it
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the handicap "5"

    Scenario: A player added with no handicap has none
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with no handicap

    Scenario: A player added who represents a club keeps it
      Given the player "Sam Someone" is to represent "Sydney"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held representing "Sydney"

    Scenario: A player added who represents nothing represents nothing
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held representing nothing

    Scenario: A player added flying a flag keeps it
      Given the player "Sam Someone" is to fly the flag "nz"
      And the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held flying the flag "nz"

    Scenario: A player is kept as the tournament's
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the player "Sam Someone" is added to "Autumn Open"
      When the players of "Spring Open" are read back
      Then 0 players are held

    Scenario: A player renamed is kept under the new name
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone"
      When the players of "Spring Open" are read back
      Then 1 player is held
      And the player "Samuel Someone" is held

    Scenario: A player renamed with no world ranking name is known by the new name
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone"
      When the players of "Spring Open" are read back
      Then the player "Samuel Someone" is held with the world ranking name "Samuel Someone"

    Scenario: A player given a world ranking name keeps it
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is given the world ranking name "Samuel Someone"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the world ranking name "Samuel Someone"

    Scenario: A player given a handicap keeps it
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is given the handicap "-2"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the handicap "-2"

    Scenario Outline: A handicap is kept as the number it is
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is given the handicap "<written>"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the handicap "<held>"

      Examples:
        | written | held |
        | +4      | 4    |
        | 4.0     | 4    |
        | 4.5     | 4.5  |
        | -1.5    | -1.5 |
        | 12.0    | 12   |

    Scenario: A player made to represent a club keeps it
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is made to represent "Sydney"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held representing "Sydney"

    Scenario: A player archived is kept, as archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as archived

    Scenario: A player restored is kept, as not archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as not archived

    Scenario: When a player was last changed is kept
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone" at "2026-09-27T08:30:00.000Z"
      When the players of "Spring Open" are read back
      Then the player "Samuel Someone" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: When a player was archived is kept as when they last changed
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived at "2026-09-27T08:30:00.000Z"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: When a player was restored is kept as when they last changed
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored at "2026-09-28T08:30:00.000Z"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as last changed at "2026-09-28T08:30:00.000Z"

    Scenario: A moment yet to come is kept as now
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone" at "2999-01-01T00:00:00.000Z"
      When the players of "Spring Open" are read back
      Then the player "Samuel Someone" is held as last changed no later than now

    Scenario: What a stream that is not a tournament's says of a player is not kept
      Given a player is added in a stream that is not a tournament's
      When the players of that stream are read back
      Then 0 players are held

  Rule: A player is kept with the slug their page is found by

    The players' pages lead to a player by the slug that finds them within the
    tournament, as the tournament gave it when they were added.

    Scenario: A player is kept with the slug they were added with
      Given the player "Sam Someone" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the slug "sam-someone"

    Scenario: A player renamed keeps the slug they were added with
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone"
      When the players of "Spring Open" are read back
      Then the player "Samuel Someone" is held with the slug "sam-someone"

  Rule: Projecting the same events again changes nothing

    Scenario: A player projected twice is one player
      Given the player "Sam Someone" is added to "Spring Open"
      When its events are projected again
      And the players of "Spring Open" are read back
      Then 1 player is held

    Scenario: A player archived and projected twice is still archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When its events are projected again
      And the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as archived

  Rule: The read model is rebuilt from the events alone

    Scenario: A tournament's players rebuilt are kept as they were
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is archived
      When the read model is rebuilt from the events
      And the players of "Spring Open" are read back
      Then it is rebuilt without failing
      And 2 players are held
      And the player "Sam Someone" is held with the handicap "5"
      And the player "Alex Another" is held as archived

    Scenario: A rebuild forgets what the events do not say
      Given the player "Sam Someone" is added to "Spring Open"
      And a player is kept of "Spring Open" that no event says
      When the read model is rebuilt from the events
      And the players of "Spring Open" are read back
      Then it is rebuilt without failing
      And 1 player is held

  Rule: A player is kept with the id of the world ranking player of their name

    The world rankings' players are kept in a table for each sport
    (`postgres_world_ranking_players.feature`), and a player is looked for, by
    the name the rankings know them by, in the table of their tournament's
    sport. One found is kept with the id the site gave them, as the player of
    that sport; one not found is kept with none, as is any player of a sport
    the rankings keep no players for.

    A name can be two players, as two golf croquet players of one name in
    different countries are. The player is then told apart by who they
    represent, where that is a country that one of them is from, and where it
    is not, by the country the tournament is played in. Where neither says
    which, the player is kept with none, since a guess would give the games of
    one player to another.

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
