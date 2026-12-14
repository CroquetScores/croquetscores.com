@postgres
Feature: Adding a doubles pair to a tournament from two of its players

  A manager of the tournament can make a doubles pair from two players it
  already has, and the account they are signed in to is who made it. The
  tournament and the two players are each named by their id. A pair is a player
  of the tournament as any other is, so it is added as a player is
  (`add_player.feature`), with a name made from the two players' names
  (`domain/tournaments/value_objects/pair_name.feature`), and what it
  represents made from what the two do
  (`domain/tournaments/value_objects/pair_representing.feature`), and the
  answer is its id and the name it was given, so that whoever asked can say
  which pair was made without making the name again. The two players it is
  made of are left as they are: they may play singles in the same tournament,
  and the tournament does not know that one is made of the others.

  The tournament knows its players, and which are set aside, so the two are
  asked of it. Only a player the tournament has is paired, and one set aside,
  who is in no competition until restored, is refused with
  `TournamentPlayer.Archived`. A player the tournament does not have is refused
  with `Tournament.NoSuchPlayer`. The same player twice is no pair, and is
  refused with `Request.Invalid` and the rule `AddPair.SamePlayerTwice`, about
  the second player. What the tournament asks of any player's name, that no
  other has it, is the tournament's to refuse, so making the same pair twice is
  refused with `Tournament.PlayerNameTaken`. The other way round is another
  name, and another pair.

  A pair is a player, and is kept no differently: nothing links it to the two
  it was made of, so correcting or archiving one of them later does not change
  the pair, which is a name and what it represents, as they were when it was
  made. No format of tournament is played in pairs, so any tournament that has
  players of its own can have one, and a pair can be paired as any player can.
  An id that is no player's id names no player the tournament has, and is
  refused as one is that is not there, rather than with the id's own code as
  the operations on one player refuse it.

  Only a manager of the tournament can ask, and whether the reader is one is
  asked before which players the tournament has, so that a reader who may not
  is never told who they are. A tournament there is not is refused as
  `AddPair.NoSuchTournament`, and a tournament or an account written as no id
  of its kind with the id's own code. A forgotten account makes no pair, and is
  refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"

  Rule: A pair is added as a player named from the two

    Scenario: The pair is one of the tournament's players
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then "Sam Someone & Alex Another" is one of the tournament's players

    Scenario: Two players with the same last name are called by their first names and the last name
      Given "organiser@example.com" has added the player "Peter Landrebe"
      And "organiser@example.com" has added the player "Rosie Landrebe"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Peter Landrebe" and "Rosie Landrebe"
      Then "Peter & Rosie Landrebe" is one of the tournament's players

    Scenario: The answer is the pair's id
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is answered with the id of the tournament's player "Sam Someone & Alex Another"

    Scenario: The answer is the pair's name
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then the pair answered is called "Sam Someone & Alex Another"

    Scenario: The first player is still a player
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then "Sam Someone" is one of the tournament's players

    Scenario: The second player is still a player
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then "Alex Another" is one of the tournament's players

    Scenario: The pair is known in the rankings by its own name, as any player added without another is
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then the tournament's player "Sam Someone & Alex Another" has the world ranking name "Sam Someone & Alex Another"

    Scenario: Making the pair is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: A pair can be paired as any player can
      Given "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone & Alex Another" and "Pat Player"
      Then "Sam Someone & Alex Another & Pat Player" is one of the tournament's players

    Scenario: Archiving one of the two later leaves the pair as it was made
      Given "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      When the reader signed in to the account for "organiser@example.com" archives the player "Sam Someone"
      Then the tournament's player "Sam Someone & Alex Another" is not archived

  Rule: A pair represents what its players represent

    Scenario: A pair of players who represent nothing represents nothing
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then the tournament's player "Sam Someone & Alex Another" represents nothing

    Scenario: Where one represents something, the pair does
      Given the player is to represent "Melbourne"
      And "organiser@example.com" has added the player "Pat Player"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Pat Player" and "Sam Someone"
      Then the tournament's player "Pat Player & Sam Someone" represents "Melbourne"

    Scenario: Where both represent the same thing, the pair represents it once
      Given the player is to represent "Melbourne"
      And "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has added the player "Kim Keeper"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Pat Player" and "Kim Keeper"
      Then the tournament's player "Pat Player & Kim Keeper" represents "Melbourne"

    Scenario: Where they represent different things, the pair represents both, the first then the second
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Pat Player"
      And the player is to represent "Melbourne"
      And "organiser@example.com" has added the player "Kim Keeper"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Pat Player" and "Kim Keeper"
      Then the tournament's player "Pat Player & Kim Keeper" represents "Canterbury Croquet Club / Melbourne"

  Rule: Only two players the tournament has, and has not set aside, are paired

    Scenario: A first player the tournament does not have is refused
      When the reader signed in to the account for "organiser@example.com" pairs a player the tournament does not have with the player "Alex Another"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A second player the tournament does not have is refused
      When the reader signed in to the account for "organiser@example.com" pairs the player "Sam Someone" with a player the tournament does not have
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A first player set aside is refused
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "TournamentPlayer.Archived"

    Scenario: A second player set aside is refused
      Given "organiser@example.com" has archived the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "TournamentPlayer.Archived"

    Scenario: A first player written as no player's id is refused as a player the tournament does not have
      When the reader signed in to the account for "organiser@example.com" pairs a player written as "tournament-player/not-an-id" with the player "Alex Another"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A second player written as no player's id is refused as a player the tournament does not have
      When the reader signed in to the account for "organiser@example.com" pairs the player "Sam Someone" with a player written as "tournament-player/not-an-id"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A player written as another kind of id is refused as a player the tournament does not have
      When the reader signed in to the account for "organiser@example.com" pairs the player "Sam Someone" with a player written as "team-player/nothing"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A pair made of a player set aside adds nobody
      Given "organiser@example.com" has archived the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then nothing more is recorded of the tournament

  Rule: A player is not paired with themselves

    Scenario: The same player twice is refused
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Sam Someone"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AddPair.SamePlayerTwice"
      And that rule is about the second player
      And no other rule is broken

  Rule: A pair's name is held to what any player's is

    Scenario: A pair whose name would be too long is refused as a name that long is
      Given "organiser@example.com" has added the player "Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
      And "organiser@example.com" has added the player "Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" and "Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
      Then it is refused with "PersonName.TooLong"

    Scenario: The same pair made twice is refused the second time
      Given "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Tournament.PlayerNameTaken"

    Scenario: The same two the other way round is another pair
      Given "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Alex Another" and "Sam Someone"
      Then "Alex Another & Sam Someone" is one of the tournament's players

    Scenario: A pair the tournament refuses adds nobody
      Given "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then nothing more is recorded of the tournament

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader who does not manage the tournament is not told which players it has
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" pairs the player "Sam Someone" with a player the tournament does not have
      Then it is refused with "Tournament.NotAManager"

  Rule: Only a tournament there is, and one not archived, has a pair made

    Scenario: An archived tournament is refused
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived tournament is refused before its players are asked about
      Given the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" pairs the player "Sam Someone" with a player the tournament does not have
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "AddPair.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account makes no pair

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account pairs the players "Sam Someone" and "Alex Another"
      Then it is refused with "Account.Forgotten"
