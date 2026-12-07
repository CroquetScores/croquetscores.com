@postgres
Feature: The standings of a competition, for the apps

  An app shows a block's or a Swiss's standings as the competition's page
  does, so the application answers them from the same standings the page is
  made from (`CompetitionStandings.feature`), and the two cannot say
  different things of one competition. How the players are placed is said
  where it is worked out (`placingsOfBlock.feature`,
  `PublicSwissOfTournament.feature`); this says what the app is told of it.

  The competition is asked for by the tournament's id and its own, of the
  website being read, as an app is given them by the tournament it was
  answered. It is answered with who it is, by its name and what kind it is,
  and with a line for each of its players, in the order of their places,
  those who have withdrawn last.

  Each line says who the player is, by the id the tournament keeps them by and
  what it calls them now, and whether they have withdrawn. Then what they
  have played: in a block the matches decided, won and lost, the games won,
  net games and net hoops; in a Swiss the games played and won and net hoops,
  since a Swiss has no matches and says nothing of matches lost, games won
  over and above them, or net games. Then their place, the first being 1, and
  whether others share it, as the page marks it "=2". A player who has
  withdrawn has no place, and nor has anybody before any play has been
  counted.

  A knockout or a test has no standings, and asking for one is refused as
  `StandingsForApps.NoStandings`. A competition the tournament has not got,
  or an archived one, is refused as `StandingsForApps.NoSuchCompetition`, and
  a tournament the website has not got, or an archived one, as
  `StandingsForApps.NoSuchTournament`. An id that is not text is refused
  where it is asked, as `StandingsForApps.NotText`.

  The standings are for anybody to read, so nobody need be signed in to ask.

  Where a scenario says nothing else, its block "Block A" is the best of 3
  and has "Sam Someone", "Alex Another" and "Chris Third" entered in it, in
  that order.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
    And the block is to be the best of 3
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"

  Rule: The competition is answered with who it is

    Scenario: The competition's name is answered
      When the standings of "Block A" of "Spring Open" are asked for
      Then the standings answered are of the competition "Block A"

    Scenario: A block is answered as a block
      When the standings of "Block A" of "Spring Open" are asked for
      Then the standings answered are of a block

    Scenario: A Swiss is answered as a Swiss
      Given "organiser@example.com" has added the Swiss "Zed" to "Spring Open"
      When the standings of "Zed" of "Spring Open" are asked for
      Then the standings answered are of a Swiss

  Rule: There is a line for each player, in the order of their places

    Scenario: Every player entered has a line
      When the standings of "Block A" of "Spring Open" are asked for
      Then the standings answered have 3 lines

    Scenario: The player placed first has the first line
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the first line of the standings is of "Alex Another"

    Scenario: A player who has withdrawn has the last line
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the third line of the standings is of "Sam Someone"

    Scenario: A line names the player by the id the tournament keeps them by
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" is of the player "Sam Someone" of "Spring Open"

  Rule: A line of a block says the matches and the games the player has played

    Scenario: A match decided is played
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has 1 played

    Scenario: A match is won rather than its games
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has 1 won

    Scenario: A match lost is lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Alex Another" has 1 lost

    Scenario: The games won are said beside the matches
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has 2 games won

    Scenario: Net games are the games won less the games lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Alex Another" has net games of -2

    Scenario: Net hoops are the hoops scored less the hoops scored against
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has net hoops of 32

  Rule: A line of a Swiss says the games the player has played, and nothing of matches

    Background:
      Given "organiser@example.com" has added the Swiss "Zed" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Zed" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Zed" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 7 to 4 in "Zed" of "Spring Open"

    Scenario: A game is played
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Alex Another" has 1 played

    Scenario: A game won is won
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Sam Someone" has 1 won

    Scenario: Net hoops are the hoops scored less the hoops scored against
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Sam Someone" has net hoops of 3

    Scenario: Nothing is said of matches lost
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Alex Another" says nothing of matches lost

    Scenario: Nothing is said of games won over and above what was won
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Sam Someone" says nothing of games won

    Scenario: Nothing is said of net games
      When the standings of "Zed" of "Spring Open" are asked for
      Then the line of "Sam Someone" says nothing of net games

  Rule: A line says the player's place, and whether others share it

    Scenario: A player placed alone is placed and does not share it
      Given the block is to go by the tie break "other"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in "Block B" of "Spring Open"
      When the standings of "Block B" of "Spring Open" are asked for
      Then the line of "Sam Someone" is placed 1
      And the line of "Sam Someone" is not shared

    Scenario: Players who cannot be told apart share a place
      Given the block is to go by the tie break "other"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 17 in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in "Block B" of "Spring Open"
      When the standings of "Block B" of "Spring Open" are asked for
      Then the line of "Alex Another" is placed 2
      And the line of "Alex Another" is shared

    Scenario: Nobody has a place before any play has been counted
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has no place

  Rule: A line says whether the player has withdrawn

    Scenario: A player who has withdrawn is said to have
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" is withdrawn

    Scenario: A player who has not withdrawn is said not to have
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Alex Another" is not withdrawn

    Scenario: A player who has withdrawn has no place
      Given "Alex Another" has beaten "Chris Third" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Chris Third" 26 to 3 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then the line of "Sam Someone" has no place

  Rule: Only a block or a Swiss of a tournament the website has in use is answered

    Scenario: A knockout has no standings
      Given "organiser@example.com" has added the knockout "Finals" to "Spring Open"
      When the standings of "Finals" of "Spring Open" are asked for
      Then it is refused with "StandingsForApps.NoStandings"

    Scenario: A competition the tournament has not got is refused
      When the standings of a competition "Spring Open" has not got are asked for
      Then it is refused with "StandingsForApps.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then it is refused with "StandingsForApps.NoSuchCompetition"

    Scenario: A tournament the website has not got is refused
      When the standings of "Block A" of "Spring Open" are asked for on the website "example.org"
      Then it is refused with "StandingsForApps.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the standings of "Block A" of "Spring Open" are asked for
      Then it is refused with "StandingsForApps.NoSuchTournament"

    Scenario: An id that is not text is refused
      When the standings are asked for by something that is not text
      Then it is refused with "StandingsForApps.NotText"
