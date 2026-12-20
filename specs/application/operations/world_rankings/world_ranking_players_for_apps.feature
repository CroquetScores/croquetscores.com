@postgres
Feature: A sport's world ranking players, for an app

  An app that follows the sport asks the API for the players the world rankings
  know, and the application answers it: a sport's players as the site keeps
  them, a page at a time. The players are kept from the rankings' own lists
  (`import_world_ranking_players.feature`), a sport's apart from the other's, so
  a sport's players are answered and never the other's. Which sport is asked for
  is the API's to make sense of, so a sport that has no world rankings cannot be
  asked for here.

  Archived players are answered as well, each saying when they were archived,
  since an app that already lists a player has to be told that the rankings
  no longer list them. They are answered in the order of their names, and two
  golf croquet players of one name, from different countries, in the order of
  their world ranking numbers, so that a page asked for twice holds the same
  players and a list read a page at a time never repeats or skips one.

  Of each player is answered the site's own identifier for them, which stays
  theirs when the rankings change their number, their world ranking number,
  their name, the country they are from where the site knows it, when they
  last changed and when they were archived, where they were.

  An app that reads the list again asks only for what changed since the last
  time, and is answered those changed after that moment, not at it. The
  moment it last read was answered as when the list last changed, so a player
  changed at that moment is one it was already told of.

  An answer is a page, with how many there are in all, the page it is, how
  many a page holds, and the page after it where there is one. A sport has a
  few thousand players at most, so the page is cut from all of them rather
  than asked of the database, which is asked once. A page holds no more than
  100, and a size asked for over it is answered as 100 and not refused, so
  that an app that asks for more than it may is still answered with what it
  may have.

  When the list last changed is that of the latest of all of them that are
  answered, on every page, so that every page of a list says the same of
  whether the list has changed. Where none are answered, nothing is said of
  when the list last changed. A moment is answered to the millisecond, as the
  site holds one, and what is kept beyond it is dropped rather than rounded.

  A page and its size are counted from 1, and what cannot be asked is refused
  by its own code rather than asked of the database. The players are the
  world rankings' own, which they publish, so nobody need be signed in to
  ask. Where a scenario says nothing of the page, the first is asked for, of
  100.

  These scenarios run against Postgres, with the players kept in the tables
  the import keeps them in.

  Background:
    Given the application's world ranking players for apps

  Rule: A sport's players are answered, archived ones too

    Background:
      Given the association croquet players include "Keith Aiton"
      And the golf croquet players include "Bill Arliss"

    Scenario: A player of the sport asked for is answered
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered

    Scenario: A player of the other sport is not answered
      When the association croquet players for apps are asked for
      Then the world ranking player "Bill Arliss" is not answered

    Scenario: Golf croquet's players are answered for golf croquet
      When the golf croquet players for apps are asked for
      Then the world ranking player "Bill Arliss" is answered

    Scenario: An archived player is answered
      Given the association croquet player "Keith Aiton" was archived at "2026-10-09T10:00:00Z"
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered

  Rule: The players are answered in the order of their names, and then of their numbers

    Scenario: The players are answered in the order of their names
      Given the association croquet players include "Keith Aiton"
      And the association croquet players include "Bill Aldridge"
      When the association croquet players for apps are asked for
      Then the first world ranking player answered is "Bill Aldridge"
      And the second world ranking player answered is "Keith Aiton"

    Scenario: Two players of one name are answered in the order of their numbers
      Given the golf croquet players include "Ann Ames" from "wales"
      And the golf croquet players include "Ann Ames" from "england"
      When the golf croquet players for apps are asked for
      Then the first world ranking player answered is from "wales"
      And the second world ranking player answered is from "england"

  Rule: What is answered of a player is what an app shows of them and when they changed

    Background:
      Given the association croquet players include "Keith Aiton"
      And the association croquet players include "Bill Aldridge"
      And the golf croquet players include "Bill Arliss"

    Scenario: The site's own identifier for the player is answered
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered with the identifier the site keeps for them

    Scenario: The player's world ranking number is answered
      Given the association croquet player "Keith Aiton" has the world ranking number 7
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered with the world ranking number 7

    Scenario: The country of a golf croquet player is answered
      When the golf croquet players for apps are asked for
      Then the world ranking player "Bill Arliss" is answered as from "england"

    Scenario: The country of an association croquet player is answered where it is known
      Given the association croquet player "Keith Aiton" is from "new-zealand"
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered as from "new-zealand"

    Scenario: No country is answered for an association croquet player where none is known
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered as from no country

    Scenario: When the player last changed is answered
      Given the association croquet player "Keith Aiton" last changed at "2026-10-08T10:00:00Z"
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered as last changed at "2026-10-08T10:00:00Z"

    Scenario: When the player last changed is answered to the millisecond
      Given the association croquet player "Keith Aiton" last changed at "2026-10-08T10:00:00.123987Z"
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered as last changed at "2026-10-08T10:00:00.123Z"

    Scenario: When an archived player was archived is answered
      Given the association croquet player "Bill Aldridge" was archived at "2026-10-09T10:00:00Z"
      When the association croquet players for apps are asked for
      Then the world ranking player "Bill Aldridge" is answered as archived at "2026-10-09T10:00:00Z"

    Scenario: A player still listed is answered as not archived
      Given the association croquet player "Bill Aldridge" was archived at "2026-10-09T10:00:00Z"
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered as not archived

  Rule: Only those changed since a moment are answered, where one is given

    Background:
      Given the association croquet players include "Keith Aiton"
      And the association croquet player "Keith Aiton" last changed at "2026-10-08T10:00:00Z"
      And the association croquet players include "Bill Aldridge"
      And the association croquet player "Bill Aldridge" last changed at "2026-10-01T10:00:00Z"

    Scenario: A player changed after the moment is answered
      Given only the world ranking players changed since "2026-10-08T09:59:59Z" are to be asked for
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is answered

    Scenario: A player changed at the moment is not answered
      Given only the world ranking players changed since "2026-10-08T10:00:00Z" are to be asked for
      When the association croquet players for apps are asked for
      Then the world ranking player "Keith Aiton" is not answered

    Scenario: A player changed before the moment is not answered
      Given only the world ranking players changed since "2026-10-05T00:00:00Z" are to be asked for
      When the association croquet players for apps are asked for
      Then the world ranking player "Bill Aldridge" is not answered

    Scenario: Those not changed since are not counted
      Given only the world ranking players changed since "2026-10-05T00:00:00Z" are to be asked for
      When the association croquet players for apps are asked for
      Then the total of players answered is 1

  Rule: The players are answered a page at a time

    Background:
      Given the association croquet players include 3 players with the surname "Smith"
      And pages of 2 world ranking players are to be asked for

    Scenario: The first page holds as many as a page holds
      When the association croquet players for apps are asked for
      Then 2 world ranking players are answered

    Scenario: The last page holds those left
      When page 2 of the association croquet players for apps is asked for
      Then 1 world ranking player is answered

    Scenario: A page follows on from the one before
      When page 2 of the association croquet players for apps is asked for
      Then the first world ranking player answered is "Player3 Smith"

    Scenario: A page past the last holds none
      When page 3 of the association croquet players for apps is asked for
      Then 0 world ranking players are answered

    Scenario: How many there are in all is answered on every page
      When page 2 of the association croquet players for apps is asked for
      Then the total of players answered is 3

    Scenario: The page asked for is answered
      When page 2 of the association croquet players for apps is asked for
      Then the page of players answered is 2

    Scenario: How many a page holds is answered
      When the association croquet players for apps are asked for
      Then the page size of the players answered is 2

    Scenario: The page after one that is not the last is answered
      When the association croquet players for apps are asked for
      Then the next page of players answered is 2

    Scenario: No page is answered after the last
      When page 2 of the association croquet players for apps is asked for
      Then no next page of players is answered

    Scenario: No page is answered after a last page that is full
      Given pages of 3 world ranking players are to be asked for
      When the association croquet players for apps are asked for
      Then no next page of players is answered

  Rule: A page holds no more than 100

    Scenario: A page asked for of more than 100 holds 100
      Given the association croquet players include 101 players with the surname "Smith"
      And pages of 500 world ranking players are to be asked for
      When the association croquet players for apps are asked for
      Then 100 world ranking players are answered

    Scenario: A page asked for of more than 100 is answered as a page of 100
      Given pages of 500 world ranking players are to be asked for
      When the association croquet players for apps are asked for
      Then the page size of the players answered is 100

  Rule: When the list last changed is the latest of all of them, on every page

    Scenario: The latest change on another page is answered
      Given the association croquet players include "Bill Aldridge"
      And the association croquet player "Bill Aldridge" last changed at "2026-10-01T10:00:00Z"
      And the association croquet players include "Keith Aiton"
      And the association croquet player "Keith Aiton" last changed at "2026-10-08T10:00:00Z"
      And pages of 1 world ranking player are to be asked for
      When the association croquet players for apps are asked for
      Then the first world ranking player answered is "Bill Aldridge"
      And the players are answered as last changed at "2026-10-08T10:00:00Z"

    Scenario: Nothing is said of when a list of none last changed
      When the association croquet players for apps are asked for
      Then the players are answered as never changed

  Rule: What cannot be asked is refused

    The page is checked before its size, so a request wrong in both ways is
    refused for its page.

    Scenario Outline: A page before the first is refused
      When page <page> of the association croquet players for apps is asked for
      Then it is refused with "WorldRankingPlayersForApps.PageOutOfRange"

      Examples:
        | page |
        | 0    |
        | -1   |

    Scenario: A page that is not whole is refused
      When page 1.5 of the association croquet players for apps is asked for
      Then it is refused with "WorldRankingPlayersForApps.PageNotWhole"

    Scenario Outline: A page of none or fewer is refused
      Given pages of <size> world ranking players are to be asked for
      When the association croquet players for apps are asked for
      Then it is refused with "WorldRankingPlayersForApps.PageSizeOutOfRange"

      Examples:
        | size |
        | 0    |
        | -1   |

    Scenario: A page size that is not whole is refused
      Given pages of 2.5 world ranking players are to be asked for
      When the association croquet players for apps are asked for
      Then it is refused with "WorldRankingPlayersForApps.PageSizeNotWhole"

    Scenario: A page and a size that cannot be asked are refused for the page
      Given pages of 0 world ranking players are to be asked for
      When page 0 of the association croquet players for apps is asked for
      Then it is refused with "WorldRankingPlayersForApps.PageOutOfRange"
