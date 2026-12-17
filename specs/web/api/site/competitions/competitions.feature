@postgres
Feature: A tournament's competitions, their players and their games, through the website's own interface

  The admin lists a tournament's competitions, suggests names for a new one,
  changes one or makes it another kind, lists its players and its games, says what a player carries
  forward into it, and lists the two teams of a test. A tournament and a
  competition are named in the address by the part of their ids after the
  slash.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so. Who else may ask
  differs by route, and is said in each Rule.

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
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the block "Block B" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

  Rule: A manager or a scorer lists a tournament's competitions

    In the tournament's order. A manager is told of every one, archived ones
    among them, and a scorer of those in use alone, since an archived one has
    no scores to enter.

    Scenario: A manager is told of a competition
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: The competitions are in the tournament's order
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A" before "Block B"

    Scenario: A competition says where it is found
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is found at "block-a"

    Scenario: A competition says what kind it is
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "block"

    Scenario: A manager is told of an archived competition, and that it is archived
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competition "Block B (1)" listed is archived

    Scenario: An archived competition gives up its name, so that another may have it
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed do not hold "Block B"

    Scenario: A scorer is told of a competition in use
      Given the caller is signed in as "scorer@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A scorer is not told of an archived competition
      Given "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed do not hold "Block B (1)"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the competitions of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the competitions of a tournament that is not there are asked for
      Then the website refuses it with "CompetitionsOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the competitions of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the competitions of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A reader is offered the names the website's competitions have, for the dialog to suggest from

    The names of competitions in tournaments that are not archived, each once,
    less those the tournament already has, since another of its competitions
    with the same name would be refused. Matching what is typed to them is the
    dialog's.

    Background:
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Semi Final" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"

    Scenario: A name the website's competitions have is offered
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered hold "Semi Final"

    Scenario: A name the tournament has already is not offered
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered do not hold "Block A"

    Scenario: A name is offered once
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Autumn Open" are asked for
      Then the names offered hold "Block B" once

    Scenario: A name only an archived tournament has is not offered
      Given "organiser@example.com" has archived the tournament "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered do not hold "Semi Final"

    Scenario: A reader with no tournament is offered them too
      Given the caller is signed in as "reader@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered hold "Semi Final"

    Scenario: The names are not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the names of competitions for "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the names of competitions for "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager changes a competition

    The name and what each match is the best of, and how many matches each two
    players play. A block that is changed is the same block, found at the
    address its name gave it.

    Scenario: A competition's name is changed
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website accepts it

    Scenario: The new name is the one listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Final Block"

    Scenario: What each match is the best of is changed
      Given the caller is signed in as "organiser@example.com"
      And each match is to be the best of 3
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed has matches that are the best of 3

    Scenario: How many matches each two players play is changed
      Given the caller is signed in as "organiser@example.com"
      And each two players are to play 2 matches
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed has each two players playing 2 matches

    Scenario: A name another competition of the tournament has is refused
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Block B"
      When the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.CompetitionNameTaken"

    Scenario: A match that is the best of none is refused
      Given the caller is signed in as "organiser@example.com"
      And each match is to be the best of 0
      When the competition "Block A" of "Spring Open" is changed
      Then the website names the broken rule "BestOf.TooSmall"

    Scenario: A refused change leaves the competition as it was
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Block B"
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a competition that is not there is changed
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A refusal for want of being a manager changes nothing
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be called "Final Block"
      And the competition "Block A" of "Spring Open" is changed
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A competition of an archived tournament may not be changed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.Archived"

    Scenario: A reader who is not signed in is told so
      Given the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the website says the reader is not signed in

  Rule: A manager changes a competition's kind

    A block, a knockout or a Swiss is made either of the other two, saying its
    name and its new shape as a change does, so long as no game is kept in it.
    A change of kind is asked for as such, apart from a change: a change of
    the wrong kind is still refused.

    Scenario: A competition's kind is changed
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the website accepts it

    Scenario: The new kind is the one listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      And the kind of the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "knockout"

    Scenario: A competition made a Swiss is listed as one
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a Swiss
      And the kind of the competition "Block B" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block B" listed is a "swiss"

    Scenario: A competition with a score is refused
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.CompetitionHasGames"

    Scenario: A refused change of kind leaves the competition as it was
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      And the kind of the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "block"

    Scenario: A competition made the kind it already is is refused
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a block
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.CompetitionAlreadyThatKind"

    Scenario: A scorer may not change its kind
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader who is not signed in is told so
      Given the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists a competition's players

    In the competition's order, the withdrawn among them, each as the
    tournament calls them now.

    Scenario: A player is listed
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: The players are in the competition's order
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone" before "Alex Another"

    Scenario: A player of the tournament who is not entered is not listed
      Given "organiser@example.com" has added the player "Pat Third" to "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed do not hold "Pat Third"

    Scenario: A player is not withdrawn
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed is not withdrawn

    Scenario: A withdrawn player is listed, and is withdrawn
      Given "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed is withdrawn

    Scenario: A player with no game in use has none
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed has no game in use

    Scenario: A player with a game in use has one
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed has a game in use

    Scenario: A player carries nothing forward until it is said
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the players listed hold "Sam Someone"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the players of a tournament that is not there are asked for
      Then the website refuses it with "PlayersOfCompetition.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the players of "Block A" of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the players of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the players of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager says what a player carries forward into a competition

    All seven counts are said again: matches and games won and lost, hoops
    for and against, and net SF%. A count left empty is nothing carried
    forward in it. Each is a whole number, and none is below nothing but net
    SF%, since more points can be made against a player than they made.

    Scenario: A carry forward is changed
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website accepts it

    Scenario: What was carried forward is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries 3 match wins forward

    Scenario: Net SF% carried forward is listed afterwards, below nothing as it may be
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-30" for the net SF%
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries -30 net SF% forward

    Scenario: A count that is left empty carries nothing forward
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      And the carry forward to set is "" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A count below nothing is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-1" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website names the broken rule "CarryForward.MatchWinsBelowZero"

    Scenario: A count that is not whole is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "2.5" for the game wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website names the broken rule "CarryForward.GameWinsNotWhole"

    Scenario: A count typed as a number in another way is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "1e2" for the hoops for
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website names the broken rule "CarryForward.HoopsForNotWhole"

    Scenario: Net SF% that is not whole is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "2.5" for the net SF%
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website names the broken rule "CarryForward.NetSfNotWhole"

    Scenario: A refused carry forward changes nothing
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-1" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An archived competition may not be changed
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website refuses it with "Tournament.CompetitionArchived"

    Scenario: A reader who is not signed in is told so
      Given the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists a competition's games

    In the order they were added, archived ones among them, each as the
    tournament calls its players now.

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"

    Scenario: A game says who won and who lost
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is lost by "Alex Another"

    Scenario: A game says what each side scored
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" was won with "26"
      And the game won by "Sam Someone" was lost with "17"

    Scenario: A game that is in use is not archived
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is not archived

    Scenario: An archived game is listed, and says so
      Given "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is archived

    Scenario: A withdrawn game is listed, and says so
      Given "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is withdrawn

    Scenario: A competition with no game lists none
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block B" of "Spring Open" are asked for
      Then the games listed are none

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the game won by "Sam Someone" is lost by "Alex Another"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the games of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: A tournament that is not there is refused
      Given the caller is signed in as "organiser@example.com"
      When the games of a tournament that is not there are asked for
      Then the website refuses it with "GamesOfCompetition.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the games of "Block A" of "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the games of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the games of "Block A" of "Spring Open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager or a scorer lists the two teams of a test

    So as to choose who won a game and who lost: the two teams, the first
    first, each with its players in use.

    Background:
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"

    Scenario: The first team is first
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is "Australia"
      And the second team is "England"

    Scenario: A team says its short name
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is known for short as "AUS"

    Scenario: A team lists its players
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team's players hold "Sam Someone"

    Scenario: A team with no players lists none
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the second team's players hold nobody

    Scenario: A scorer lists them
      Given the caller is signed in as "scorer@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the first team is "Australia"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition that is not a test is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of the competition "Block A" of "Spring Open" are asked for
      Then the website refuses it with "Tournament.NotATest"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the teams of a competition that is not there are asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the teams of the test "AUS v ENG" of "Spring Tests" are asked for
      Then the website says the reader is not signed in
