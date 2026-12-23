@postgres
Feature: A knockout of a tournament, for anybody to read

  A knockout's pages show it three ways, as a block's do: as a grid, its
  draw drawn out round by round (`knockout.feature`), as a summary
  (`knockout_summary.feature`) and in order of play
  (`order_of_play.feature`). The application answers all three: the
  knockout, found by its slug, with its name; its rounds, first round first,
  each with what its matches are the best of and its matches in the order of
  the draw; and every game of the knockout in use, in the order they were
  added, each with when it was added, which a correction does not move.

  A knockout's draw is its players in the order they were entered or moved
  to, place 1 meeting place 2, place 3 meeting place 4, and so on, and the
  winners of neighbouring matches meeting in the next round
  (`knockout_play.feature`). A match is answered with its two sides, each a
  player, a bye, an empty place or a place not yet known, since who plays in
  a later round is not known until the matches before it are decided. A
  place is empty where the draw is not yet full: a place of the first round
  nobody has been entered in, and a later place fed by a match with such a
  place in it. Any other later place with nobody in it is a bye: one fed by
  two byes, or by a bye and a player who withdrew before taking it, since
  neither sends anybody through, and the draw is full. A player is answered
  as the tournament's other pages show one: their name, what they represent,
  the flag they fly, where their own page is found, and whether they have
  withdrawn.

  A knockout's games are never answered as withdrawn: a game of its own
  cannot be withdrawn (`withdraw_game.feature`), and a withdrawn player's
  games there count, unlike a block's or a Swiss's, since each decided a
  match that stands (`withdraw_player.feature`, `knockout_play.feature`).

  A match is answered with its games, oldest first, each with which side won
  it and both scores as they were typed, and with its winner once it is
  decided: the side that has won more than half the games it is the best of,
  the player drawn against a bye, or the player whose opponent has
  withdrawn. A match not yet decided has no winner.

  The pages are a section of the tournament's, so the tournament is answered
  with it as with a block (`public_pages/public_block_of_tournament/`): its name,
  where it is found now, and its competitions in use with where each is
  found.

  Only a knockout is answered here. A block, a Swiss and a test are answered
  as one, and asking for one here is refused as
  `PublicKnockoutOfTournament.NotAKnockout`. A slug no competition of the
  tournament has, or an archived competition's, is refused as `PublicKnockoutOfTournament.NoSuchCompetition`, and an address no
  tournament of the website has been found at, or an archived tournament's,
  as `PublicKnockoutOfTournament.NoSuchTournament`. An address the tournament
  has moved on from still finds it, and it is answered with where it is found
  now.

  A knockout is for anybody to read, so nobody need be signed in to ask, and
  every scenario here asks with nobody signed in.

  Where a scenario says nothing else, the knockout has a draw of 4 places,
  its first round the best of 3 and its final the best of 1, and its players
  were entered in the order "Sam Someone", "Alex Another", "Chris Third" and
  "Pat Fourth", so that Sam meets Alex and Chris meets Pat.

  The tournament's subtitle is answered with it, in Markdown as it is kept
  (`tournament_subtitle.feature`), since every page of a tournament shows it
  beneath its name in the header (`layout.feature`). A tournament with no
  subtitle is answered with none.

  So are its manager's notes, each by its id with when it last changed
  (`public_manager_notes_of_tournament.feature`), since every page of a
  tournament marks its Notes section while a reader has a note there they
  have not read as it is now (`notes.feature`).

  So are its commentaries, each by its id with when it last changed
  (`read_models/commentaries_by_tournament.feature`), since every page of a tournament
  marks its Commentary section the same way (`commentaries.feature`).

  What a page shows of a knockout is kept as the events say it, so that
  answering it does not rebuild the tournament or the competition from their
  streams. The draw, the byes, who has withdrawn and in what order, and the
  games that count are all kept, and the matches are played out of them as they
  are everywhere else (`knockout_play.feature`). The application is given no
  event store to answer it with, only the read models, so no scenario here takes
  the streams away to show it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the player "Chris Third"
    And "organiser@example.com" has added the player "Pat Fourth"
    And its first round is to be the best of 3
    And its second round is to be the best of 1
    And "organiser@example.com" has added the knockout "Finals"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition
    And "Chris Third" is entered in the competition
    And "Pat Fourth" is entered in the competition

  Rule: The knockout is answered by its slug

    Scenario: The knockout's name is answered
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered is called "Finals"

    Scenario: The tournament is answered with the knockout
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is found at "2026/gc/spring-open"

  Rule: The knockout is answered with the most hoops a game in it is played to

    Its page says so where it is not the usual for the sport
    (`knockout.feature`), so the knockout is answered with the most it has and the
    sport's usual is the tournament's to say. A knockout with no most is
    answered with none.

    Scenario: A knockout added without saying is answered with the usual
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered has a maximum of 26 hoops

    Scenario: A knockout added with a most is answered with it
      Given the competition is to be played to a most of 14 hoops
      And "organiser@example.com" has added the knockout "Short Knockout"
      When the knockout "short-knockout" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered has a maximum of 14 hoops

    Scenario: A knockout added with no most is answered with none
      Given the competition is to be played to no most hoops
      And "organiser@example.com" has added the knockout "Open Knockout"
      When the knockout "open-knockout" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered has no maximum number of hoops

    Scenario: The sport's usual is answered with the knockout
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered has the usual of 26 hoops

  Rule: Its rounds are answered, first round first, each with what its matches are the best of

    Scenario: Every round is answered
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then 2 rounds of the knockout are answered

    Scenario: A round is answered with what its matches are the best of
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first round of the knockout answered is the best of 3

    Scenario: The final is answered with what it is the best of
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the second round of the knockout answered is the best of 1

    Scenario: A knockout updated is answered with its rounds as they are now
      Given the update makes its first round the best of 5
      And "organiser@example.com" has updated the knockout "Finals"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first round of the knockout answered is the best of 5

    Scenario: Each round has half the matches of the one before
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then 2 matches of the first round of the knockout are answered
      And 1 match of the second round of the knockout is answered

  Rule: The first round's matches are the draw's places in pairs

    Scenario: The first two places meet in the first match
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the first round answered is "Sam Someone"
      And the second side of the first match of the first round answered is "Alex Another"

    Scenario: The next two places meet in the next match
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the second match of the first round answered is "Chris Third"
      And the second side of the second match of the first round answered is "Pat Fourth"

    Scenario: A player moved in the draw meets whoever is beside them now
      Given "Chris Third" has been moved up in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered is "Chris Third"

    Scenario: A bye is answered as a bye
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And a bye is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered is a bye

    Scenario: A player is answered with where their page is found
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the first round answered is found at "2026/ac/spring-open/players/sam-someone"

    Scenario: A withdrawn player is answered as withdrawn
      Given "Alex Another" has withdrawn from the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered has withdrawn

  Rule: A later round's sides are the winners of the matches before it, or not yet known

    Scenario: A side is not yet known until the match before it is decided
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is not yet known

    Scenario: The winner of a match is a side of the next
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is "Sam Someone"

    Scenario: The winner of the next match is the other side
      Given "Pat Fourth" has beaten "Chris Third" 26 to 17 in the competition
      And "Pat Fourth" has beaten "Chris Third" 26 to 3 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the second round answered is "Pat Fourth"

    Scenario: A player drawn against a bye is a side of the next round
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And a bye is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is "Sam Someone"

    Scenario: Two byes drawn together send a bye to the next round
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And a bye is entered in the competition
      And a bye is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the second round answered is a bye

    Scenario: A place of a draw not yet full is empty
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the second match of the first round answered is empty

    Scenario: A later place fed by places not yet filled is empty, not a bye
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the second round answered is empty

    Scenario: A later place fed by a bye and a place not yet filled is empty
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And a bye is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the second round answered is empty

    Scenario: A later place fed by a bye and a player who withdrew is a bye
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And a bye is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      And "Sam Someone" has withdrawn from the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is a bye

  Rule: Of two players drawn together who have both withdrawn, the one who withdrew later goes through

    A player who withdraws from a knockout keeps their place in the draw, so
    the order they are in says nothing of when they withdrew, and the order
    they withdrew in is kept beside it. Of two drawn together who have both
    withdrawn, the one who withdrew first lost the match then, and the other
    had won it by the time they withdrew too (`knockout_play.feature`), so the
    page sends through whoever the competition sends through, whichever of
    them was drawn first.

    Scenario: The player who withdrew later is a side of the next round
      Given "Alex Another" has withdrawn from the competition
      And "Sam Someone" has withdrawn from the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is "Sam Someone"

    Scenario: A withdrawal reversed and made again counts from when it was made again
      Given "Sam Someone" has withdrawn from the competition
      And "Alex Another" has withdrawn from the competition
      And the withdrawal of "Sam Someone" from the competition has been reversed
      And "Sam Someone" has withdrawn from the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the second round answered is "Sam Someone"

  Rule: A losers knockout's places are those of the matches its players lost

    A losers knockout takes the losers of a round of another knockout, each
    in the place of the match they lost (`add_losers_knockout.feature`), so a
    place whose match is not yet decided is somebody not yet known, not an
    empty place of a draw not yet full, and the place of a match that was a
    bye, which nobody lost, is a bye.

    Scenario: A loser is in the place of the match they lost
      Given "Chris Third" has beaten "Pat Fourth" 26 to 17 in the competition
      And "Chris Third" has beaten "Pat Fourth" 26 to 3 in the competition
      And the losers knockout is to take the losers of "Finals"
      And "organiser@example.com" has added the losers knockout "Plate"
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered is "Pat Fourth"

    Scenario: A losers knockout updated still has its losers in the places of the matches they lost
      Given "Chris Third" has beaten "Pat Fourth" 26 to 17 in the competition
      And "Chris Third" has beaten "Pat Fourth" 26 to 3 in the competition
      And the losers knockout is to take the losers of "Finals"
      And "organiser@example.com" has added the losers knockout "Plate"
      And the update makes its first round the best of 5
      And "organiser@example.com" has updated the knockout "Plate"
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered is "Pat Fourth"

    Scenario: The place of a match that was a bye is a bye
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And a bye is entered in the competition
      And the losers knockout is to take the losers of "Plate"
      And "organiser@example.com" has added the losers knockout "Consolation"
      When the knockout "consolation" of the tournament at "2026/ac/spring-open" is asked for
      Then the second side of the first match of the first round answered is a bye

    Scenario: The place of a match not yet decided is not yet known
      Given "Chris Third" has beaten "Pat Fourth" 26 to 17 in the competition
      And "Chris Third" has beaten "Pat Fourth" 26 to 3 in the competition
      And the losers knockout is to take the losers of "Finals"
      And "organiser@example.com" has added the losers knockout "Plate"
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side of the first match of the first round answered is not yet known

  Rule: A match is answered with its games, oldest first, and its winner once decided

    Scenario: A match's game is answered with the side that won it
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the first match of the first round answered was won by the second side

    Scenario: A match's game is answered with each side's score as typed
      Given "Alex Another" has beaten "Sam Someone" 26tp to 17 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first side scored "17" in the first game of the first match of the first round answered
      And the second side scored "26tp" in the first game of the first match of the first round answered

    Scenario: A match's games are oldest first
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the first match of the first round answered was won by the second side
      And the second game of the first match of the first round answered was won by the first side

    Scenario: An archived game is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the first match of the first round are answered

    Scenario: A match won more than half its games is won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first match of the first round answered was won by its first side

    Scenario: A match not yet decided has no winner
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first match of the first round answered is not yet decided

    Scenario: A match against a bye is won by the player
      Given "organiser@example.com" has added the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And a bye is entered in the competition
      And "Chris Third" is entered in the competition
      And "Pat Fourth" is entered in the competition
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then the first match of the first round answered was won by its first side

    Scenario: A match against a withdrawn player is won by their opponent
      Given "Alex Another" has withdrawn from the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first match of the first round answered was won by its first side

  Rule: Every game of the knockout in use is answered, in the order they were added

    Scenario: The games are answered in the order they were added
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Pat Fourth" has beaten "Chris Third" 26 to 3 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the knockout answered was won by "Sam Someone"
      And the second game of the knockout answered was won by "Pat Fourth"

    Scenario: A game is answered with when it was added
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the knockout answered was added at "2026-10-03T10:00:00Z"

    Scenario: A corrected game is answered with when it was added, not when it was corrected
      Given the moment "2026-10-03T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the moment "2026-10-03T11:00:00Z"
      And the score of "Sam Someone" beating "Alex Another" has been corrected to 26 to 20
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the knockout answered was added at "2026-10-03T10:00:00Z"

    Scenario: A game is answered with the round it was played in
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in the competition
      And "Pat Fourth" has beaten "Chris Third" 26 to 17 in the competition
      And "Pat Fourth" has beaten "Chris Third" 26 to 3 in the competition
      And "Sam Someone" has beaten "Pat Fourth" 26 to 1 in the competition
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the first game of the knockout answered was played in round 1
      And the last game of the knockout answered was played in round 2

    Scenario: An archived game of the knockout is not answered
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been archived
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 games of the knockout are answered

  Rule: Only a knockout of a tournament a reader is sent to is answered

    Scenario: A slug no competition has is refused
      When the knockout "plate" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NoSuchCompetition"

    Scenario: An archived knockout is refused
      Given the competition is archived
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NoSuchCompetition"

    Scenario: A block is refused
      Given "organiser@example.com" has added the block "Block A"
      When the knockout "block-a" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NotAKnockout"

    Scenario: A Swiss is refused
      Given "organiser@example.com" has added the Swiss "Swiss"
      When the knockout "swiss" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NotAKnockout"

    Scenario: A test is refused
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the test
      When the knockout "aus-v-eng" of the tournament at "2026/ac/spring-tests" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NotAKnockout"

    Scenario: An address no tournament has been found at is refused
      When the knockout "finals" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicKnockoutOfTournament.NoSuchTournament"

  Rule: The knockout is answered with whether it is played as Advantage Golf Croquet

    Its page says so (`knockout.feature`). Its matches are decided by the
    games won, and a game in an Advantage knockout is won by the higher scoring
    fraction (`add_game.feature`), so nothing else about how it is answered
    changes.

    Scenario: A knockout played as Advantage is answered as such
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is to be Advantage
      And "organiser@example.com" has added the knockout "Golf Finals"
      When the knockout "golf-finals" of the tournament at "2026/gc/spring-golf" is asked for
      Then the knockout answered is played as Advantage

    Scenario: A knockout not played as Advantage is answered as not
      When the knockout "finals" of the tournament at "2026/ac/spring-open" is asked for
      Then the knockout answered is not played as Advantage
