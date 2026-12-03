@postgres
Feature: Adding several players to a tournament at once

  A manager of the tournament can add a list of players to it in one go, and
  the account they are signed in to is who added them. The list is the names
  of the fields, as they were written, and a row of values for each player.
  Every player is added as adding one adds them (`add_player.feature`), in the
  order the rows were written, and the answer is their ids in that order.

  The list is added whole or not at all. It is asked about before anything is
  kept, and every fault in it is reported, not only the first, since a list
  that had to be sent once for each fault would be a poor way to be told. A
  fault is refused with `Request.Invalid` and the rules broken, each saying
  whether it is about the fields named, about the list of players as a whole,
  or about one player, by the row they were written on. A list whose fields
  are wrong is not asked about its players, since what a value is of depends
  on its field. A list is also held to a most of 500 players, because each
  player is asked about against every one already there, so a list with no
  end would make the work grow with the square of its length.

  Names the tournament refuses are refused the same way, one for each player
  who has a name another has, whether the tournament had them already or an
  earlier row of the list does. Only a manager of the tournament can ask, and
  the tournament must be one there is; one there is not is refused as
  `AddPlayers.NoSuchTournament`.

  These scenarios add to the tournament "Spring Open". They run against
  Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every player of a sound list is added, in the order they were written

    Scenario: Each player is one of the tournament's players
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then "Sam Someone" is one of the tournament's players
      And "Alex Another" is one of the tournament's players

    Scenario: The answer has an id for each player
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the answer is 2 ids

    Scenario: The ids are in the order the rows were written
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then id 1 of the answer is the tournament's player "Sam Someone"
      And id 2 of the answer is the tournament's player "Alex Another"

    Scenario: The fields may be in any order and in any case
      Given the list's fields are written as "representing, NAME"
      And the list has the row "Canterbury Croquet Club, Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" represents "Canterbury Croquet Club"

    Scenario: Every value is trimmed
      Given the list's fields are written as " Name , Flag "
      And the list has the row "  Sam Someone  ,  nz  "
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" flies the flag "nz"

    Scenario: A player's handicap is the one written for them
      Given the list's fields are written as "Name, Handicap"
      And the list has the row "Sam Someone, 4"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" has the handicap "4"

    Scenario: A player's world ranking name is the one written for them
      Given the list's fields are written as "Name, WorldRankingPlayerName"
      And the list has the row "Sam Someone, Samuel Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A player with nothing for a field has nothing for it
      Given the list's fields are written as "Name, Flag"
      And the list has the row "Sam Someone,"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" flies no flag

    Scenario: A player with only spaces for a field has nothing for it
      Given the list's fields are written as "Name, Flag"
      And the list has the row "Sam Someone,   "
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" flies no flag

    Scenario: A player with no world ranking name is known by their name
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: Adding the list is recorded as done by whoever asked
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

  Rule: A list whose fields are wrong is refused before its players are asked about

    Scenario Outline: A list whose fields are wrong is refused for it
      Given the list's fields are written as "<fields>"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the fields

      Examples:
        | fields       | code                       |
        | Representing | AddPlayers.NameMissing     |
        | Name, Team   | AddPlayers.FieldNotAllowed |
        | Name, name   | AddPlayers.FieldRepeated   |

    Scenario: Each fault of the fields is told of once
      Given the list's fields are written as "Name, Team, Colour"
      And the list has the row "Sam Someone, Reds, Red"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "AddPlayers.FieldNotAllowed"
      And no other rule is broken

    Scenario: Every fault of the fields is told of
      Given the list's fields are written as "Representing, Team, Flag, flag"
      And the list has the row "Canterbury, Reds, nz, nz"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "AddPlayers.FieldNotAllowed"
      And the next rule broken is "AddPlayers.FieldRepeated"
      And the next rule broken is "AddPlayers.NameMissing"
      And no other rule is broken

    Scenario: A list whose fields are wrong is not asked about its players
      Given the list's fields are written as "Name, Team"
      And the list has the row "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "AddPlayers.FieldNotAllowed"
      And no other rule is broken

    Scenario Outline: A first row that names no field at all is said to be no row of fields
      A first row with none of the fields in it is most often a player, from
      a list that was pasted without its row of fields, so it is told that
      the first row must name fields, rather than that the one thing it did
      write is not a field, or that Name is missing.

      Given the list's fields are written as "<first row>"
      And the list has the row "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPlayers.FirstRowNotFields"
      And that rule is about the fields
      And no other rule is broken

      Examples:
        | first row    |
        | Sam Someone  |
        | Team, Colour |

    Scenario: A list with no fields is refused
      Given the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPlayers.FieldsMissing"
      And that rule is about the fields

    Scenario: A list with no players is refused
      Given the list's fields are written as "Name"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPlayers.PlayersMissing"
      And that rule is about the list of players

  Rule: A list holds at most 500 players

    Scenario: A list of 500 players is added
      Given the list's fields are written as "Name"
      And the list has 500 players written
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the answer is 500 ids

    Scenario: A list of more than 500 players is refused
      Given the list's fields are written as "Name"
      And the list has 501 players written
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPlayers.TooManyPlayers"
      And that rule is about the list of players
      And no other rule is broken

    Scenario: A list that is refused for its length adds nobody
      Given the list's fields are written as "Name"
      And the list has 501 players written
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament has no players

  Rule: Every player has a value for each field, even if it is nothing

    Scenario Outline: A player with too few or too many values is refused
      Given the list's fields are written as "Name, Representing"
      And the list has the row "<row>"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPlayers.ValuesMismatched"
      And that rule is about the player on row 1

      Examples:
        | row                         |
        | Sam Someone                 |
        | Sam Someone, Canterbury, nz |

    Scenario: Every player with too few or too many values is told of
      Given the list's fields are written as "Name, Representing"
      And the list has the row "Sam Someone"
      And the list has the row "Alex Another, Canterbury"
      And the list has the row "Pat Person, Canterbury, nz"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "AddPlayers.ValuesMismatched"
      And that rule is about the player on row 1
      And the next rule broken is "AddPlayers.ValuesMismatched"
      And that rule is about the player on row 3
      And no other rule is broken

  Rule: Every player is held to what adding one holds them to

    Scenario Outline: A value that breaks a rule is refused for it, on its player
      Given the list's fields are written as "Name, Flag, Handicap"
      And the list has the row "Alex Another,,"
      And the list has the row "<name>,<flag>,<handicap>"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"
      And that rule is about the player on row 2
      And no other rule is broken

      Examples:
        | name        | flag | handicap | code                               |
        | Sa          |      |          | PersonName.TooShort                |
        | Bye         |      |          | TournamentPlayer.NamedBye          |
        | Sam Someone | zz   |          | TournamentPlayer.NoSuchFlag        |
        | Sam Someone |      | four     | TournamentPlayer.HandicapMalformed |

    Scenario: Every player who breaks a rule is told of it
      Given the list's fields are written as "Name"
      And the list has the row "Sa"
      And the list has the row "Alex Another"
      And the list has the row "Bye"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "PersonName.TooShort"
      And that rule is about the player on row 1
      And the next rule broken is "TournamentPlayer.NamedBye"
      And that rule is about the player on row 3
      And no other rule is broken

    Scenario: A player who breaks a rule leaves nobody added
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament has no players

  Rule: A name the tournament refuses is refused for its player, and nobody is added

    Scenario: A name another player has is refused
      Given "organiser@example.com" has added the player "Sam Someone"
      And the list's fields are written as "Name"
      And the list has the row "SAM SOMEONE"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Tournament.PlayerNameTaken"
      And that rule is about the player on row 1

    Scenario: A name an earlier row has is refused
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "sam someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "Tournament.PlayerNameTaken"
      And that rule is about the player on row 2
      And no other rule is broken

    Scenario: Every name that is taken is told of
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "sam someone"
      And the list has the row "SAM SOMEONE"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the first rule broken is "Tournament.PlayerNameTaken"
      And that rule is about the player on row 2
      And the next rule broken is "Tournament.PlayerNameTaken"
      And that rule is about the player on row 3
      And no other rule is broken

    Scenario: A list with a name taken leaves nobody added
      Given the list's fields are written as "Name"
      And the list has the row "Alex Another"
      And the list has the row "Sam Someone"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then the tournament has no players

    Scenario: A list with a name taken records nothing
      Given the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then nothing more is recorded of the tournament

  Rule: The tournament's other refusals hold for every player alike

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      And the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "someone@example.com" adds the listed players
      Then it is refused with "Tournament.NotAManager"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament played by teams is refused
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "Tournament.PlayedByTeams"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      And the list's fields are written as "Name"
      And the list has the row "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" adds the listed players
      Then it is refused with "AddPlayers.NoSuchTournament"
