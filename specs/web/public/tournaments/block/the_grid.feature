@browser @postgres
Feature: A block's page shows its results as a grid

  Each competition of a tournament is a section of it, found at the
  tournament's address followed by the competition's slug, as
  "/2026/ac/spring-open/competitions/block-a". A block's page there
  shows its results as a grid (`public_block_of_tournament.feature`),
  and is headed by the block's name.

  The grid has a row for each player entered in the block, in the block's
  order, headed by the player as the tournament's other pages show one: their
  name, leading to their own page, what they represent and their flag. A
  withdrawn player's row says they have withdrawn, and their name is struck
  through, still underlined as the link it is, as are their games, which
  count for nothing (`public_block_of_tournament.feature`).

  It has a column for each player too, in the same order, so that the cell where
  a player's row meets their opponent's column holds the games between them. A
  column is headed by the player's initials, since there is no room across a
  phone for every name, and is named in full for whatever reads the page aloud.
  A player's initials are the first letter or digit of each word of their name,
  a word being what spaces part, so "Kerri-Ann Organ" is "KO". A doubles pair's
  are each player's joined by an ampersand, so "Tim Murphy & Alison Sharpe" is
  "TM&AS", and where the last name is said once, as in "Rosie & Pete Landrebe",
  it is the last name of both, so that is "RL&PL" (`pair_name.feature`). Where a
  player's row meets their own column there is nothing to hold, and the cell is
  blacked out.

  A cell holds the row player's score in each game against the column
  player, as it was typed, oldest first, one beneath another, so that a best
  of 3 has room for three. Each score is marked as won, lost or drawn, for
  the row player, so the same game reads as won in one player's row and lost
  in the other's. The marks are told apart by more than colour. A withdrawn
  game was played, so it is in its cell, but it counts for nothing
  (`withdraw_game.feature`), so it is marked as withdrawn, struck through,
  and left out of the totals.

  After the players' columns come each player's totals. Where each match is a
  single game, a game won is a match won, and the totals are the player's
  wins and their net hoops, headed "Wins" and "Net Hoops", with their matches
  before them only where a carry forward makes the two differ, as below. Where
  a match is the best of more than one game, the totals are the matches they
  have won, their net games, the games they have won and their net hoops,
  headed "Matches", "Net Games", "Games" and "Net Hoops", in that order, since
  matches decide a block before games and games before hoops. A heading of
  more than one word has a word to a line, so that its column is no wider
  than its numbers need.

  A manager can say what a player brings into the block from play not scored
  in it (`carry_forward.feature`), and the totals count it with what was
  played (`public_block_of_tournament.feature`). Where anybody entered in the
  block carries something forward, a withdrawn player among them, the grid
  shows what, in a group of columns between the players' columns and the
  totals, headed "Carry Forward" on a row above them. A count given as 0 is
  something carried forward, as a count never given is not. The group's
  columns are the totals', headed with the same words in the same order, and
  each holds what the carry forward adds to the total of its name: match wins
  under "Matches", game wins less game losses under "Net Games", game wins
  under "Games", and hoops for less hoops against under "Net Hoops". An
  Advantage block's carried "Net SF%" is the net SF% carried forward, and
  hoops carried forward count for nothing in it (below), as net SF% carried
  forward counts for nothing in any other block. Where each match is a
  single game they are "Wins", which is game wins, since the total of that
  name is the games won, and "Net Hoops". So a total less what is carried is
  what was played in the block. Match losses are not shown, as no total is
  headed with them. Each carried column is named in full for whatever reads
  the page aloud, as "Carry Forward Matches", as a player's column is behind
  their initials, and a heading of more than one word has a word to a line,
  as the totals' have. Its numbers are plain, as the totals' are. A carried
  column is blank for a player who carries none of the counts behind it, and
  where they carry one of them, one they do not carry counts as 0. A
  withdrawn player's carry forward is shown, struck through as their games
  are, since it was given but counts for nothing. Where nobody carries
  anything forward, the grid has no such columns.

  Where each match is a single game a game played and won is a match won, but
  a carry forward is given as six counts, and nothing holds the match wins in
  it to the game wins. The placings count the match wins
  (`public_block_of_tournament.feature`), so where anybody entered in the
  block, a withdrawn player among them, carries forward match wins other than
  their game wins, "Wins" alone would not say why the players are placed as
  they are. There the totals and the carried columns are "Matches", "Wins"
  and "Net Hoops", in that order, "Matches" being the matches won, under which
  the match wins are carried. A count not carried is taken as 0 in telling
  whether the two differ, as the totals take it, so match wins of 0 and game
  wins never given do not differ.

  The last column is each player's place, headed "#": "1" for the first, and
  "=2" where others share second, as players do who cannot be told apart
  (`placings_of_block.feature`). A withdrawn player has no place, so theirs is
  blank. Beneath the grid, where any players are level on the matches they
  have won, the page says how they are told apart, as the block's tie break
  has it (`tie_break.feature`): by net games then net hoops then who beat who,
  without net games where each match is a single game, or by who beat who
  alone; or that there is no known way. Where none are level, it says
  nothing.

  The grid is wider than a phone when a block has more than a few players,
  so on a phone the grid scrolls across within the page, and the page itself
  is no wider than the window.

  Its sections are the tournament's, with the block marked.

  The grid is one of three views of a block: the grid, a summary
  (`block_summary.feature`) and the order of play (`order_of_play.feature`).
  Each is at the block's address followed by its own name, "grid", "summary"
  and "order-of-play", and each, on the same line as its heading and against
  the right edge, offers all three, Grid, Summary and Order of Play, the one
  being read marked as the view being read. Where there is not room beside
  the heading, they wrap beneath it.

  A reader who chooses a view keeps it until they choose another: the block's
  own address, which is where the section bar and every other page lead,
  shows the view they chose last, and the grid where they have chosen none,
  since it is the whole of the block at once. Opening a view at its own
  address is choosing it, whether by pressing it among the views offered or
  by following a link to it. The choice is one for every block, knockout and
  Swiss (`knockout.feature`, `swiss.feature`), on every tournament, so that a
  reader who follows a tournament on a phone chooses the summary once rather
  than once a competition.

  The choice is kept in a cookie for a year, held to the standard the theme's
  is (`theme.feature`): never sent in the clear, and not to be read by a
  script on the page.

  A block that is archived and a slug no competition has are not pages; nor
  is any block of an archived tournament, or one the website never had. A
  knockout or a Swiss at the same address is shown as one
  (`knockout.feature`, `swiss.feature`). An address the tournament has moved
  on from leads to the block where the tournament is now.

  Where a scenario says nothing else, the tournament is for the sport "ac"
  and starts on 3 October 2026, and its block is the best of 3, so that two
  players can meet more than once.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-03T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And the block is to be the best of 3
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

  Rule: The page is the block's, for anybody

    Scenario: The page is headed by the block's name
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the competition is headed "Block A"

    Scenario: A reader not signed in is shown the grid
      Given nobody is signed in
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "26"

  Rule: A block played to other than the usual number of hoops says so

    Scenario: A block played to 14 hoops says so
      Given the competition is said to have a maximum of 14 hoops
      And "organiser@example.com" has added the block "Short Block" to "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/short-block" is opened
      Then the competition says it is played to 14 hoops

    Scenario: A block played to the usual number of hoops says nothing of it
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the competition does not say how many hoops it is played to

    Scenario: A block with no most says nothing of it
      Given the competition is said to have no maximum number of hoops
      And "organiser@example.com" has added the block "Open Block" to "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/open-block" is opened
      Then the competition does not say how many hoops it is played to

  Rule: A row for each player, in the block's order

    Scenario: The players' rows are in the block's order
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first row of the grid is "Sam Someone"
      And the second row of the grid is "Alex Another"

    Scenario: A player moved in the block is where they were moved to
      Given "organiser@example.com" has moved the player "Alex Another" in "Block A" of "Spring Open" up
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first row of the grid is "Alex Another"

    Scenario: A player's row says what they represent
      Given the player is to represent "Canterbury"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid says they represent "Canterbury"

    Scenario: A player's name leads to their own page
      Given the page at "/2026/ac/spring-open/competitions/block-a" is open
      When the name of "Alex Another" in the grid is pressed
      Then the address is "/2026/ac/spring-open/players/alex-another"

    Scenario: A withdrawn player's row says they have withdrawn
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Alex Another" in the grid says they have withdrawn

    Scenario: A player who has not withdrawn does not say so
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Sam Someone" in the grid does not say they have withdrawn

  Rule: A column for each player, headed by their initials

    Scenario: The players' columns are in the block's order
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first column of the grid is headed "SS"
      And the second column of the grid is headed "AA"

    Scenario: A column is named in full
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first column of the grid is named "Sam Someone"

    Scenario Outline: A player's initials are the first letter or digit of each word of their name
      Given "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the player "<name>" to "Spring Open"
      And "organiser@example.com" has entered the player "<name>" in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first column of the grid is headed "<initials>"

      Examples:
        | name            | initials |
        | Kerri-Ann Organ | KO       |
        | Jan van Dijk    | JvD      |
        | Agent 007       | A0       |
        | 李 小龍         | 李小     |

    Scenario Outline: A doubles pair's initials are each player's, joined by an ampersand
      Given "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the player "<pair>" to "Spring Open"
      And "organiser@example.com" has entered the player "<pair>" in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first column of the grid is headed "<initials>"

      Examples:
        | pair                         | initials |
        | Tim Murphy & Alison Sharpe   | TM&AS    |
        | Tim Murphy / Alison Sharpe   | TM&AS    |
        | Tim Murphy + Alison Sharpe   | TM&AS    |
        | Tim Murphy and Alison Sharpe | TM&AS    |
        | Rosie & Pete Landrebe        | RL&PL    |
        | Rosie and Pete Landrebe      | RL&PL    |

    Scenario: Where a player meets themselves the cell is blacked out
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the cell where "Sam Someone" meets "Sam Someone" is blacked out

  Rule: A cell holds the row player's score in each game against the column player

    Scenario: A cell holds the row player's score
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "26"

    Scenario: The opponent's cell holds their own score
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Alex Another" meets "Sam Someone" is "17"

    Scenario: A score is shown as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "26tp"

    Scenario: A score won is marked as won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is marked as won

    Scenario: A score lost is marked as lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Alex Another" meets "Sam Someone" is marked as lost

    Scenario: A score drawn is marked as drawn
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another" to "Autumn Open"
      And the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Autumn Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Autumn Open"
      And "Sam Someone" has beaten "Alex Another" 17 to 17 in "Block A" of "Autumn Open"
      When the page at "/2026/ac/autumn-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is marked as drawn

    Scenario: The games between two players are oldest first
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 20 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "26"
      And the second score where "Sam Someone" meets "Alex Another" is "20"

    Scenario: An archived game is not shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the cell where "Sam Someone" meets "Alex Another" is empty

  Rule: A withdrawn game is shown, struck through, and counts for nothing

    Scenario: A withdrawn game is shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "26"

    Scenario: A withdrawn game is marked as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is marked as withdrawn

    Scenario: A game not withdrawn is not marked as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is not marked as withdrawn

    Scenario: A withdrawn game is struck through
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is struck through

    Scenario: A withdrawn game is not counted in the totals
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Games" of "Sam Someone" in the grid are "0"

  Rule: A withdrawn player's name and games are struck through, and their games count for nothing

    Scenario: A withdrawn player's name is struck through
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the name of "Alex Another" in the grid is struck through

    Scenario: A player who has not withdrawn is not struck through
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the name of "Sam Someone" in the grid is not struck through

    Scenario: A withdrawn player's name is still underlined, as a link is
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the name of "Alex Another" in the grid is underlined

    Scenario: A withdrawn player's game is marked as withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Alex Another" meets "Sam Someone" is marked as withdrawn

    Scenario: A withdrawn player's game is struck through in their opponent's row too
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is struck through

    Scenario: A withdrawn player's game is not counted in the totals
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Games" of "Sam Someone" in the grid are "0"

  Rule: Where a match is the best of more than one game, the totals are matches, net games, games and net hoops

    Scenario: The totals are headed in order
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first total of the grid is headed "Matches"
      And the second total of the grid is headed "Net Games"
      And the third total of the grid is headed "Games"
      And the fourth total of the grid is headed "Net Hoops"

    Scenario: A total headed in two words has a word to a line
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the second total of the grid is headed in 2 lines

    Scenario: A total headed in one word has one line
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the first total of the grid is headed in 1 line

    Scenario: A player's matches are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Matches" of "Sam Someone" in the grid are "1"

    Scenario: A player's net games are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Net Games" of "Alex Another" in the grid are "-2"

    Scenario: A player's games are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Games" of "Sam Someone" in the grid are "2"

    Scenario: A player's net hoops are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the "Net Hoops" of "Alex Another" in the grid are "-9"

  Rule: Where each match is a single game, the totals are wins and net hoops

    Background:
      Given the block is to be the best of 1
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"

    Scenario: The totals are headed in order
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the first total of the grid is headed "Wins"
      And the second total of the grid is headed "Net Hoops"

    Scenario: There are two totals
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the grid has 2 totals

    Scenario: A player's wins are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the "Wins" of "Sam Someone" in the grid are "1"

    Scenario: A player's net hoops are shown
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the "Net Hoops" of "Alex Another" in the grid are "-9"

  Rule: The last column is each player's place

    Scenario: The last column is headed #
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the place column of the grid is headed "#"

    Scenario: The first player's place is 1
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the place of "Alex Another" in the grid is "1"

    Scenario: The player after is second
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the place of "Sam Someone" in the grid is "2"

    Scenario: A place players share is marked with an equals sign
      Given "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And the block is to go by the tie break "other"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the place of "Sam Someone" in the grid is "=2"
      And the place of "Chris Third" in the grid is "=2"

    Scenario: Nobody has a place before anything is played
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the place of "Sam Someone" in the grid is ""

    Scenario: A withdrawn player's place is blank
      Given "organiser@example.com" has withdrawn the player "Alex Another" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the place of "Alex Another" in the grid is ""

  Rule: Beneath the grid, where players are level on matches won, the page says how they are told apart

    Scenario: Net games then net hoops then who beat who is said in full
      Given "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the page says "Tie breaks are decided by net games then net hoops then who beat who."

    Scenario: Net games are left out where each match is a single game
      Given the block is to be the best of 1
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the page says "Tie breaks are decided by net hoops then who beat who."

    Scenario: Who beat who alone is said
      Given the block is to go by the tie break "who-beat-who"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the page says "Tie breaks are decided by who beat who."

    Scenario: That there is no known way is said
      Given the block is to go by the tie break "other"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block B" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block B" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-b" is opened
      Then the page says "There is no known tie break method."

    Scenario: Nothing is said where no players are level
      Given "Alex Another" has beaten "Sam Someone" 26 to 17 in "Block A" of "Spring Open"
      And "Alex Another" has beaten "Sam Someone" 26 to 3 in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the page does not say "Tie breaks are decided by net games then net hoops then who beat who."

  Rule: A game won on equal scoring fractions shows its winner's mark

    A cell holds the score as it was kept, so a winner declared on equal scoring
    fractions (`add_game.feature`) shows "50% (3/6) w" and the other side's
    "50% (4/8)", and the game is marked won and lost as any other is.

    Background:
      Given the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block W" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block W" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block W" of "Spring Open"

    Scenario: The winner's score shows its mark
      Given "Sam Someone" has beaten "Alex Another" 3w of 6 to 4 of 8 in "Block W" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-w" is opened
      Then the first score where "Sam Someone" meets "Alex Another" is "50% (3/6) w"

    Scenario: The loser's score has none
      Given "Sam Someone" has beaten "Alex Another" 3w of 6 to 4 of 8 in "Block W" of "Spring Open"
      When the page at "/2026/gc/spring-open/competitions/block-w" is opened
      Then the first score where "Alex Another" meets "Sam Someone" is "50% (4/8)"

  Rule: A name and what is known of the player are each kept whole, and wrap only between them

    # A name is never broken, nor is what is known of the player. Where they do not fit
    # on a row together, it is the row that breaks, between the two.

    Scenario: A player's name is never broken, on a phone
      Given a viewport 320 pixels wide
      And "organiser@example.com" has added the player "Bartholomew Featherstonehaugh Wolstenholme" to "Spring Open"
      And "organiser@example.com" has entered the player "Bartholomew Featherstonehaugh Wolstenholme" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Bartholomew Featherstonehaugh Wolstenholme" in the grid has its name on one line

    Scenario: A player's meta-data is never broken, on a phone
      Given a viewport 320 pixels wide
      And the player is to have the handicap "4"
      And the player is to represent "Canterbury Croquet Club of Christchurch"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Bartholomew Featherstonehaugh Wolstenholme" to "Spring Open"
      And "organiser@example.com" has entered the player "Bartholomew Featherstonehaugh Wolstenholme" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Bartholomew Featherstonehaugh Wolstenholme" in the grid has its meta-data on one line

    Scenario: A player's meta-data is on a row beneath their name where there is no room beside it
      Given a viewport 320 pixels wide
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Bartholomew Featherstonehaugh Wolstenholme" to "Spring Open"
      And "organiser@example.com" has entered the player "Bartholomew Featherstonehaugh Wolstenholme" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Bartholomew Featherstonehaugh Wolstenholme" in the grid has its meta-data below its name

    Scenario: A player's meta-data is beside their name where there is room
      Given a viewport 1200 pixels wide
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has its meta-data beside its name

    Scenario: A player's meta-data is always on a row beneath their name on a phone
      Given a viewport 375 pixels wide
      And the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has its meta-data below its name

    Scenario: A player's meta-data is always on a row beneath their name on a tablet held upright
      Given a viewport 800 pixels wide and 1000 pixels high
      And the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has its meta-data below its name

    Scenario: A player's meta-data is always on a row beneath their name on a tablet held sideways
      Given a viewport 1024 pixels wide and 768 pixels high
      And the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has its meta-data below its name

    Scenario: A withdrawn player's mark is on the row of their name on a phone
      Given a viewport 375 pixels wide
      And the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Chris Third" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has the mark that they have withdrawn above its meta-data

    Scenario: A withdrawn player's meta-data is struck through
      Given the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Chris Third" from "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid has its meta-data struck through

    Scenario: A player who has not withdrawn has no line through their meta-data
      Given the player is to have the handicap "4"
      And the player is to represent "Canterbury"
      And the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the page at "/2026/ac/spring-open/competitions/block-a" is opened
      Then the row of "Chris Third" in the grid does not have its meta-data struck through
