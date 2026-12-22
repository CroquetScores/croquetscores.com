@postgres
Feature: What is in a tournament, kept for the API and the pages

  The API tells an app what is in a tournament, and the players' pages lead
  to each of its players. Neither asks the events, so a read model keeps what
  is in it, as the tournament's own events say it.

  A player is kept with their name, the name the world rankings know them by,
  which is their name where none was given, their handicap, who they
  represent, the flag they fly, the slug their page is found by, their order
  in the tournament, and whether they are archived. A team is kept with its
  name, its short name, its place and whether it is archived, and each of its
  players as a player is. A competition is kept, in the table of competitions
  every read model of tournaments is built on (`tournaments.feature`), with
  its name, which kind it is (a block, a Swiss, a knockout or a test), its
  slug, its place in the tournament's order, and, for a test, its two teams.
  A test is called by its two teams' short names, and another when either
  team is called another.

  What the tables hold of a player is read back from them. What an app is told
  of a tournament, and of one of its competitions, is asked of the read model
  as the API asks it, and what the players' pages are told is asked as they
  ask it (`read_models/tournament_pages.feature`).

  It is kept event by event, so that an event changes only the rows it is
  about: a player added is a row of players and nothing else. It is written
  from the tournament's own events and none other, so no stream has to come
  before another when the read models are made again. The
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

  Rule: A player is kept in the tournament's order

    A manager puts a tournament's players in an order of its own
    (`move_player.feature`), which the tournament keeps as whole numbers that
    start 10,000 apart. Each of its events that puts a player somewhere says
    where: a player added is put last, a player moved is given an order
    between the two they now come between, a player archived is put last, and
    players spaced out again are put 10,000 apart in the order they were in. A
    player restored keeps the order they were archived with. The read model
    keeps each player's order as the last of these says it, so that an app can
    be told the players in the order the tournament has them.

    Scenario: A player added is kept with the order they were added with
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      When the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 20000

    Scenario: A player moved is kept with the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      When the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 5000

    Scenario: Players spaced out are kept with the orders they were spaced out to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      And the players of "Spring Open" are spaced out
      When the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 10000
      And the player "Sam Someone" is held with the order 20000

    Scenario: A player moved after the players were spaced out is kept with the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the players of "Spring Open" are spaced out
      And the player "Alex Another" is moved up
      When the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 5000

    Scenario: A player archived is kept with the order that puts them last
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the order 30000

    Scenario: A player restored keeps the order they were archived with
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored
      When the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the order 30000

  Rule: A tournament's players are read for an app as they are kept

    An app is told of the players in use, in the tournament's order, each with
    their place in it, the first being 1. A place is counted among the players
    in use, so an archived player takes none, and it is not the order as kept,
    so that it says the order plainly and stays the same when the players are
    spaced out again.

    Scenario: A player is read with the world ranking name they are known by
      Given the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Sam Someone" is read with the world ranking name "Samuel Someone"

    Scenario: A player is read with their handicap as the number it is
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Sam Someone" is read with the handicap "5"

    Scenario: A player with no handicap is read with none
      Given the player "Sam Someone" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Sam Someone" is read with no handicap

    Scenario: A player is read with what they represent
      Given the player "Sam Someone" is to represent "Melbourne"
      And the player "Sam Someone" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Sam Someone" is read representing "Melbourne"

    Scenario: A player archived is not read
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When "Spring Open" is read for an app
      Then the players read are "Alex Another"

    Scenario: A player restored is read again
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored
      When "Spring Open" is read for an app
      Then the players read are "Sam Someone"

    Scenario: The players are read in the tournament's order
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the players read are "Sam Someone" and "Alex Another"

    Scenario: A player moved is read in their new place
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      When "Spring Open" is read for an app
      Then the players read are "Alex Another" and "Sam Someone"

    Scenario: A player restored is read after the players who were in use when they were archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored
      When "Spring Open" is read for an app
      Then the players read are "Alex Another" and "Sam Someone"

    Scenario: A player is read with their place
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Alex Another" is read with the place 2

    Scenario: An archived player takes no place
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When "Spring Open" is read for an app
      Then the player "Alex Another" is read with the place 1

    Scenario: A player keeps their place when the players are spaced out
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      And the players of "Spring Open" are spaced out
      When "Spring Open" is read for an app
      Then the player "Alex Another" is read with the place 1

    Scenario: A player added to another tournament is not read
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the player "Sam Someone" is added to "Autumn Open"
      When "Spring Open" is read for an app
      Then no players are read

    Scenario: A player added changes no competition
      Given a block called "Block A" is added to "Spring Open"
      And the player "Sam Someone" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A"

  Rule: A team and its players are kept as the tournament says them

    Background:
      Given "Spring Open" is played by teams

    Scenario: A team added is kept
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: A team is kept with its short name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the short name "AUS"

    Scenario: A team renamed is kept under the new name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is renamed "Aussies"
      When "Spring Open" is read for an app
      Then the teams read are "Aussies"

    Scenario: A team given a short name keeps it
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is given the short name "AU"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the short name "AU"

    Scenario: A team archived is not read
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the team "Australia" of "Spring Open" is archived
      When "Spring Open" is read for an app
      Then the teams read are "England"

    Scenario: A team restored is read again
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is archived
      And the team "Australia" of "Spring Open" is restored
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: The teams are read in the tournament's order
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      When "Spring Open" is read for an app
      Then the teams read are "Australia" and "England"

    Scenario: A team moved is read in its new place
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the team "England" of "Spring Open" is moved up
      When "Spring Open" is read for an app
      Then the teams read are "England" and "Australia"

    Scenario: A team added with an order that is not whole is refused
      When the team "Australia" is added to "Spring Open" with its order written as 15000.5
      Then projecting it is refused

    Scenario: A team added with an order written with nothing after the point is kept
      Given the team "Australia" is added to "Spring Open" with its order written as 15000.0
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: A player of a team is kept
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Pat Player"

    Scenario: A player of a team is kept with the world ranking name they are known by
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Pat Player" of the team "Australia" is read with the world ranking name "Pat Player"

    Scenario: A player of a team renamed is kept under the new name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is renamed "Patrick Player"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Patrick Player"

    Scenario: A player of a team archived is not read
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is archived
      When "Spring Open" is read for an app
      Then the team "Australia" is read with no players

    Scenario: A player of a team restored is read again
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is archived
      And the player "Pat Player" of the team "Australia" of "Spring Open" is restored
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Pat Player"

    Scenario: The players of a team are read by name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Sam Someone" is added to the team "Australia" of "Spring Open"
      And the player "Alex Another" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Alex Another" and "Sam Someone"

  Rule: A competition is kept as the tournament says it

    Scenario: A block is kept with its name and kind
      Given a block called "Block A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Block A" is read as a block

    Scenario: A Swiss is kept as a Swiss
      Given a Swiss called "Swiss A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Swiss A" is read as a swiss

    Scenario: A knockout is kept as a knockout
      Given a knockout called "Knockout A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Knockout A" is read as a knockout

    Scenario: A competition is kept where its page is found
      Given a block called "Block A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Block A" is read at the address "2026/ac/spring-open/competitions/block-a"

    Scenario: A block renamed is kept under the new name
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" of "Spring Open" is renamed "Block Z"
      When "Spring Open" is read for an app
      Then the competitions read are "Block Z"

    Scenario: A renamed competition is still found where it was
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" of "Spring Open" is renamed "Block Z"
      When "Spring Open" is read for an app
      Then the competition "Block Z" is read at the address "2026/ac/spring-open/competitions/block-a"

    Scenario: The competitions are read in the tournament's order
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A" and "Block B"

    Scenario: A competition moved is read in its new place
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block B" is moved up in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block B" and "Block A"

    Scenario: A competition archived is not read
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block B"

    Scenario: A competition restored is read again, as it was named when it was archived
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      And the block "Block A" is restored in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A (1)"

    Scenario: A competition archived is given a number after its name so that the name can be used again
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      And a block called "Block A" is added again to "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A"

    Scenario: A competition of another tournament is not read
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a block called "Block A" is added to "Autumn Open"
      When "Spring Open" is read for an app
      Then no competitions are read

  Rule: A test is called by its two teams' short names

    Background:
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"

    Scenario: A test is kept as a test
      Given the test between "Australia" and "England" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "AUS v ENG" is read as a test

    Scenario: A test is kept where its page is found
      Given the test between "Australia" and "England" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "AUS v ENG" is read at the address "2026/ac/spring-open/tests/aus-v-eng"

    Scenario: A test is called another name when a team is
      Given the test between "Australia" and "England" is added to "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      When "Spring Open" is read for an app
      Then the competitions read are "AUS v EN"

    Scenario: A test archived is not called another name when a team is
      Given the test between "Australia" and "England" is added to "Spring Open"
      And the test "AUS v ENG" is archived in "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      And the test "AUS v ENG" is restored in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "AUS v ENG (1)"

  Rule: What is read is of the tournament asked for

    Scenario: A tournament there is not is not read
      When a tournament there is not is read for an app
      Then no tournament is read

    Scenario: A tournament archived is not read
      Given "Spring Open" is archived
      When "Spring Open" is read for an app
      Then no tournament is read

    Scenario: A tournament on another website is not read
      When "Spring Open" is read for an app on the website "gateballscores.com"
      Then no tournament is read

    Scenario: A competition is read of its own tournament
      Given a block called "Block A" is added to "Spring Open"
      When the competition "Block A" of "Spring Open" is read for an app
      Then the competition is found

    Scenario: A competition archived is not found
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      When the competition "Block A" of "Spring Open" is read for an app
      Then no competition is found

    Scenario: A competition of another tournament is not found
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a block called "Block A" is added to "Autumn Open"
      When the competition "Block A" of "Autumn Open" is read for an app as one of "Spring Open"
      Then no competition is found

    Scenario: A competition of a tournament there is not is not found
      When a competition of a tournament there is not is read for an app
      Then no tournament is found

  Rule: A tournament's players are kept as its players' pages find them

    The players' pages (`read_models/tournament_pages.feature`) lead to a player by the
    slug that finds them within the tournament, as the tournament gave it when
    they were added.

    Scenario: A player of a team is kept with the slug that finds them
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      When the people of "Spring Open" are read back for its pages
      Then the player "Pat Player" of the team "Australia" is read with the slug "pat-player"

    Scenario: A player of a team is kept with the slug they were added with, though they are renamed
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is renamed "Patricia Player"
      When the people of "Spring Open" are read back for its pages
      Then the player "Patricia Player" of the team "Australia" is read with the slug "pat-player"

    Scenario: A player archived is kept, as archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When the people of "Spring Open" are read back for its pages
      Then the player "Sam Someone" is read as archived

    Scenario: A team's player archived is kept, as archived
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is archived
      When the people of "Spring Open" are read back for its pages
      Then the player "Pat Player" of the team "Australia" is read as archived

  Rule: A player kept before their slug was is read back only where nobody is sent to them

    A player's slug is what a page leads to them by, so a player a reader is
    sent to who has none would be led to the wrong page. The read models are
    made again to give them one, and until then the pages are refused rather
    than wrong. An archived player is sent to by nobody, so one without a slug
    is no reason to refuse the page of everybody else.

    Scenario: An archived player with no slug kept is still read back
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the slug kept for "Sam Someone" of "Spring Open" is lost
      When the people of "Spring Open" are read back for its pages
      Then the player "Sam Someone" is read with no slug

    Scenario: A player with no slug kept is not read back
      Given the player "Sam Someone" is added to "Spring Open"
      And the slug kept for "Sam Someone" of "Spring Open" is lost
      When the people of "Spring Open" are read back for its pages
      Then the people are not read back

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

    Scenario: A competition projected twice is one competition
      Given a block called "Block A" is added to "Spring Open"
      When its events are projected again
      And "Spring Open" is read for an app
      Then the competitions read are "Block A"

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

    Scenario: A tournament's contents rebuilt are read as they were
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is archived
      And a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block B" is moved up in "Spring Open"
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the players read are "Sam Someone"
      And the player "Sam Someone" is read with the handicap "5"
      And the competitions read are "Block B" and "Block A"

    Scenario: A tournament's players rebuilt are read in the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the players read are "Alex Another" and "Sam Someone"

    Scenario: A tournament played by teams rebuilt is read as it was
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the test between "Australia" and "England" is added to "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the teams read are "Australia" and "England"
      And the team "Australia" is read with the players "Pat Player"
      And the competitions read are "AUS v EN"

    Scenario: A rebuild with the competitions' streams first is read as it was
      Given a block called "Block A" is added to "Spring Open"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the competitions read are "Block A"

  Rule: A player kept before their order was is given it from the events

    The read model kept no order for a player before, so the players already
    kept are given theirs from the tournament's events as the database is
    migrated, each the order the last event that put them somewhere says, as
    projecting those events would. An app is then told them in the tournament's
    order without the read models being made again. The migration only reads
    the events, and changes none.

    Scenario: A player kept before their order was is given the order they were added with
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 20000

    Scenario: A player kept before their order was is given the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 5000

    Scenario: Players kept before their order was are given the orders they were spaced out to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      And the players of "Spring Open" are spaced out
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 10000
      And the player "Sam Someone" is held with the order 20000

    Scenario: A player moved after the players were spaced out is given the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the players of "Spring Open" are spaced out
      And the player "Alex Another" is moved up
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And the players of "Spring Open" are read back
      Then the player "Alex Another" is held with the order 5000

    Scenario: A player archived before their order was kept is given the order that put them last
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And the players of "Spring Open" are read back
      Then the player "Sam Someone" is held with the order 30000

    Scenario: Players kept before their order was are read for an app in the tournament's order
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      And the players of "Spring Open" were kept before their order was
      When the database is migrated to keep the players' order
      And "Spring Open" is read for an app
      Then the players read are "Alex Another" and "Sam Someone"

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
