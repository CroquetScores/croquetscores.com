@postgres
Feature: The names a search finds, kept for it

  A search of a website finds its tournaments, its players and its
  competitions by their names (`search.feature`), and the player dialog
  offers what players have represented as a manager types
  (`representing_matching.feature`). Neither replays every tournament there
  is, so a read model keeps what a search looks in.

  A player is kept with the name the world rankings know them by, as a search
  looks in it: with its accents off, in lower case, and with whatever separates
  its words made one space. Their own name stands in where they have no world
  ranking name. Each is also kept as the person they are, which is the address
  their world ranking name makes, so that one person's places in many
  tournaments are told from another's. A doubles pair is the one person
  whichever of its two players is written first. Whether a player is archived,
  and everything else about them, is the tournament's to keep
  (`read_models/tournament_contents/`), and is not kept here: an archiving only
  says when the player last changed.

  A tournament and a competition, a block, a knockout or a Swiss, are each kept
  with their name as a search looks in it, and with nothing else: the tournament
  itself is held once for every read model (`tournaments.feature`), and so is
  which tournament a competition is in and whether it is archived. Archiving a
  competition can rename it, so that its name can be used again, and it is kept
  by the name it is given then.

  It is kept event by event, as the events say each is, and a player of a
  team is kept as a player of a tournament is. The projection is safe to run
  twice, as rebuilding the read model does.

  Background:
    Given the search read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: A player is kept with their name as a search looks in it

    Scenario: A player added is kept
      Given the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then 1 player is held
      And the player "Sam Someone" is held

    Scenario: A player is kept by their name in lower case
      Given the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as found by "sam someone"

    Scenario: A player's name is kept with its accents off
      Given the player "José Núñez" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "José Núñez" is held as found by "jose nunez"

    Scenario: Whatever separates a player's words is kept as one space
      Given the player "Sam O'Brien-Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam O'Brien-Someone" is held as found by "sam o brien someone"

    Scenario: A player is kept by their world ranking name
      Given the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as found by "samuel someone"

    Scenario: A blank world ranking name is none
      Given the player "Sam Someone" is to have the world ranking name "   "
      And the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as found by "sam someone"

    Scenario: A player renamed is kept by the new name
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone"
      When the players a search finds are read back
      Then the player "Samuel Someone" is held as found by "samuel someone"

    Scenario: A player given a world ranking name is kept by it
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is given the world ranking name "Samuel Someone"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as found by "samuel someone"

    Scenario: A player of a team is kept
      Given the team player "Pat Player" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Pat Player" is held as found by "pat player"

    Scenario: A player of a team renamed is kept by the new name
      Given the team player "Pat Player" is added to "Spring Open"
      And the team player "Pat Player" is renamed "Patricia Player"
      When the players a search finds are read back
      Then the player "Patricia Player" is held as found by "patricia player"

  Rule: A player is kept as the person they are

    Scenario: A player is the person their world ranking name makes
      Given the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as the person "samuel-someone"

    Scenario: A player with no world ranking name is the person their name makes
      Given the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as the person "sam-someone"

    Scenario: A world ranking name no address can be made of leaves the person their name makes
      Given the player "Sam Someone" is to have the world ranking name "— ! —"
      And the player "Sam Someone" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as the person "sam-someone"

    Scenario Outline: A pair is the one person whichever of its players is written first
      Given the player "<pair>" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "<pair>" is held as the person "alex-another--sam-someone"

      Examples:
        | pair                       |
        | Sam Someone & Alex Another |
        | Alex Another & Sam Someone |

    Scenario Outline: A pair's players are in the order of their UTF-16 code units
      Given the player "<pair>" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "<pair>" is held as the person "𠀀--﨎"

      Examples:
        | pair    |
        | 﨎 & 𠀀 |
        | 𠀀 & 﨎 |

    Scenario: A pair who share a last name are each the person of their whole name
      Given the player "Peter & Rosie Landrebe" is added to "Spring Open"
      When the players a search finds are read back
      Then the player "Peter & Rosie Landrebe" is held as the person "peter-landrebe--rosie-landrebe"

    Scenario: A player renamed is the person their new name makes
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone"
      When the players a search finds are read back
      Then the player "Samuel Someone" is held as the person "samuel-someone"

  Rule: Archiving and restoring a player only says when they last changed

    Scenario: A player archived keeps their name and when it happened
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived at "2026-09-27T08:30:00.000Z"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as last changed at "2026-09-27T08:30:00.000Z"
      And the player "Sam Someone" is held as found by "sam someone"

    Scenario: A player restored keeps when it happened
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored at "2026-09-28T08:30:00.000Z"
      When the players a search finds are read back
      Then the player "Sam Someone" is held as last changed at "2026-09-28T08:30:00.000Z"

    Scenario: A player of a team archived keeps when it happened
      Given the team player "Pat Player" is added to "Spring Open"
      And the team player "Pat Player" is archived at "2026-09-27T08:30:00.000Z"
      When the players a search finds are read back
      Then the player "Pat Player" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A player of a team restored keeps when it happened
      Given the team player "Pat Player" is added to "Spring Open"
      And the team player "Pat Player" is restored at "2026-09-28T08:30:00.000Z"
      When the players a search finds are read back
      Then the player "Pat Player" is held as last changed at "2026-09-28T08:30:00.000Z"

    Scenario: When a player was renamed is kept
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone" at "2026-09-27T08:30:00.000Z"
      When the players a search finds are read back
      Then the player "Samuel Someone" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A moment yet to come is kept as now
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is renamed "Samuel Someone" at "2999-01-01T00:00:00.000Z"
      When the players a search finds are read back
      Then the player "Samuel Someone" is held as last changed no later than now

  Rule: A tournament is kept with its name as a search looks in it

    Scenario: A tournament created is kept
      When the names a search finds are read back
      Then a tournament is held as found by "spring open"

    Scenario: A tournament's name is kept with its accents off
      Given a tournament "Copa José Núñez" to start on "2026-10-03"
      And "Copa José Núñez" is created by the account for "organiser@example.com"
      When the names a search finds are read back
      Then a tournament is held as found by "copa jose nunez"

    Scenario: A tournament renamed is kept by the new name
      Given "Spring Open" is renamed "Autumn Classic"
      When the names a search finds are read back
      Then a tournament is held as found by "autumn classic"

    Scenario: A tournament renamed is not kept by the name it had
      Given "Spring Open" is renamed "Autumn Classic"
      When the names a search finds are read back
      Then no tournament is held as found by "spring open"

    Scenario: When a tournament was renamed is kept
      Given "Spring Open" is renamed "Autumn Classic" at "2026-09-27T08:30:00Z"
      When the names a search finds are read back
      Then the tournament found by "autumn classic" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A tournament's moment yet to come is kept as now
      Given "Spring Open" is renamed "Autumn Classic" at "2999-01-01T00:00:00Z"
      When the names a search finds are read back
      Then the tournament found by "autumn classic" is held as last changed no later than now

  Rule: A competition is kept with its name as a search looks in it

    Background:
      Given "Spring Open" has a competition "Block A" that counts towards the world rankings

    Scenario: A competition added is kept
      When the names a search finds are read back
      Then a competition is held as found by "block a"

    Scenario: A competition renamed is kept by the new name
      Given the competition "Block A" of "Spring Open" is renamed "Pool One" at "2026-09-27T08:30:00.000Z"
      When the names a search finds are read back
      Then a competition is held as found by "pool one"

    Scenario: A competition renamed is not kept by the name it had
      Given the competition "Block A" of "Spring Open" is renamed "Pool One" at "2026-09-27T08:30:00.000Z"
      When the names a search finds are read back
      Then no competition is held as found by "block a"

    Scenario: When a competition was renamed is kept
      Given the competition "Block A" of "Spring Open" is renamed "Pool One" at "2026-09-27T08:30:00.000Z"
      When the names a search finds are read back
      Then the competition found by "pool one" is held as last changed at "2026-09-27T08:30:00.000Z"

    Scenario: A competition's moment yet to come is kept as now
      Given the competition "Block A" of "Spring Open" is renamed "Pool One" at "2999-01-01T00:00:00.000Z"
      When the names a search finds are read back
      Then the competition found by "pool one" is held as last changed no later than now

    Scenario: A knockout added is kept
      Given "Spring Open" has a knockout "Finals"
      When the names a search finds are read back
      Then a competition is held as found by "finals"

    Scenario: A Swiss added is kept
      Given "Spring Open" has a swiss "Swiss Rounds"
      When the names a search finds are read back
      Then a competition is held as found by "swiss rounds"

    Scenario: A knockout renamed is kept by the new name
      Given "Spring Open" has a knockout "Finals"
      And the competition "Finals" of "Spring Open" is renamed "Playoffs" at "2026-09-27T08:30:00.000Z"
      When the names a search finds are read back
      Then a competition is held as found by "playoffs"

    Scenario: A Swiss renamed is kept by the new name
      Given "Spring Open" has a swiss "Swiss Rounds"
      And the competition "Swiss Rounds" of "Spring Open" is renamed "Swiss Ladder" at "2026-09-27T08:30:00.000Z"
      When the names a search finds are read back
      Then a competition is held as found by "swiss ladder"

    Scenario: A competition archived under another name is kept by it
      Given "Spring Open" has its competition "Block A" archived as "Block A (1)"
      When the names a search finds are read back
      Then a competition is held as found by "block a 1"

    Scenario: A competition archived under its own name keeps it
      Given "Spring Open" has its competition "Block A" archived
      When the names a search finds are read back
      Then a competition is held as found by "block a"

  Rule: Projecting the same events again changes nothing

    Scenario: A player projected twice is one player
      Given the player "Sam Someone" is added to "Spring Open"
      When its events are projected again
      And the players a search finds are read back
      Then 1 player is held

    Scenario: A tournament projected twice is one tournament
      When its events are projected again
      And the names a search finds are read back
      Then 1 tournament is held to be found

    Scenario: A competition projected twice is one competition
      Given "Spring Open" has a competition "Block A" that counts towards the world rankings
      When its events are projected again
      And the names a search finds are read back
      Then 1 competition is held to be found

  Rule: The read model is rebuilt from the events alone

    Scenario: The players rebuilt are kept as they were
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is renamed "Alexandra Another"
      When the read model is rebuilt from the events
      And the players a search finds are read back
      Then it is rebuilt without failing
      And 2 players are held
      And the player "Alexandra Another" is held as found by "alexandra another"

    Scenario: A rebuild forgets what the events do not say
      Given the player "Sam Someone" is added to "Spring Open"
      And a player is kept for a search that no event says
      When the read model is rebuilt from the events
      And the players a search finds are read back
      Then it is rebuilt without failing
      And 1 player is held

    Scenario: The tournaments rebuilt are kept as they were
      Given "Spring Open" is renamed "Autumn Classic"
      When the read model is rebuilt from the events
      And the names a search finds are read back
      Then a tournament is held as found by "autumn classic"

    Scenario: The competitions rebuilt are kept as they were
      Given "Spring Open" has a competition "Block A" that counts towards the world rankings
      And "Spring Open" has its competition "Block A" archived as "Block A (1)"
      When the read model is rebuilt from the events
      And the names a search finds are read back
      Then a competition is held as found by "block a 1"

    Scenario: A rebuild forgets the tournaments the events do not say
      Given a tournament is kept for a search that no event says
      When the read model is rebuilt from the events
      And the names a search finds are read back
      Then 1 tournament is held to be found

    Scenario: A rebuild forgets the competitions the events do not say
      Given a competition is kept for a search that no event says
      When the read model is rebuilt from the events
      And the names a search finds are read back
      Then 0 competitions are held to be found

  Rule: A person's page reads that person's players and nobody else's

    The page of a person (`player_of_website.feature`) read every player of
    every tournament to find the few that were theirs, so it took as long for
    somebody who had played once as for somebody who had played in hundreds.
    What is held here is how much is read, and not how long it takes, which
    would say more about the computer the scenario ran on.

    Postgres plans a question afresh the first few times a connection asks it
    and may then settle on one plan for every asking, which can be a worse one.
    The site keeps its connections, so a page is held to the same after it has
    been asked for many times as it is the first time.

    Background:
      Given the player "Sam Someone" is added to "Spring Open"
      And the team player "Pat Player" is added to "Spring Open"
      And 5000 other players are kept in "Spring Open"
      And 5000 other team players are kept in "Spring Open"

    Scenario: The page of a player reads few players
      When the page of the person "sam-someone" is asked for
      Then no more than 10 players are read to answer it

    Scenario: The page of a player of a team reads few players
      When the page of the person "pat-player" is asked for
      Then no more than 10 players are read to answer it

    Scenario: The page still reads few players once it has been asked for many times
      Given the page of the person "sam-someone" has been asked for 10 times on one connection
      When the page of the person "sam-someone" is asked for on that connection
      Then no more than 10 players are read to answer it

    Scenario: The page has the tournament of a player
      When the page of the person "sam-someone" is asked for
      Then the page has the tournament "Spring Open"

    Scenario: The page has the tournament of a player of a team
      When the page of the person "pat-player" is asked for
      Then the page has the tournament "Spring Open"
