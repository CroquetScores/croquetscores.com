Feature: The games of a test

  A test is one of a tournament's competitions (`add_test.feature`), and its
  games are kept with it, as a block's are (`add_game.feature`): added,
  corrected, archived and restored as any competition's are, and listed in
  the order they were added. This says only what is a test's own, and what
  is said of games there is not said again here.

  A test is between two teams, and its games are between their players: each
  game is between a player of one team and a player of the other, and either
  may win it. A test has no players entered in it, as a block does. Its
  players are its teams' (`team_player.feature`), who are the tournament's to
  know, so whatever adds a game says which team each of its players plays
  for, and whether either is archived, as it says what kind of competition
  it is. A game between two players of the same team is refused, since it is
  not a game between the teams. A game with a player who plays for neither
  is refused as a game with a player a competition does not have is. An
  archived player is out of the way (`archive_team_player.feature`), so a game
  with one is refused as the player refuses it.

  A test's games know its players by their ids in their teams, which is how
  the TypeScript site keeps them, so a test's games kept by either site are
  read back the same way.

  A test has no draw, but it has matches, as a block does (`add_game.feature`):
  two players who meet play a match of the test's best-of (`add_test.feature`),
  and a game between two players whose match is decided, one of them having
  won more games than the other could still win, or every game of it having
  been played, is refused with `Competition.MatchDecided`. A drawn game is one
  of the match's games played, won by neither, and drawn games are the
  tournament's to allow, as anywhere (`game.feature`). A best-of may be even,
  so a match can be shared. How many matches a test is expected to have is a
  limit on the matches it starts (`expected_matches.feature`), a match being
  started once its two players have a game in use. Once as many have started
  as it is expected to have, a game between two players who have not met is
  refused with `Competition.ExpectedMatchesReached`, while a game of a match
  already started is asked only what its match asks. An archived game starts
  no match. Restoring a game, and correcting one to other players, ask it too.

  Correcting a game can change who played it (`correct_game.feature`), and a
  correction in a test asks of its players what adding asks. Restoring an
  archived game asks it too, of the test as it now is, so a game whose player
  has since been archived is not restored until they are, and one whose
  player's team is no longer in the test, since the test was changed
  (`update_test.feature`), is not restored at all.

  A scenario that does not say what a test's matches are the best of has them
  each the best of 1, and one that does not say how many matches it is
  expected to have has it expected to have 21.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a test between the teams "Australia" and "England"
    And the test is expected to have 21 matches
    And "Sam Someone" plays for "Australia"
    And "Alex Another" plays for "Australia"
    And "Chris Third" plays for "England"
    And "Pat Fourth" plays for "England"

  Rule: A game in a test is between a player of each of its teams

    Scenario: Adding a game to a test records it
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then it has recorded 1 event
      And the first thing it recorded is a game being added

    Scenario: A game added is one of the test's games
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then the competition has the game of "Sam Someone" beating "Chris Third" 26 to 17

    Scenario: A player of the second team can win
      Given the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 17 is added
      Then the competition has the game of "Chris Third" beating "Sam Someone" 26 to 17

    Scenario: A game between two players of the first team is refused
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then it is refused for breaking "Competition.SameTeam"

    Scenario: A game between two players of the second team is refused
      Given the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Pat Fourth" 26 to 17 is added
      Then it is refused for breaking "Competition.SameTeam"

    Scenario: A game with a player of neither team is refused
      Given "Kim Keeper" plays for "Scotland"
      And the competition is rebuilt from its stream
      When the game of "Kim Keeper" beating "Chris Third" 26 to 17 is added
      Then it is refused for breaking "Competition.NoSuchPlayer"

    Scenario: A game with an archived player is refused
      Given "Chris Third" is archived from "England"
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is added
      Then it is refused for breaking "TeamPlayer.Archived"

    Scenario: A refused game is not kept
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Alex Another" 26 to 17 is added
      Then the competition has 0 games

  Rule: Two players play a match of the test's best-of

    Scenario: A second game of a match not yet decided is added
      Given the test's matches are each the best of 3
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A game of a match already decided is refused
      Given the test's matches are each the best of 3
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 3 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match the best of 1 is decided by its one game
      Given the test's matches are each the best of 1
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 20 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: A match the best of 2 shared one each is decided
      Given the test's matches are each the best of 2
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Chris Third" beating "Sam Someone" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 3 is added
      Then it is refused for breaking "Competition.MatchDecided"

    Scenario: Another pair's match is a match of its own
      Given the test's matches are each the best of 1
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Pat Fourth" 26 to 20 is added
      Then the competition has 2 games

    Scenario: An archived game does not decide a match
      Given the test's matches are each the best of 1
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

  Rule: A test starts no more matches than it is expected to have

    Scenario: A game that would start a match beyond those expected is refused
      Given the test is expected to have 1 match
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Pat Fourth" 26 to 20 is added
      Then it is refused for breaking "Competition.ExpectedMatchesReached"

    Scenario: A game that starts the last match expected is added
      Given the test is expected to have 2 matches
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Pat Fourth" 26 to 20 is added
      Then the competition has 2 games

    Scenario: Another game of a match already started is added
      Given the test is expected to have 1 match
      And the test's matches are each the best of 3
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Chris Third" beating "Sam Someone" 26 to 20 is added
      Then the competition has 2 games

    Scenario: An archived game starts no match
      Given the test is expected to have 1 match
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the game of "Alex Another" beating "Pat Fourth" 26 to 20 is added
      Then the competition has 2 games

    Scenario: A game restored that would start a match beyond those expected is refused
      Given the test is expected to have 1 match
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And the game of "Alex Another" beating "Pat Fourth" 26 to 20 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is restored
      Then it is refused for breaking "Competition.ExpectedMatchesReached"

    Scenario: A game corrected to the players of the only match started is corrected
      Given the test is expected to have 1 match
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is corrected to "Alex Another" beating "Pat Fourth" 26 to 17
      Then the competition has the game of "Alex Another" beating "Pat Fourth" 26 to 17

  Rule: What any game asks is asked of a game in a test

    Scenario: A game whose winner made fewer points is refused as a game refuses it
      Given the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 17 to 26 is added
      Then it is refused for breaking "Game.WinnerNotAhead"

  Rule: A correction in a test asks of its players what adding asks

    Scenario: A game corrected to be between two players of one team is refused
      Given the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is corrected to "Sam Someone" beating "Alex Another" 26 to 17
      Then it is refused for breaking "Competition.SameTeam"

    Scenario: A game corrected to other players of each team is kept
      Given the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is corrected to "Alex Another" beating "Pat Fourth" 26 to 17
      Then the competition has the game of "Alex Another" beating "Pat Fourth" 26 to 17

  Rule: A game restored in a test asks of its players what adding asks

    Scenario: A game whose player has since been archived is not restored
      Given the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And "Chris Third" is archived from "England"
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is restored
      Then it is refused for breaking "TeamPlayer.Archived"

    Scenario: A game whose players are in use is restored
      Given the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is restored
      Then the competition's game of "Sam Someone" beating "Chris Third" 26 to 17 is not archived

    Scenario: A game whose player's team is no longer in the test is not restored
      Given "Kim Keeper" plays for "Scotland"
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was added to it
      And the game of "Sam Someone" beating "Chris Third" 26 to 17 was archived
      And the test is now between the teams "Australia" and "Scotland"
      And the competition is rebuilt from its stream
      When the game of "Sam Someone" beating "Chris Third" 26 to 17 is restored
      Then it is refused for breaking "Competition.NoSuchPlayer"
