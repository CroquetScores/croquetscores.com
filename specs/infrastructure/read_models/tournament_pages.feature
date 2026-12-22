@postgres
Feature: What the public pages of a tournament show, asked of the read models

  A public page of a tournament asks the events nothing. It asks the read
  models for the tournament's header, the competitions its section bar leads
  to, who plays in it, which of its competitions are in use, and one of its
  competitions and the players entered in it for that competition's own page.
  They keep
  what the tournament's own events say (`read_models/tournament_contents.feature`) and
  what the competition's say (`competition_games.feature`), and this asks them
  together.

  A tournament is kept with its subtitle in Markdown, or none, its format, and
  whether a test level on matches is drawn. A team is known to a page by its
  names and its flag, and a competition in use by what kind it is and, for a
  test, its two teams, how many matches it is expected to have and what each
  is the best of, which its teams are stood by.

  A competition is found for its own page by its slug, with what it is
  played as, and the players entered in it are read in its order, each with
  the slug that leads to their own page, their handicap and whether they have
  withdrawn. How the teams of a tournament are stood is said with the pages
  that stand them.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", and is played in the region "vic" of the country "au".

  Background:
    Given the tournament pages read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is subtitled "A short one"
    And "Spring Open" is created by the account for "organiser@example.com"
    And a block named "Block A" is made in "Spring Open"
    And a block named "Block B" is made in "Spring Open"
    And the player "Sam Someone" is made in "Spring Open"
    And the player "Alex Another" is made in "Spring Open"
    And the player "Sam Someone" is entered in "Block A" of "Spring Open"
    And the player "Alex Another" is entered in "Block A" of "Spring Open"

  Rule: The tournament is kept as every page of it shows it

    Scenario: The tournament is kept with its name
      When the page of "Spring Open" is read back
      Then the tournament's page is called "Spring Open"

    Scenario: The tournament is kept with its subtitle
      When the page of "Spring Open" is read back
      Then the tournament's page has the subtitle "A short one"

    Scenario: A tournament with no subtitle is kept with none
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the page of "Autumn Open" is read back
      Then the tournament's page has no subtitle

    Scenario: The tournament is kept with the country it is played in
      When the page of "Spring Open" is read back
      Then the tournament's page is played in the country "au"

    Scenario: The tournament is kept with the day it starts
      When the page of "Spring Open" is read back
      Then the tournament's page starts on "2026-10-03"

    Scenario: The tournament is kept with the day it finishes
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" to finish on "2026-11-05"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the page of "Autumn Open" is read back
      Then the tournament's page finishes on "2026-11-05"

    Scenario: The competitions in use are kept in the tournament's order
      When the page of "Spring Open" is read back
      Then the competitions of the page are "Block A" and "Block B"

    Scenario: A competition archived is not one of the page's
      Given the block "Block B" is archived in "Spring Open"
      When the page of "Spring Open" is read back
      Then the competitions of the page are "Block A"

    Scenario: A tournament there is not has no page
      When the page of a tournament there is not is read back
      Then no page is read

  Rule: A tournament played by teams is kept as its team pages count it

    The pages of a tournament's teams are counted from what the tournament's
    events said of it: its format says it is played by teams, and whether a
    test level on matches is drawn says how a test is decided.

    Background:
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      And the team players "Pat Player" and "Kim Keeper" play in the test of "Spring Tests"

    Scenario: The tournament is kept with its format
      When the page of "Spring Tests" is read back
      Then the tournament's page is played in the format "Teams"

    Scenario: A tournament is kept as not drawing a level test unless it says
      When the page of "Spring Tests" is read back
      Then the tournament's page does not draw a test level on matches

    Scenario: A tournament that draws a level test is kept as drawing it
      Given the level tests of "Spring Tests" are drawn
      When the page of "Spring Tests" is read back
      Then the tournament's page draws a test level on matches

    Scenario: A test is one of the page's competitions, said by its teams' short names
      When the page of "Spring Tests" is read back
      Then the first competition of the page is the test of "Aus" and "Eng"

  Rule: The people of a tournament played by teams are kept as its pages name them

    A team is known to a page by its names and the flag it flies, which its
    players fly in a test, and each of its players as playing for it, archived
    or not: an archived team is not shown, but a game that was played still
    names it.

    Background:
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      And the team players "Pat Player" and "Kim Keeper" play in the test of "Spring Tests"

    Scenario: The teams are kept in the tournament's order
      When the people of "Spring Tests" are read back for its pages
      Then the teams of the pages are "Australia" and "England"

    Scenario: A team archived is kept as archived
      Given the team "Wales" is added to "Spring Tests" with the short name "WAL"
      And the team "Wales" of "Spring Tests" is archived
      When the people of "Spring Tests" are read back for its pages
      Then the team "Wales" of the pages is archived

    Scenario: A team in use is kept as not archived
      When the people of "Spring Tests" are read back for its pages
      Then the team "Australia" of the pages is not archived

    Scenario: A team is kept with its short name
      When the people of "Spring Tests" are read back for its pages
      Then the team "Australia" of the pages is known for short as "Aus"

    Scenario: A team is kept with the flag it flies
      Given the team "New Zealand" is added to "Spring Tests" with the short name "NZL", flying the flag "nz"
      When the people of "Spring Tests" are read back for its pages
      Then the team "New Zealand" of the pages flies the flag "nz"

    Scenario: A team that flies no flag is kept with none
      When the people of "Spring Tests" are read back for its pages
      Then the team "Australia" of the pages flies no flag

    Scenario: A team player is kept as playing for their team
      When the people of "Spring Tests" are read back for its pages
      Then the team "England" of the pages has the players "Kim Keeper"

    Scenario: A tournament's own player is kept for its pages
      When the people of "Spring Open" are read back for its pages
      Then "Alex Another" is one of the players of the pages

    Scenario: A player of another tournament is not one of its pages'
      When the people of "Spring Tests" are read back for its pages
      Then the pages have no players

    Scenario: The people of another tournament are not kept with this one's
      When the people of "Spring Open" are read back for its pages
      Then the pages have no teams

  Rule: The competitions in use are kept as what they are

    Scenario: The competitions in use are read in the tournament's order
      When the competitions in use of "Spring Open" are read back
      Then the competitions in use are "Block A" and "Block B"

    Scenario: A competition archived is not in use
      Given the block "Block B" is archived in "Spring Open"
      When the competitions in use of "Spring Open" are read back
      Then the competitions in use are "Block A"

    Scenario: A block in use is kept as a block
      When the competitions in use of "Spring Open" are read back
      Then the competition in use "Block A" is a block

    Scenario: A knockout in use is kept as a knockout
      Given a knockout named "Finals" is made in "Spring Open"
      When the competitions in use of "Spring Open" are read back
      Then the competition in use "Finals" is a knockout

    Scenario: A block in use is kept with no teams
      When the competitions in use of "Spring Open" are read back
      Then the competition in use "Block A" has no teams

    Scenario: A test in use is kept as a test
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competitions in use of "Spring Tests" are read back
      Then the competition in use "the test" is a test

    Scenario: A test in use is kept with its two teams
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competitions in use of "Spring Tests" are read back
      Then the competition in use "the test" is between the teams "Australia" and "England" of "Spring Tests"

    Scenario: A test in use is kept with the matches it is expected to have
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competitions in use of "Spring Tests" are read back
      Then the competition in use "the test" is expected to have 10 matches

    Scenario: A test in use is kept with what its matches are the best of
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competitions in use of "Spring Tests" are read back
      Then the competition in use "the test" has matches the best of 1

    Scenario: A block in use is kept with no best-of for its teams to be stood by
      When the competitions in use of "Spring Open" are read back
      Then the competition in use "Block A" has no best-of of a test

    Scenario: A competition of another tournament is not in use in this one
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the competitions in use of "Autumn Open" are read back
      Then no competitions are in use

  Rule: A competition is found as its page is asked for it

    What a match is the best of is a block's and a test's to say, and a
    knockout's rounds each say their own, so a knockout is found with none.
    A block that says its most hoops is found with them, and one whose event
    was kept before the most hoops were said is found as not saying, which
    leaves it to the tournament's sport.

    Scenario: A competition is found by its slug
      When the competition "block-a" of "Spring Open" is read back
      Then the competition found is called "Block A"

    Scenario: A competition is found as what it is
      When the competition "block-a" of "Spring Open" is read back
      Then the competition found is a block

    Scenario: A slug no competition has finds none
      When the competition "block-z" of "Spring Open" is read back
      Then no competition is found for the page

    Scenario: A competition archived is not found
      Given the block "Block B" is archived in "Spring Open"
      When the competition "block-b" of "Spring Open" is read back
      Then no competition is found for the page

    Scenario: A competition of another tournament is not found
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the competition "block-a" of "Autumn Open" is read back
      Then no competition is found for the page

    Scenario: A block is kept as the best of one unless it says
      When the competition "block-a" of "Spring Open" is read back
      Then the competition found is played as the best of 1

    Scenario: A block that says what its matches are the best of is kept with it
      Given a block named "Block C" played as the best of 3 is made in "Spring Open"
      When the competition "block-c" of "Spring Open" is read back
      Then the competition found is played as the best of 3

    Scenario: A knockout is kept with no best-of of its own
      Given a knockout named "Cup" is made in "Spring Open"
      When the competition "cup" of "Spring Open" is read back
      Then the competition found has no best-of of its own

    Scenario: A block's rounds are kept
      Given a block named "Block C" played in 2 rounds is made in "Spring Open"
      When the competition "block-c" of "Spring Open" is read back
      Then the competition found is played in 2 rounds

    Scenario: A block's most hoops are kept
      Given a block named "Block D" played to 14 hoops is made in "Spring Open"
      When the competition "block-d" of "Spring Open" is read back
      Then the competition found is played to 14 hoops

    Scenario: A block made without saying its most hoops is told its sport's usual, and kept with it
      When the competition "block-a" of "Spring Open" is read back
      Then the competition found is played to 26 hoops

    Scenario: A block kept before its most hoops were said is kept as not saying
      Given the block "Block E" is added to "Spring Open"
      When the competition "block-e" of "Spring Open" is read back
      Then the competition found does not say its most hoops

    Scenario: A test is found by its teams' short names
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competition "aus-v-eng" of "Spring Tests" is read back
      Then the competition found is a test

    Scenario: A test is kept as the best of one unless it says
      Given a tournament "Spring Tests" to start on "2026-10-03"
      And "Spring Tests" is to be played by teams
      And "Spring Tests" is created by the account for "organiser@example.com"
      And a test between "Australia" and "England" is made in "Spring Tests"
      When the competition "aus-v-eng" of "Spring Tests" is read back
      Then the competition found is played as the best of 1

  Rule: The players of a competition are kept as the page names them

    A player who withdraws is moved after the rest by the competition, so the
    order kept is the order shown. A page leads to a player by their slug, so
    a player kept with none is not read as if the page could: the reading
    fails, and the read models are to be made again.

    Scenario: The players are kept in the competition's order
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the players of the page are "Sam Someone" and "Alex Another"

    Scenario: A player is kept with the slug that finds them
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the player "Sam Someone" of the page has the slug "sam-someone"

    Scenario: A player who has withdrawn is kept after the rest
      Given the player "Sam Someone" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the players of the page are "Alex Another" and "Sam Someone"

    Scenario: A player who has withdrawn is kept as withdrawn
      Given the player "Sam Someone" in "Block A" of "Spring Open" is withdrawn
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the player "Sam Someone" of the page is withdrawn

    Scenario: A player who has not withdrawn is kept as not withdrawn
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the player "Sam Someone" of the page is not withdrawn

    Scenario: A player is kept with their handicap as a reader would write it
      Given the player "Pat Fourth" with the handicap "2.5" is made in "Spring Open"
      And the player "Pat Fourth" is entered in "Block A" of "Spring Open"
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the player "Pat Fourth" of the page has the handicap "2.5"

    Scenario: A player with no handicap is kept with none
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the player "Sam Someone" of the page has no handicap

    Scenario: A competition nobody is entered in has no players
      When the players of "Block B" of "Spring Open" are read back for its page
      Then no players are read for the page

    Scenario: A player kept with no slug fails the reading
      Given the slug of the player "Sam Someone" of "Spring Open" is no longer kept
      When the players of "Block A" of "Spring Open" are read back for its page
      Then the players of the page cannot be read

  Rule: The names of a tournament's players are kept as a line of a standing names them

    A standing names a line by the id the tournament keeps its player by, and
    asks nothing else of the player, so a player kept without a slug, or one set
    aside, is still named.

    Scenario: A player is kept with their name
      When the names of the players of "Spring Open" are read back
      Then the name of the player "Sam Someone" of "Spring Open" is "Sam Someone"

    Scenario: A player set aside is still named
      Given the player "Chris Third" is made in "Spring Open"
      And the player "Chris Third" of "Spring Open" is archived at "2026-09-26T10:00:00Z"
      When the names of the players of "Spring Open" are read back
      Then the name of the player "Chris Third" of "Spring Open" is "Chris Third"

    Scenario: A player kept without a slug is still named
      Given the slug of the player "Sam Someone" of "Spring Open" is no longer kept
      When the names of the players of "Spring Open" are read back
      Then the name of the player "Sam Someone" of "Spring Open" is "Sam Someone"

    Scenario: A player of another tournament is not named
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the names of the players of "Autumn Open" are read back
      Then the player "Sam Someone" of "Spring Open" is not named

  Rule: A tournament kept before its format was is still read

    A block or a Swiss page needs no format, so it is not refused for want of
    one while the read models are made again after an upgrade.

    Scenario: A tournament whose format is not kept is read with its name
      Given the format of "Spring Open" is not kept
      When the page of "Spring Open" is read back
      Then the tournament's page is called "Spring Open"

    Scenario: A tournament whose format is not kept is read without it
      Given the format of "Spring Open" is not kept
      When the page of "Spring Open" is read back
      Then the tournament's page has no format

  Rule: The same is kept however the read models are made again

    A rebuild that fails is rolled back with the transaction it ran in, which
    leaves the tables as they were, so the scenario says it did not fail as
    well as what is kept afterwards.

    Scenario: A rebuild with the competitions' streams first is kept as it was
      Given the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And the page of "Spring Open" is read back
      Then it is rebuilt without failing
      And the competitions of the page are "Block A" and "Block B"

    Scenario: A competition is found as it was after a rebuild with the competitions' streams first
      Given the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And the competition "block-a" of "Spring Open" is read back
      Then it is rebuilt without failing
      And the competition found is called "Block A"

    Scenario: The players of a competition are kept as they were after a rebuild
      When the read model is rebuilt from the events
      And the players of "Block A" of "Spring Open" are read back for its page
      Then it is rebuilt without failing
      And the players of the page are "Sam Someone" and "Alex Another"
