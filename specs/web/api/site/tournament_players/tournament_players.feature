@postgres
Feature: A tournament's players, through the website's own interface

  A tournament's manager lists its players, adds several at once or a pair of
  two, and corrects one; and a world ranking officer, or the manager, changes
  the name the world rankings know a player by. A tournament and a player are
  named in the address by the part of their ids after the slash.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"

  Rule: A manager lists a tournament's players

    In the tournament's order, the archived among them, each with what they
    represent, their handicap, the flag they fly, the name the world rankings
    know them by, and the world ranking player they are tied to, where they
    are tied to one, so that a dialog that corrects them can keep it.

    Scenario: A player is listed
      Given the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: The players are in the tournament's order
      Given the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Sam Someone" before "Alex Another"

    Scenario: A player says what they represent
      Given the player is to represent "Wales"
      And "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Pat Third" listed represents "Wales"

    Scenario: A player says the world ranking player they are tied to
      Given the association croquet players include "Samuel Someone"
      And the player is to be tied to the world ranking player "Samuel Someone"
      And "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Pat Third" listed is tied to the world ranking player "Samuel Someone"

    Scenario: A player says their handicap
      Given the player is to have the handicap "12"
      And "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Pat Third" listed has the handicap "12"

    Scenario: A player is not archived
      Given the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed is not archived

    Scenario: An archived player is listed, and says so
      Given "organiser@example.com" has archived the player "Sam Someone" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed is archived

    Scenario: A player who has not played says so
      Given the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed has not played

    Scenario: A player who has played says so
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed has played

    Scenario: A player names the competitions they are in
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed is in the competition "Block A"

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a tournament that is not there are listed
      Then the website refuses it with "PlayersOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the players of the tournament "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the players of the tournament "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the players of the tournament "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager adds several players at once

    All of them or none, in the order they are sent, as the players dialog
    sends them: the fields named, then each player's values. Every player that
    breaks a rule is named, not only the first.

    Scenario: Players are added
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name, Representing"
      And the player is written "Pat Third, Wales"
      And the player is written "Chris Fourth, England"
      When the written players are added to "Spring Open"
      Then the website says 2 players were added

    Scenario: A player added is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name, Representing"
      And the player is written "Pat Third, Wales"
      And the written players are added to "Spring Open"
      When the players of the tournament "Spring Open" are asked for
      Then the player "Pat Third" listed represents "Wales"

    Scenario: The players come in the order they were written
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      And the player is written "Chris Fourth"
      And the written players are added to "Spring Open"
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Pat Third" before "Chris Fourth"

    Scenario: The fields may be written in any case
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "NAME, representing"
      And the player is written "Pat Third, Wales"
      When the written players are added to "Spring Open"
      Then the website says 1 players were added

    Scenario: No fields are refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with no fields
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.FieldsMissing"

    Scenario: A first row that is a player and not fields is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Pat Third"
      And the player is written "Wales"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.FirstRowNotFields"

    Scenario: A field there is not is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name, Shoe size"
      And the player is written "Pat Third, 9"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.FieldNotAllowed"

    Scenario: A field named twice is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name, Name"
      And the player is written "Pat Third, Pat Third"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.FieldRepeated"

    Scenario: A list with no name among its fields is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Representing"
      And the player is written "Wales"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.NameMissing"

    Scenario: A list with no players is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.PlayersMissing"

    Scenario: Too many players are refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And 501 players are written
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.TooManyPlayers"

    Scenario: A player with too few values is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name, Representing"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "AddPlayers.ValuesMismatched"

    Scenario: A name another player has is refused
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And the player is written "Sam Someone"
      When the written players are added to "Spring Open"
      Then the website names the broken rule "Tournament.PlayerNameTaken"

    Scenario: A list with one player refused adds none
      Given the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      And the player is written "Sam Someone"
      And the written players are added to "Spring Open"
      When the players of the tournament "Spring Open" are asked for
      Then the players listed do not hold "Pat Third"

    Scenario: A scorer may not add them
      Given the caller is signed in as "scorer@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not add them
      Given the caller is signed in as "reader@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An archived tournament has none added
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website refuses it with "Tournament.Archived"

    Scenario: A tournament played by teams has none added
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Tests"
      Then the website refuses it with "Tournament.PlayedByTeams"

    Scenario: A reader who is not signed in is told so
      Given the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the players are written with the fields "Name"
      And the player is written "Pat Third"
      When the written players are added to "Spring Open"
      Then the website says the reader is not signed in

  Rule: A manager makes a doubles pair of two of the tournament's players

    A pair is a player of the tournament as any other is, named from the two
    it is made of, and what it represents is what they do, so that correcting
    or archiving one of them later leaves the pair as it was made.

    Scenario: A pair is made
      Given the caller is signed in as "organiser@example.com"
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website says the pair is called "Sam Someone & Alex Another"

    Scenario: A pair is a player afterwards
      Given the caller is signed in as "organiser@example.com"
      And the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Sam Someone & Alex Another"

    Scenario: A pair of one player twice is refused
      Given the caller is signed in as "organiser@example.com"
      When the pair of "Sam Someone" and "Sam Someone" is made in "Spring Open"
      Then the website names the broken rule "AddPair.SamePlayerTwice"

    Scenario: A pair with a player the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the pair of "Sam Someone" and a player who is not there is made in "Spring Open"
      Then the website refuses it with "Tournament.NoSuchPlayer"

    Scenario: A pair with an archived player is refused
      Given "organiser@example.com" has archived the player "Alex Another" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website refuses it with "TournamentPlayer.Archived"

    Scenario: A scorer may not make one
      Given the caller is signed in as "scorer@example.com"
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not make one
      Given the caller is signed in as "reader@example.com"
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An archived tournament has no pair made
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website refuses it with "Tournament.Archived"

    Scenario: A reader who is not signed in is told so
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the pair of "Sam Someone" and "Alex Another" is made in "Spring Open"
      Then the website says the reader is not signed in

  Rule: A manager corrects a player

    Everything they are is said again: their name, what they represent, their
    handicap, the flag they fly, and the world ranking player they are tied
    to, where they are tied to one.

    Scenario: A player's name is corrected
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website accepts it

    Scenario: The correction is what is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Samuel Someone"

    Scenario: What a player represents is corrected
      Given the caller is signed in as "organiser@example.com"
      And the player is to represent "Wales"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed represents "Wales"

    Scenario: A player corrected with a world ranking player is tied to them
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the player is to be tied to the world ranking player "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the player "Sam Someone" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A name another player has is refused
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Alex Another"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website refuses it with "Tournament.PlayerNameTaken"

    Scenario: A player the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When a player who is not there is corrected in "Spring Open"
      Then the website refuses it with "Tournament.NoSuchPlayer"

    Scenario: A refused correction leaves the player as they were
      Given the caller is signed in as "organiser@example.com"
      And the player is to be called "Alex Another"
      And the player "Sam Someone" of "Spring Open" is corrected
      When the players of the tournament "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: A scorer may not correct a player
      Given the caller is signed in as "scorer@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not correct a player
      Given the caller is signed in as "reader@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A player of an archived tournament may not be corrected
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website refuses it with "Tournament.Archived"

    Scenario: A reader who is not signed in is told so
      Given the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the player is to be called "Samuel Someone"
      When the player "Sam Someone" of "Spring Open" is corrected
      Then the website says the reader is not signed in

  Rule: A manager or a world ranking officer changes the name the world rankings know a player by

    That name alone is changed, and nothing else about the player. It is
    tied to the world ranking player it was chosen as, where one is sent with
    it, and to nobody where none is. A world ranking officer may change it for
    any tournament of the sports they look after, whether they have a part in
    it or not.

    Scenario: A manager changes it
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website accepts it

    Scenario: The new name is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Samuel Someone"
      And the world ranking name of "Sam Someone" in "Spring Open" is changed
      When the players of the tournament "Spring Open" are asked for
      Then the player "Sam Someone" listed is known to the world rankings as "Samuel Someone"

    Scenario: Nothing else about the player is changed
      Given the player is to represent "Wales"
      And "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Patrick Third"
      And the world ranking name of "Pat Third" in "Spring Open" is changed
      When the players of the tournament "Spring Open" are asked for
      Then the player "Pat Third" listed represents "Wales"

    Scenario: The world ranking name is tied to the world ranking player sent with it
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Samuel Someone"
      And the world ranking player to tie it to is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the player "Sam Someone" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A world ranking officer with no part in the tournament changes it
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website accepts it

    Scenario: A name that is too short is refused
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "S"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website names the broken rule "WorldRankingName.TooShort"

    Scenario: A player the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of a player who is not there in "Spring Open" is changed
      Then the website refuses it with "Tournament.NoSuchPlayer"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer of the other sport may not change it
      Given "reader@example.com" has been given the role "GC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A tournament that is archived may not have it changed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website refuses it with "Tournament.Archived"

    Scenario: A reader who is not signed in is told so
      Given the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the world ranking name to set is "Samuel Someone"
      When the world ranking name of "Sam Someone" in "Spring Open" is changed
      Then the website says the reader is not signed in
