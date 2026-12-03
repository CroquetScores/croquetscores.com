@postgres
Feature: The players a search finds, kept for it

  A search of a website finds its players by their names
  (`SearchPlayersOfWebsite.feature` in the TypeScript site), and the player
  dialog offers what players have represented as a manager types
  (`RepresentingMatching.feature`). Neither replays every tournament there is,
  so a read model keeps what a search looks in.

  A player is kept with the name the world rankings know them by, as a search
  looks in it: with its accents off, in lower case, and with whatever separates
  its words made one space. Their own name stands in where they have no world
  ranking name. Each is also kept as the person they are, which is the address
  their world ranking name makes, so that one person's places in many
  tournaments are told from another's. A doubles pair is the one person
  whichever of its two players is written first. Whether a player is archived,
  and everything else about them, is the tournament's to keep
  (`tournament_contents.feature`), and is not kept here: an archiving only
  says when the player last changed. Only the players are kept so far: the
  names of the tournaments and the competitions, which the TypeScript site
  keeps beside them, come with the searches that find them.

  It is kept event by event, as the events say the player is, and a player of
  a team is kept as a player of a tournament is. The projection is safe to
  run twice, as rebuilding the read model does.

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

  Rule: Projecting the same events again changes nothing

    Scenario: A player projected twice is one player
      Given the player "Sam Someone" is added to "Spring Open"
      When its events are projected again
      And the players a search finds are read back
      Then 1 player is held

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
