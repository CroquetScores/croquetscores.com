Feature: Telling an app a world ranking player's games

  An app lists the games of a player the world rankings know, through the
  API that lists them (`worldRankingPlayerGames.feature`), and this is what
  it asks: the games of one sport's player, by the id the site gave them,
  those that changed after a moment where the app gives one, a page at a
  time. Which games are a player's, and how each is told, is what keeps them
  (`WorldRankingPlayerGames.ts` in the TypeScript site), so here the games
  are put straight into it and these scenarios say what the asking makes of
  them. Anybody may ask, so it names nobody.

  A page is held to a hundred games, and a size over it is answered as that
  size and not refused, so that an app that asks for more than it may is
  still answered with what it may have. Every page says how many games there
  are in all and when the latest of all of them changed, whichever page it
  is, so that every page of a list says the same of whether the list has
  changed.

  This is converted from the TypeScript site's
  `WorldRankingPlayerGamesForApps.feature`, and says what it says.

  Background:
    Given the application's telling of world ranking players' games
    And the page of games asked for is 1
    And the page size of games asked for is 10

  Rule: A player's games are told in the order they are kept

    Scenario: Every game of a player is told
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      And "Keith Aiton" has the game "second" changed at "2026-03-02T10:00:00.000Z"
      And "Keith Aiton" has the game "third" changed at "2026-03-03T10:00:00.000Z"
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "first"
      And game 2 of the page is "second"
      And game 3 of the page is "third"
      And the page holds 3 games
      And there are 3 games in all
      And the page told is 1
      And the page size told is 10
      And there is no next page
      And the games last changed at "2026-03-03T10:00:00.000Z"

    Scenario: A player with no games is told none
      Given the association croquet player "Keith Aiton" is kept
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 0 games
      And there are 0 games in all
      And there is no next page
      And the games are not said to have changed

    Scenario: Only the games of the player asked about are told
      Given the association croquet player "Keith Aiton" is kept
      And the association croquet player "Bill Aldridge" is kept
      And "Keith Aiton" has the game "Keith's" changed at "2026-03-01T10:00:00.000Z"
      And "Bill Aldridge" has the game "Bill's" changed at "2026-03-02T10:00:00.000Z"
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "Keith's"
      And the page holds 1 games
      And the games last changed at "2026-03-01T10:00:00.000Z"

    Scenario: The latest change is told, whichever game it is
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-05T10:00:00.000Z"
      And "Keith Aiton" has the game "second" changed at "2026-03-02T10:00:00.000Z"
      When the association croquet games of "Keith Aiton" are asked for
      Then the games last changed at "2026-03-05T10:00:00.000Z"

  Rule: Only the games changed after the moment asked about are told

    Scenario: The games changed after the moment are told
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      And "Keith Aiton" has the game "second" changed at "2026-03-02T10:00:00.000Z"
      And "Keith Aiton" has the game "third" changed at "2026-03-03T10:00:00.000Z"
      And the games asked for are those changed since "2026-03-01T10:00:00.000Z"
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "second"
      And game 2 of the page is "third"
      And the page holds 2 games
      And there are 2 games in all

    Scenario: Where none changed after the moment, none are told
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      And the games asked for are those changed since "2026-03-01T10:00:00.000Z"
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 0 games
      And there are 0 games in all
      And the games are not said to have changed

  Rule: The games are told a page at a time

    Scenario: The first page is told, and the next one named
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 5 games
      And the page size of games asked for is 2
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "game 1"
      And game 2 of the page is "game 2"
      And the page holds 2 games
      And there are 5 games in all
      And the page told is 1
      And the page size told is 2
      And the next page is 2

    Scenario: A page in the middle is told
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 5 games
      And the page of games asked for is 2
      And the page size of games asked for is 2
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "game 3"
      And game 2 of the page is "game 4"
      And the page told is 2
      And the next page is 3

    Scenario: The last page holds what is left, and names no next one
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 5 games
      And the page of games asked for is 3
      And the page size of games asked for is 2
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "game 5"
      And the page holds 1 games
      And there are 5 games in all
      And there is no next page

    Scenario: A last page that is full names no next one
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 4 games
      And the page of games asked for is 2
      And the page size of games asked for is 2
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 2 games
      And there is no next page

    Scenario: A page past the last holds nothing, and still says how many there are
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 5 games
      And the page of games asked for is 4
      And the page size of games asked for is 2
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 0 games
      And there are 5 games in all
      And the page told is 4
      And there is no next page

    Scenario: Every page says when the latest of all of them changed
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      And "Keith Aiton" has the game "second" changed at "2026-03-02T10:00:00.000Z"
      And "Keith Aiton" has the game "third" changed at "2026-03-03T10:00:00.000Z"
      And the page size of games asked for is 1
      When the association croquet games of "Keith Aiton" are asked for
      Then game 1 of the page is "first"
      And the games last changed at "2026-03-03T10:00:00.000Z"

    Scenario: A page size over a hundred is held to a hundred
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 101 games
      And the page size of games asked for is 500
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 100 games
      And there are 101 games in all
      And the page size told is 100
      And the next page is 2

    Scenario: A page size of a hundred is answered as asked
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has 100 games
      And the page size of games asked for is 100
      When the association croquet games of "Keith Aiton" are asked for
      Then the page holds 100 games
      And the page size told is 100
      And there is no next page

  Rule: A player is one sport's

    Scenario: A golf croquet player's games are told
      Given the golf croquet player "Jenny Clarke" is kept
      And "Jenny Clarke" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      When the golf croquet games of "Jenny Clarke" are asked for
      Then game 1 of the page is "first"

    Scenario: An association croquet player is not found among golf croquet's
      Given the association croquet player "Keith Aiton" is kept
      And "Keith Aiton" has the game "first" changed at "2026-03-01T10:00:00.000Z"
      When the golf croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PlayerNotFound"

  Rule: What cannot be answered is refused

    Scenario: A player the site does not keep is refused
      Given the association croquet player "Keith Aiton" is not kept
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PlayerNotFound"

    Scenario Outline: A page that is not a whole number is refused
      Given the association croquet player "Keith Aiton" is kept
      And the page of games asked for is <page>
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageNotWhole"

      Examples:
        | page             |
        | 1.5              |
        | 9007199254740992 |

    Scenario Outline: A page before the first is refused
      Given the association croquet player "Keith Aiton" is kept
      And the page of games asked for is <page>
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageOutOfRange"

      Examples:
        | page |
        | 0    |
        | -1   |

    Scenario Outline: A page size that is not a whole number is refused
      Given the association croquet player "Keith Aiton" is kept
      And the page size of games asked for is <size>
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageSizeNotWhole"

      Examples:
        | size             |
        | 2.5              |
        | 9007199254740992 |

    Scenario Outline: A page size of less than one is refused
      Given the association croquet player "Keith Aiton" is kept
      And the page size of games asked for is <size>
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageSizeOutOfRange"

      Examples:
        | size |
        | 0    |
        | -1   |

    Scenario: A page is refused before the player is looked for
      Given the association croquet player "Keith Aiton" is not kept
      And the page of games asked for is 0
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageOutOfRange"

    Scenario: A page is refused before its size
      Given the association croquet player "Keith Aiton" is kept
      And the page of games asked for is 0
      And the page size of games asked for is 0
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageOutOfRange"

    Scenario: A page that is not whole is refused as that before it is refused as before the first
      Given the association croquet player "Keith Aiton" is kept
      And the page of games asked for is -1.5
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageNotWhole"

    Scenario: A page size that is not whole is refused as that before it is refused as less than one
      Given the association croquet player "Keith Aiton" is kept
      And the page size of games asked for is -2.5
      When the association croquet games of "Keith Aiton" are asked for
      Then it is refused with "WorldRankingPlayerGamesForApps.PageSizeNotWhole"
