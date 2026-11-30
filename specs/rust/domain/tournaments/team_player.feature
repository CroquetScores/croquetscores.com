Feature: A player in a team

  A team keeps its own players (`Team.feature`), and a player in a team
  belongs to that team alone. The same person playing for two teams, or in two
  tournaments, is a player in each, with an id in each. A player in a team is
  not one of the tournament's players (`TournamentPlayer.feature`): a
  tournament played by teams has none of those, and a player in a team is
  never entered in a competition. They play in their team's tests, and a game
  in a test names them by their id (`gamesInATest.feature`).

  A player in a team has a name, and it is a person's name, asked what an
  account's name is asked, as a tournament's player's is
  (`TournamentPlayer.feature`).

  A tournament's player may say what they represent, and fly a flag. A player
  in a team does neither: the team they play for is what they represent, and
  the team may fly a flag (`Team.feature`), so a player in a team is read as
  one of their team, and anything of their own beside it would be a second
  answer to the same question.

  A player in a team is never named as a bye, as a tournament's player is not
  (`TournamentPlayer.feature`), and by the same rule: a name that is "bye",
  in capitals or not, or "bye" numbered, as "Bye 2", "Bye-2" and "Bye (2)",
  once the whitespace at either end is taken off, is refused with
  `TeamPlayer.NamedBye`, whether the player is made with it or updated to
  it. A name that only begins with the word, as "Bye / Bassett" does, is a
  person's. A test has no draw
  and no byes, but a score against "Bye" reads as a match nobody played, and
  a manager who has learned that a player is never a bye should not find
  that true in one kind of tournament and not the other.

  A player in a team may have a world ranking name, the name the world
  rankings know them by (`WorldRankingName.feature`), as a player in a
  tournament may (`TournamentPlayer.feature`): none where none is given, or
  one is left blank, and kept as it was made when their name is corrected.

  A player in a team has an order, which is where they come when the team
  lists its players, lowest first, a whole number from 1 up. How the orders
  are given is the tournament's to say (`addTeamPlayer.feature`).

  A player in a team can be archived: kept, with everything they are, but set
  aside, so that a player entered by mistake is out of the way. A player who
  has any games in use in the team's tests cannot be archived, since the games
  would then be against somebody who is no longer there. The games are not
  the player's to know, so the tournament says whether the player has any
  when it asks for them to be archived. An archived player can be restored,
  and that is all that can be done to them until they are.

  A player can be updated: their name and their world ranking name said
  again, each asked what it is asked of a new player. The player updated is the same player, with the same id and the
  same order.

  A player is never altered: updating, giving a new order, archiving and
  restoring each give the player as they are afterwards. Asking for what a
  player already is gives them back as they are.

  Two players in a team are the same player when their ids are, whatever they
  are called.

  This is the old site's behaviour, held to the same scenarios in the same words, and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Rule: A player in a team has a person's name

    Scenario: A player's name is kept as it was given
      When a team player named "Sam Someone" is made
      Then the team player's name is "Sam Someone"

    Scenario: A player's name with spaces around it is kept without them
      When a team player named "  Sam Someone  " is made
      Then the team player's name is "Sam Someone"

    Scenario: A name that could not be a person's is refused as a person's is
      When a team player named "Sa" is made
      Then it is refused for breaking "PersonName.TooShort"

  Rule: A player in a team is not named as a bye

    Scenario Outline: A name that is a bye, or a bye numbered, is refused
      When a team player named "<name>" is made
      Then it is refused for breaking "TeamPlayer.NamedBye"

      Examples:
        | name        |
        | Bye         |
        | bye         |
        | BYE         |
        | Bye 2       |
        | Bye-1       |
        | Bye (2)     |
        | bye 13      |

    Scenario: A name that is a bye after spaces is refused
      When a team player named "  Bye" is made
      Then it is refused for breaking "TeamPlayer.NamedBye"

    Scenario Outline: A name with "bye" in it that is not a bye, or a bye numbered, is kept
      When a team player named "<name>" is made
      Then the team player's name is "<name>"

      Examples:
        | name          |
        | Byers Kim     |
        | Sam Goodbye   |
        | Sam Bye       |
        | Bye / Bassett |
        | Bye Someone   |
        | Bob Bye       |

    Scenario: A player updated to a name that is a bye is refused
      Given a team player named "Sam Someone"
      When the team player is updated to be called "Bye"
      Then it is refused for breaking "TeamPlayer.NamedBye"

  Rule: A player in a team is found at the slug they were given, and keeps it

    Scenario: A new player has the slug they were given
      When a team player named "Sam Someone" is made
      Then the team player's slug is "a-player"

    Scenario: An updated player keeps their slug
      Given a team player named "Sam Someone"
      When the team player is updated to be called "Samantha Someone"
      Then the team player's slug is "a-player"

    Scenario: A player given a new order keeps their slug
      Given a team player named "Sam Someone"
      When the team player is given the order 5000
      Then the team player's slug is "a-player"

    Scenario: A player who is archived and restored keeps their slug
      Given a team player named "Sam Someone"
      And the tournament says the team player has no games
      When the tournament archives the team player
      And the tournament restores the team player
      Then the team player's slug is "a-player"

  Rule: A player in a team broken in more than one way is refused for the first, in the order of their rules

    Scenario: A player who is named as a bye and has a world ranking name that is too long is refused for the bye
      Given the team player is to be named "Bye"
      And the team player is to have a world ranking name of 255 characters
      When the team player is made
      Then it is refused for breaking "TeamPlayer.NamedBye"

    Scenario: A player with a world ranking name that is too short and an order that is no order is refused for the world ranking name
      Given the team player is to be named "Sam Someone"
      And the team player is to have the world ranking name "ab"
      And the team player is to be in the order 0
      When the team player is made
      Then it is refused for breaking "WorldRankingName.TooShort"

  Rule: A player in a team represents their team, and flies no flag of their own

    Scenario: A player in a team flies no flag
      When a team player named "Sam Someone" is made
      Then the team player flies no flag

    Scenario: A player in a team represents nothing of their own
      When a team player named "Sam Someone" is made
      Then the team player represents nothing of their own

  Rule: A player in a team may have a world ranking name

    Scenario: A team player's world ranking name is kept as it was given
      When a team player with the world ranking name "Samuel Someone" is made
      Then the team player's world ranking name is "Samuel Someone"

    Scenario: A team player given no world ranking name has none
      When a team player named "Bob Jackson" is made
      Then the team player has no world ranking name

    Scenario: A team player given a blank world ranking name has none
      When a team player with the world ranking name "   " is made
      Then the team player has no world ranking name

    Scenario: A world ranking name that could not be one is refused
      When a team player with a world ranking name of 255 characters is made
      Then it is refused for breaking "WorldRankingName.TooLong"

  Rule: A player's order is a whole number from 1 up

    Scenario Outline: An order that is a whole number from 1 up is accepted
      When a team player in the order <order> is made
      Then the team player's order is <order>

      Examples:
        | order |
        | 1     |
        | 10000 |

    Scenario: An order of 0 is refused
      When a team player in the order 0 is made
      Then it is refused for breaking "TeamPlayer.OrderTooSmall"

    Scenario: An order that is not a whole number is refused
      When a team player in the order 1.5 is made
      Then it is refused for breaking "TeamPlayer.OrderNotWhole"

    Scenario: A player given a new order has it
      Given a team player named "Sam Someone" in the order 10000
      When the team player is given the order 5000
      Then the team player's order is 5000

    Scenario: A player given a new order is the same player they were
      Given a team player named "Sam Someone" in the order 10000
      When the team player is given the order 5000
      Then the team player is the same player they were

  Rule: A player in a team can be updated, and is the same player afterwards

    Scenario: An updated player has the name they were updated to
      Given a team player named "Sam Someone"
      When the team player is updated to be called "Samantha Someone"
      Then the team player's name is "Samantha Someone"

    Scenario: An updated player is the same player they were
      Given a team player named "Sam Someone"
      When the team player is updated to be called "Samantha Someone"
      Then the team player is the same player they were

    Scenario: An updated player has the world ranking name they were updated to
      Given a team player named "Bob Jackson"
      When the team player is updated to have the world ranking name "Robert Jackson"
      Then the team player's world ranking name is "Robert Jackson"

    Scenario: An updated player keeps their world ranking name when their name is corrected
      Given a team player named "Bob Jackson" with the world ranking name "Robert Jackson"
      When the team player is updated to be called "Bob Jackston"
      Then the team player's world ranking name is "Robert Jackson"

    Scenario: A player updated with a blank world ranking name has none
      Given a team player named "Bob Jackson" with the world ranking name "Robert Jackson"
      When the team player is updated to have the world ranking name "   "
      Then the team player has no world ranking name

    Scenario: An updated player keeps their order
      Given a team player named "Sam Someone" in the order 20000
      When the team player is updated to be called "Samantha Someone"
      Then the team player's order is 20000

    Scenario: A name that could not be a person's is refused as a person's is
      Given a team player named "Sam Someone"
      When the team player is updated to be called "Sa"
      Then it is refused for breaking "PersonName.TooShort"

  Rule: A player with no games can be archived, and restored

    Scenario: A new player is not archived
      When a team player named "Sam Someone" is made
      Then the team player is not archived

    Scenario: A player with no games who is archived is archived
      Given a team player named "Sam Someone"
      And the tournament says the team player has no games
      When the tournament archives the team player
      Then the team player is archived

    Scenario: A player with games cannot be archived
      Given a team player named "Sam Someone"
      And the tournament says the team player has games
      When the tournament archives the team player
      Then it is refused for breaking "TeamPlayer.HasGames"

    Scenario: An archived player who is restored is not archived
      Given a team player named "Sam Someone" who is archived
      When the tournament restores the team player
      Then the team player is not archived

    Scenario: An archived player who is archived again is still archived
      Given a team player named "Sam Someone" who is archived
      And the tournament says the team player has no games
      When the tournament archives the team player
      Then it is not refused
      And the team player is archived

    Scenario: An archived player who is archived again is still archived, whatever is said of their games
      Given a team player named "Sam Someone" who is archived
      And the tournament says the team player has games
      When the tournament archives the team player
      Then it is not refused
      And the team player is archived

    Scenario: Restoring a player who is not archived leaves them not archived
      Given a team player named "Sam Someone"
      When the tournament restores the team player
      Then it is not refused
      And the team player is not archived

  Rule: An archived player in a team can only be restored

    Scenario: An archived player cannot be updated
      Given a team player named "Sam Someone" who is archived
      When the team player is updated to be called "Samantha Someone"
      Then it is refused for breaking "TeamPlayer.Archived"

    Scenario: An archived player cannot be moved
      Given a team player named "Sam Someone" who is archived
      When the tournament asks whether the team player can be moved
      Then it is refused for breaking "TeamPlayer.Archived"

    Scenario: A player who is not archived can be moved
      Given a team player named "Sam Someone"
      When the tournament asks whether the team player can be moved
      Then it is not refused

  Rule: Two players in a team are the same when their ids are

    Scenario: Players with the same id and different names are the same player
      Given a team player named "Sam Someone"
      And another team player with the same id named "Samuel Someone"
      When the team players are compared
      Then they are the same player

    Scenario: Players with different ids and the same name are different players
      Given a team player named "Sam Someone"
      And another team player named "Sam Someone"
      When the team players are compared
      Then they are different players
