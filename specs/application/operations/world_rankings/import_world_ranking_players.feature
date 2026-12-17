@postgres
Feature: Importing the players the world rankings know

  The world rankings keep a list of every player they know, one for association
  croquet and one for golf croquet, each a file on the world rankings' own site.
  An administrator imports both from the page for it, so that the site has the
  players the rankings know without asking the rankings every time it wants one.
  Only an administrator can: anybody else is refused with
  `Account.NotAnAdministrator`, before anything is read. A forgotten account
  holds no role (`domain/accounts/account/asker/asker.feature`), so it is
  refused the same way.

  A player of either sport is kept by their full name and world ranking
  number, with an identifier of the site's own. An association croquet player is kept by their
  world ranking number as well as their name (`infrastructure/world_ranking_website.feature`).
  Each sport's players
  are kept apart from the other's, since the two lists are not the same
  players. Association croquet's are read and kept
  first, and golf croquet's after them.

  A list is read in full before anything is done with it. Only a list read
  in full, with every line in it read, is kept. Both are kept as
  `infrastructure/postgres_world_ranking_players.feature` says: a player named on a list who is
  new is added, one whose name has changed is renamed, and one no longer on
  it is archived rather than let go, with the moment of the import. A list
  that cannot be read, whatever the reason, leaves its sport's players as
  they were, and the other sport's list is still read and kept. Players kept
  as they were are out of date by however long it has been since the last
  import, which is better than being left with half a list or none.

  The import says how it goes as it goes, since reading two lists from
  another site takes as long as that site takes, and the administrator who
  asked is waiting on it. For each sport in turn it says that the list is
  being read, then either how many players were read and then that they were
  kept, or that the list could not be read and why, by its code. Last of all
  it says it has finished.

  An association croquet list that gives one full name to two players,
  whatever their numbers, is not kept, because the site finds a player by
  name and could not tell the two apart (`infrastructure/world_ranking_website.feature`). It is
  refused with `WorldRankingLists.DuplicateNames` like any other list that
  cannot be read, so its sport's players stay as they were, and it is also
  logged as an error and told to the administrator of the site, once for the
  import and naming every name given twice with its numbers, so that
  whoever has to correct the list at the rankings is told what to correct.
  It is told every time an import finds it, not only the first. A list that
  renames a player to a name the site keeps for another is refused the same
  way, with `WorldRankingLists.NameTaken`, and told in the same way. Where the
  administrator cannot be emailed, the refusal is still reported and the other
  sport's list is still kept.

  These scenarios run against Postgres, with the application's event store,
  and with a fake of the world rankings' site in place of the real one.

  Background:
    Given the application's tournaments
    And the moment "2026-10-08T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And a fake of the world rankings
    And the administrator of the site is at "administrator@example.com"
    And the association croquet list names "Keith Aiton"
    And the association croquet list names "Bill Aldridge"
    And the golf croquet list names "Bill Arliss"

  Rule: Only an administrator can import the players

    Scenario: Anybody else is refused
      When the reader signed in to the account for "organiser@example.com" imports the world ranking players
      Then the import is refused with "Account.NotAnAdministrator"

    Scenario: Anybody else is refused before anything is read
      When the reader signed in to the account for "organiser@example.com" imports the world ranking players
      Then nothing was asked of the world rankings

    Scenario: An administrator whose role has been taken away is refused
      Given "admin@example.com" has had the role "Administrator" taken away
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import is refused with "Account.NotAnAdministrator"

    Scenario: A world ranking officer who is not an administrator is refused
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "organiser@example.com" imports the world ranking players
      Then the import is refused with "Account.NotAnAdministrator"

  Rule: A list read in full replaces the players kept for its sport

    Scenario: A player on the association croquet list is kept
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aiton" is kept among the association croquet players

    Scenario: A player on the golf croquet list is kept
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is kept among the golf croquet players

    Scenario: A player on one sport's list is not kept among the other's
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is not kept among the association croquet players

    Scenario: Every player on a list is kept
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then 2 association croquet players are kept

    Scenario: An association croquet player no longer on the list is archived
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Aldridge" is archived among the association croquet players

    Scenario: A golf croquet player no longer on the list is archived
      Given the world ranking players have been imported
      And the golf croquet list no longer names "Bill Arliss"
      And the golf croquet list names "Richard Brand"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is archived among the golf croquet players

    Scenario: An association croquet player whose name has changed is renamed
      Given the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aitken" is kept among the association croquet players

    Scenario: A renamed association croquet player is not kept under the old name
      Given the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aiton" is not kept among the association croquet players

    Scenario: A golf croquet player whose name has changed is renamed
      Given the world ranking players have been imported
      And the golf croquet list names the player who was "Bill Arliss" as "Bill Arlis"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arlis" is kept among the golf croquet players

    Scenario: A renamed golf croquet player is not kept under the old name
      Given the world ranking players have been imported
      And the golf croquet list names the player who was "Bill Arliss" as "Bill Arlis"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is not kept among the golf croquet players

    Scenario: Importing again keeps each player once
      Given the world ranking players have been imported
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then 2 association croquet players are kept

  Rule: A player renamed by the rankings is renamed in every tournament whose players are tied to them or known by name as them

    A player in a tournament, or in a team, whose world ranking name was
    chosen from the world ranking players is tied to the one chosen
    (`domain/tournaments/tournament/add_player`), and keeps their world
    ranking name for as long as the rankings do. When a list kept renames a world ranking player, every
    player tied to them takes the new name as their world ranking name, so
    that what is sent to the rankings is the name they now know them by. It
    is done in every tournament, whenever it was played, and whether
    or not it has been sent to the rankings, since a tournament sent again is
    sent with the names its players have then. Only the world ranking name is
    changed: the player's name, and everything else about them, stays as
    their managers entered it. A player whose world ranking name is the old
    name but who is tied to another world ranking player is left as they are,
    since their tie says they are somebody else. A tied player of an archived
    tournament, and an archived tied player, are left as they are, since either
    can only be restored
    (`domain/tournaments/tournament/follow_world_ranking_rename`, which says
    the rest).

    A player tied to nobody, as every player kept before players could be tied
    is, follows too where the rankings knew them by name as the player renamed:
    where their world ranking name told that world ranking player from the rest
    (`infrastructure/postgres_world_ranking_players.feature`). Left with the
    old name, which then finds nobody, they would no longer be known to the
    rankings, and their games would be lost from them. Following gives them the
    new name, by which they are known to the rankings again, and does not tie
    them, since nobody chose the world ranking player for them. It is done in
    an archived tournament too, since with no tie to find them again by, they
    would stay lost once it was restored. A player tied to nobody whose world
    ranking name the rankings did not know, or could not tell apart, is left as
    they are.

    A rename is followed in the transaction the list is kept in, so a list not
    kept renames nobody, and a list kept has every rename it made followed.
    Nobody asks for it, so what is recorded is caused by no account, rather
    than by the administrator who imported, so that a manager reading what
    happened to their tournament can see that the rankings changed the name,
    and not somebody.

    The tournaments to follow are found from the read models of their players,
    by the world ranking player each is tied to, and, for those known by name,
    by the id they were kept with before the list was kept, while the list is being kept,
    so however long finding them takes, the list's transaction is held open for
    it. The read models of a tournament's players and of a team's players are
    indexed by the tie, so that finding them reads only the players tied to the
    one renamed rather than every player of every tournament and team. The index
    is made from the read models, and again with them when they are made again,
    so a rebuild comes out as it did. No scenario here sees the index, and
    nothing in this repository checks that an index is there or that it is
    used: it changes how quickly the tournaments are found and not which, so
    these scenarios hold only what can be seen, that every tournament with a
    player tied to the one renamed follows, a team's players included, and that
    a player tied to nobody does not.

    A tournament that cannot follow, because it cannot be read or because it
    was changed at the same moment, is logged as an error naming the player
    and the tournament, and passed over: the list is still kept, and every
    other tournament still follows, since one tournament is no reason to keep
    the rankings' names from all the rest. The one passed over keeps the old
    world ranking name until its managers change it or the rankings rename the
    player again.

    Scenario: A player tied to a renamed world ranking player takes the new name
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: Every tournament with a player tied to a renamed world ranking player takes the new name
      Given the world ranking players have been imported
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the player "K. Aiton"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the player "K. Aiton" of the tournament "Spring Open" has the world ranking name "Keith Aitken"
      And the player "K. Aiton" of the tournament "Autumn Open" has the world ranking name "Keith Aitken"

    Scenario: The change is recorded as the site's
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the last thing the tournament recorded was caused by no account

    Scenario: A player tied to nobody whom the rankings knew by name takes the new name
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: A player tied to nobody whom the rankings knew by name is still known to the rankings
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "K. Aiton" is known to the rankings as "Keith Aitken"

    Scenario: A player tied to nobody whose world ranking name the rankings did not know keeps it
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith A."
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then nothing more is recorded of the tournament

    Scenario: A golf croquet player tied to nobody whom the rankings knew by name takes the new name
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament has been moved to the sport "gc"
      And the player is to have the world ranking name "Bill Arliss"
      And "organiser@example.com" has added the player "Bill Arliss"
      And the golf croquet list names the player who was "Bill Arliss" as "Bill Arlis"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "Bill Arliss" has the world ranking name "Bill Arlis"

    Scenario: A player tied to another world ranking player is left as they are
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Bill Aldridge"
      And the player is to be tied to the world ranking player "Bill Aldridge"
      And "organiser@example.com" has added the player "Bill Aldridge"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then nothing more is recorded of the tournament

    Scenario: A golf croquet player tied to a renamed world ranking player takes the new name
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament has been moved to the sport "gc"
      And the player is to have the world ranking name "Bill Arliss"
      And the player is to be tied to the world ranking player "Bill Arliss" from "england"
      And "organiser@example.com" has added the player "Bill Arliss"
      And the golf croquet list names the player who was "Bill Arliss" as "Bill Arlis"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "Bill Arliss" has the world ranking name "Bill Arlis"

    Scenario: A team player tied to a renamed world ranking player takes the new name
      Given the world ranking players have been imported
      And the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And the player's name is to be "K. Aiton"
      And "organiser@example.com" has added the player described to the team
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the team's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: A team player tied to nobody whom the rankings knew by name takes the new name
      Given the world ranking players have been imported
      And the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And the player is to have the world ranking name "Keith Aiton"
      And the player's name is to be "K. Aiton"
      And "organiser@example.com" has added the player described to the team
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the team's player "K. Aiton" has the world ranking name "Keith Aitken"

    Scenario: A player tied to nobody in an archived tournament whom the rankings knew by name is still known to the rankings
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "K. Aiton" is known to the rankings as "Keith Aitken"

    Scenario: A tied player in an archived tournament is left as they are
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then nothing more is recorded of the tournament

    Scenario: A list that cannot be read renames nobody
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      And the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the tournament's player "K. Aiton" has the world ranking name "Keith Aiton"

    Scenario: A tournament that cannot follow is logged and passed over
      Given the world ranking players have been imported
      And "organiser@example.com" has created the tournament "Spring Open"
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"
      And "organiser@example.com" has added the player "K. Aiton"
      And the players' read models tie a tournament that cannot be read to "Keith Aiton"
      And the association croquet list names the player who was "Keith Aiton" as "Keith Aitken"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aitken" is kept among the association croquet players
      And the tournament's player "K. Aiton" has the world ranking name "Keith Aitken"
      And an error was logged naming "Keith Aitken"

  Rule: A list that cannot be read leaves its sport's players as they were

    Scenario: A list the world rankings do not answer leaves its players as they were
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Aldridge" is not archived among the association croquet players

    Scenario: A list with a line that cannot be read leaves its players as they were
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the association croquet list has a line that cannot be read
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Aldridge" is not archived among the association croquet players

    Scenario: A list that cannot be read does not stop the other being kept
      Given the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is kept among the golf croquet players

    Scenario: The golf croquet list that cannot be read leaves its players as they were
      Given the world ranking players have been imported
      And the golf croquet list names "Richard Brand"
      And the world rankings answer the golf croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Richard Brand" is not kept among the golf croquet players

  Rule: An association croquet list that gives one name to two players is not kept, and is told

    Scenario: The players kept before are left as they were
      Given the world ranking players have been imported
      And the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Aldridge" is not archived among the association croquet players

    Scenario: The list is said to be refused for its duplicate names
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's second report is that the association croquet list was refused with "WorldRankingLists.DuplicateNames"

    Scenario: The golf croquet list is still kept
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is kept among the golf croquet players

    Scenario: An error is logged
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then an error was logged naming "Keith Aiton"

    Scenario: The administrator of the site is emailed
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the administrator of the site was emailed once about duplicate names

    Scenario: The email names the full name given twice
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the email to the administrator names "Keith Aiton"

    Scenario: The email names both world ranking numbers
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the email to the administrator names the world ranking number 1

    Scenario: The email names the other world ranking number
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the email to the administrator names the world ranking number 4

    Scenario: A list that cannot be told of still lets the other be kept
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      And the administrator cannot be emailed
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is kept among the golf croquet players

    Scenario: The administrator is emailed again by the next import that finds it
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      And the world ranking players have been imported
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the administrator of the site was emailed twice about duplicate names

    Scenario: A list with no duplicate names is not told
      Given the association croquet list names "Keith Aiton" again with another world ranking number
      And the association croquet list no longer names "Keith Aiton"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the administrator of the site was not emailed about duplicate names

  Rule: A golf croquet list that gives one name and country to two players is not kept, and is told

    Two golf croquet players of one name in different countries are two
    players, and are both kept.

    Scenario: Two players of one name in different countries are both kept
      Given the golf croquet list names "Bill Arliss" from "WAL"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then 2 golf croquet players are kept

    Scenario: The players kept before are left as they were
      Given the world ranking players have been imported
      And the golf croquet list names "Bill Arliss" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Bill Arliss" is not archived among the golf croquet players

    Scenario: The list is said to be refused for its duplicate names
      Given the golf croquet list names "Bill Arliss" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's fifth report is that the golf croquet list was refused with "WorldRankingLists.DuplicateNames"

    Scenario: The association croquet list is still kept
      Given the golf croquet list names "Bill Arliss" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aiton" is kept among the association croquet players

    Scenario: An error is logged
      Given the golf croquet list names "Bill Arliss" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then an error was logged naming "Bill Arliss"

    Scenario: The administrator of the site is emailed
      Given the golf croquet list names "Bill Arliss" again with another world ranking number
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the administrator of the site was emailed once about duplicate names

  Rule: An association croquet list that renames a player to a name another holds is not kept

    Scenario: A player renamed to the name an archived player holds is refused
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's third report is that the association croquet list was refused with "WorldRankingLists.NameTaken"

    Scenario: The players kept before are left as they were
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then "Keith Aiton" is not archived among the association croquet players

    Scenario: An error is logged naming the name taken
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then an error was logged naming "Bill Aldridge"

    Scenario: The administrator of the site is emailed
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the administrator of the site was emailed once about a name taken

    Scenario: The email names the name taken
      Given the world ranking players have been imported
      And the association croquet list no longer names "Bill Aldridge"
      And the world ranking players have been imported
      And the association croquet list names the player who was "Keith Aiton" as "Bill Aldridge"
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the email to the administrator names "Bill Aldridge"

  Rule: The import says how it goes, as it goes

    Scenario: The import first says the association croquet list is being read
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's first report is that the association croquet list is being read

    Scenario: The import then says how many association croquet players were read
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's second report is that 2 association croquet players were read

    Scenario: The import then says the association croquet players were kept
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's third report is that 2 association croquet players were kept

    Scenario: The import then says the golf croquet list is being read
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's fourth report is that the golf croquet list is being read

    Scenario: The import then says how many golf croquet players were read
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's fifth report is that 1 golf croquet player was read

    Scenario: The import then says the golf croquet players were kept
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's sixth report is that 1 golf croquet player was kept

    Scenario: The import says last that it has finished
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's last report is that it has finished

    Scenario: A list that cannot be read is said to be, by its code
      Given the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's second report is that the association croquet list was refused with "WorldRankingLists.Unreachable"

    Scenario: A list that cannot be read is followed by the other being read
      Given the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's third report is that the golf croquet list is being read

    Scenario: An import with a list that cannot be read still finishes
      Given the world rankings answer the association croquet list with a failure
      When the reader signed in to the account for "admin@example.com" imports the world ranking players
      Then the import's last report is that it has finished

    Scenario: A refused import says nothing
      When the reader signed in to the account for "organiser@example.com" imports the world ranking players
      Then the import made no reports
