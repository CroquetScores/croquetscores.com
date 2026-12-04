@postgres
Feature: The players of a tournament, as a manager lists them

  A manager lists a tournament's players to find one, correct them, put them
  in order, archive them and restore them (`players-tab.feature` of the
  TypeScript site). So the application answers with every player the
  tournament has, archived ones among them. Each is answered with their id,
  their name, their world ranking name, what they represent, their handicap
  and the flag they fly, if any, whether they are archived, and whether they
  have played any game in use.

  They are answered in the tournament's order, lowest first
  (`add_player.feature`), since that is the order a manager puts them in by
  moving them (`move_player.feature`), and the order they are entered in its
  competitions in. An archived player is put last when archived
  (`archive_player.feature`), so the archived come after those in use.

  Each player is also answered with the names of the competitions they are
  in, in the tournament's order, archived competitions among them and whether
  they have withdrawn or not, since archiving the player removes them from
  every one (`archive_player.feature`) and the manager is told which before
  they do. Who is in a competition is kept by the competition, not the
  tournament, so the application asks each of the tournament's competitions.

  Whether a player has played is not the tournament's to know. The
  application asks its games, as archiving a player does, so that a list
  offering to archive a player offers it only where archiving would be done,
  and asks once for every player, so that the competitions are read once.
  The games are those its competitions keep (`games.feature`), and an
  archived game counts for nothing.

  An archived tournament's players are answered as any tournament's are,
  since reading them is not changing them.

  It answers the account the reader is signed in to, and never one the reader
  chose. Only the tournament's managers can ask, since the list is for
  managing its players, and an administrator, who may manage any tournament,
  and a world ranking officer of its sport, who changes its players' world
  ranking names: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`. A tournament there is not is refused as
  `PlayersOfTournament.NoSuchTournament`, and a tournament or an account
  written as no id of its kind with the id's own code.

  A forgotten account lists nothing, and is refused with `Account.Forgotten`,
  as it is when it asks to change the tournament.

  A game a scenario says was played is made as the tournament's manager would
  make it, and kept. The scenarios run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Every player is answered, in the tournament's order

    Scenario: A tournament with no players is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then no players are answered

    Scenario: A player added is listed
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered

    Scenario: Each player added is listed
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then 2 players are answered

    Scenario: The players are in the order they were added, whatever their names
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the first player answered is "Sam Someone"

    Scenario: The player added second is answered second
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the second player answered is "Alex Another"

    Scenario: A player moved is answered in the place they were moved to
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has moved the player "Alex Another" up
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the first player answered is "Alex Another"

    Scenario: An archived player is still answered
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered

    Scenario: An archived player comes after those in use
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the last player answered is "Sam Someone"

    Scenario: A renamed player keeps their place
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And the update calls the player "Zed Someone"
      And "organiser@example.com" has updated the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the first player answered is "Zed Someone"

    Scenario: An archived tournament's players are answered
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament has been archived
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered

  Rule: Each player is answered with what they are

    Scenario: A player is listed with their id
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered with their id

    Scenario: A player is listed with what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered representing "Canterbury Croquet Club"

    Scenario: A player who represents nothing is listed representing nothing
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered representing nothing

    Scenario: A player is listed with their handicap
      Given the player is to have the handicap "2.5"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered with the handicap "2.5"

    Scenario: A player with no handicap is listed with none
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered with no handicap

    Scenario: A player is listed with the flag they fly
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered flying the flag "nz"

    Scenario: A player who flies no flag is listed flying none
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered flying no flag

    Scenario: A player is listed with their world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered with the world ranking name "Samuel Someone"

    Scenario: A player added without a world ranking name is listed with their own
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered with the world ranking name "Sam Someone"

    Scenario: An archived player is listed as archived
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered as archived

    Scenario: A player not archived is listed as not archived
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered as not archived

    Scenario: A player is not listed with what another represents
      Given "organiser@example.com" has added the player "Alex Another"
      And the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Alex Another" is answered representing nothing

  Rule: Each player is answered with the competitions they are in

    Background:
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the block "Block A"

    Scenario: A player in no competition is answered with none
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in no competitions

    Scenario: A player is answered with a competition they are in
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in the competition "Block A"

    Scenario: A player is not answered with a competition they are not in
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is not answered in the competition "Block B"

    Scenario: A player is not answered with a competition only another is in
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in no competitions

    Scenario: The competitions are in the tournament's order
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      And "organiser@example.com" has moved the competition "Block B" up
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the first competition the player "Sam Someone" is answered in is "Block B"

    Scenario: The competition moved past comes second
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      And "organiser@example.com" has moved the competition "Block B" up
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the second competition the player "Sam Someone" is answered in is "Block A"

    Scenario: A player is answered with an archived competition they are in
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in the competition "Block A (1)"

    Scenario: A player is answered with a competition they withdrew from
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in the competition "Block A"

    Scenario: A player removed from a competition is not answered with it
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has removed the player "Sam Someone" from "Block A"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered in no competitions

  Rule: Each player is answered with whether they have played

    Background:
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And the competition looked at is "Block A"

    Scenario: A player who has won a game is listed as having played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered as having played

    Scenario: A player who has lost a game is listed as having played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Alex Another" is answered as having played

    Scenario: A player who has not played while others have is listed as not having played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Chris Third" is answered as not having played

    Scenario: A player whose only game is archived is listed as not having played
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered as not having played

    Scenario: A player who has not played is listed as not having played
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered as not having played

  Rule: Only a manager, an administrator or a world ranking officer can list them

    A world ranking officer of the tournament's sport may change its players'
    world ranking names (`change_player_world_ranking_name.feature`), so it
    may list them too, whatever part it has in the tournament. An
    administrator may manage any tournament, this one among them.

    Background:
      Given "organiser@example.com" has added the player "Sam Someone"

    Scenario: A world ranking officer lists them
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered

    Scenario: An administrator lists them
      Given "admin@example.com" has an account, confirmed
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" lists the tournament's players
      Then the player "Sam Someone" is answered

    Scenario: A world ranking officer of another sport is refused
      Given "ranker@example.com" has an account, confirmed
      And "ranker@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" lists the tournament's players
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" lists the tournament's players
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" lists the tournament's players
      Then it is refused with "Tournament.NotAManager"

  Rule: Only the players of a tournament there is are listed

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then it is refused with "PlayersOfTournament.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" lists the tournament's players
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account lists nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account lists the tournament's players
      Then it is refused with "Account.Forgotten"
