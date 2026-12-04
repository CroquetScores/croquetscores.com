@postgres
Feature: What the public pages of a tournament show, asked of the read models

  A public page of a tournament asks the events nothing. It asks the read
  models for the tournament's header, the competitions its section bar leads
  to, who plays in it, and which of its competitions are in use. They keep
  what the tournament's own events say (`tournament_contents.feature`) and
  what the competition's say (`competition_games.feature`), and this asks them
  together.

  A tournament is kept with its subtitle in Markdown, or none, its format, and
  whether a test level on matches is drawn. A team is known to a page by its
  names and its flag, and a competition in use by what kind it is and, for a
  test, its two teams, how many matches it is expected to have and what each
  is the best of, which its teams are stood by.

  A competition as its own page asks for it, the players entered in it and
  the teams as they are stood are asked by the pages that show them, and are
  said with those pages.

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
