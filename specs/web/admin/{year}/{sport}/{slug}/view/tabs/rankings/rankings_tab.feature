@browser @postgres
Feature: The rankings tab of a tournament's page

  The Rankings tab is where a manager has the tournament's results as the file
  the world rankings are sent (`view.feature`). The file itself is found at
  the tournament's own address followed by "rankings" (`rankings.feature`),
  and is the same for anybody; the tab is where a manager is led to it, and
  told what to do with it, since a manager sending results is not likely to
  know an address.

  The tab begins by saying which competitions are not in the file, and why,
  since the file leaves them out without a word, and a world ranking officer
  who is not shown the Competitions tab could not otherwise tell a
  competition its manager left out by mistake from one that cannot count.
  It is first because it is what may need doing something about.

  Beneath that the tab tells a manager what the file is, in the same words
  whatever the sport, since what is done with it afterwards is not the tab's
  to tell. A world ranking officer with no part in the tournament is not told
  it: it says that managers need do nothing, which is the officer's own work
  described to somebody else.

  Beneath that is one link, "Download games for world ranking", which leads to
  the file. It is a link rather than a button because it goes to an address
  and changes nothing, as the tournament's other links do. It is offered whether or not
  the tournament has a game yet, since a file with nothing in it is still
  what is asked for, and a manager who presses it early learns what it will
  hold.

  Beneath the links are the world ranking names the site changed itself, to
  follow the world rankings, in the tournament's players and its teams'
  players: the last rule.

  The tab is only in the page of a tournament that counts towards the world
  rankings, since only one has a file (`rankings.feature`). A manager of one
  that does not is not offered a tab to say so; the address says why if it is
  followed. The tab is a manager's, and a world ranking officer's, who takes the games
  from the file for the world rankings; it is not offered to a scorer who is
  no officer, who enters scores and does nothing else to a tournament
  (`view.feature`). It has no address of
  its own, so a scenario opens the tournament's page and chooses the tab.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser", with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"

  Rule: The tab says what the file is

    Scenario: The file is explained
      When the rankings of "Spring Open" are opened
      Then the tab says the words for "admin.rankings.file"

  Rule: One link leads to the file

    Scenario: The link is offered
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking" is offered

    Scenario: The link leads to the tournament's rankings
      Given the rankings of "Spring Open" are open
      Then the tab's link "Download games for world ranking" leads to "/2026/ac/spring-open/rankings"

    Scenario: Following the link gives a file
      Given the rankings of "Spring Open" are open
      When the tab's link "Download games for world ranking" is followed
      Then a file is given

    Scenario: The link can be pressed with a thumb
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking" is at least 44 pixels tall

  Rule: The tab says which competitions are not in the file, and why

    A competition is not in the file where it does not count towards the
    world rankings, and the tab gives the reason, so that an officer can tell
    one that cannot count from one whose manager unticked "Counts toward
    world rankings", which may be a mistake to ask about. The reasons, and
    which one a competition is given, are the application's
    (`tournament_page.feature`). Where every competition counts the tab says
    so, which a tournament with none yet does too, rather than saying
    nothing, so that an officer is not left wondering whether the list failed
    to load.

    One that counts and has no game yet is not listed: it has not been left
    out, it only has nothing in the file yet. One that does not count is
    listed whether or not it has a game, since a manager may have unticked it
    before the first was played. An archived competition is in nobody's file
    and is not listed. Which are left out is asked each time the tab is
    opened, so that one a manager has added or changed in the Competitions tab
    since the page was opened is not missed.

    It is said before anything else on the tab. Each competition's reason
    follows its name on the same line, wrapping after it where the line will
    not hold both, so that the two are read together, and the first
    competition is one blank line beneath the words that head the list, so
    that the list reads as theirs.

    Scenario: The tab begins by saying all competitions are included
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab begins by saying "All competitions are included."

    Scenario: The tab begins with the list of competitions not included
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab begins by saying "The following competitions are not included:"

    Scenario: A competition's reason begins on the line of its name
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" begins on the line of its name

    Scenario: The first competition not included is one blank line beneath the list's heading
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the first competition listed as not included is one blank line beneath the list's heading

    Scenario: A tournament whose competitions all count says they are all included
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab says "All competitions are included."

    Scenario: A tournament whose competitions all count lists none as not included
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab does not say "The following competitions are not included:"

    Scenario: A tournament with no competition yet says they are all included
      When the rankings of "Spring Open" are opened
      Then the tab says "All competitions are included."

    Scenario: A competition not ticked to count is listed as not included
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then "Block B" is listed as not included

    Scenario: The list of competitions not included is headed
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab says "The following competitions are not included:"

    Scenario: A tournament with a competition not included does not say they are all included
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab does not say "All competitions are included."

    Scenario: A competition that counts is not listed beside one that does not
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then "Block A" is not listed as not included

    Scenario: A competition not ticked to count says so
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" is "not ticked to count toward world rankings"

    Scenario: A competition played under handicap says so
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" is "played under handicap"

    Scenario: A competition that allows drawn results says so
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" is "allows drawn results"

    Scenario: A competition played as Advantage says so
      Given the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" is "Advantage Golf Croquet"

    Scenario: A competition that counts and has a game is not listed
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab says "All competitions are included."

    Scenario: A competition not included is listed though it has a game
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      When the rankings of "Spring Open" are opened
      Then "Block B" is listed as not included

    Scenario: An archived competition is not listed
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab says "All competitions are included."

    Scenario: A competition added since the page was opened is listed when the tab is opened again
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the rankings of "Spring Open" are open
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the tab "Players" is chosen
      And the tab "Rankings" is chosen
      Then "Block B" is listed as not included

    Scenario: The competitions not included are in the tournament's order
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the first competition listed as not included is "Block B"
      And the second competition listed as not included is "Block C"

  Rule: Golf Croquet has a second link, with each game's date

    Where a Golf Croquet manager must enter games in the order they were
    played, the spreadsheet with the day each game was added is a second
    link (`rankings_workbook.feature`). No other sport has it.

    Scenario: The link is offered for Golf Croquet
      Given the tournament "Spring Open" is for the sport "gc"
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking with game date" is offered

    Scenario: The link leads to the tournament's rankings with the date
      Given the tournament "Spring Open" is for the sport "gc"
      And the rankings of "Spring Open" are open
      Then the tab's link "Download games for world ranking with game date" leads to "/2026/gc/spring-open/rankings2"

    Scenario: Following the link gives a file
      Given the tournament "Spring Open" is for the sport "gc"
      And the rankings of "Spring Open" are open
      When the tab's link "Download games for world ranking with game date" is followed
      Then a file is given

    Scenario: The link is not offered for another sport
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking with game date" is not offered

  Rule: A tournament played by teams has it too

    Scenario: A test's tournament is offered the link
      Given the tournament "Spring Open" is played in the format "Teams"
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking" is offered

  Rule: A world ranking officer has it too

    All but what the file is, which tells managers they need do nothing. An
    officer who also manages the tournament is its manager, and is told it as
    any manager is.

    Scenario: An officer with no part in the tournament is offered the link
      Given "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      When the rankings of "Spring Open" are opened
      Then the tab's link "Download games for world ranking" is offered

    Scenario: An officer with no part in the tournament is told which competitions are not included
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      When the rankings of "Spring Open" are opened
      Then "Block B" is listed as not included

    Scenario: An officer with no part in the tournament is told why
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      When the rankings of "Spring Open" are opened
      Then the reason given for "Block B" is "not ticked to count toward world rankings"

    Scenario: An officer with no part in the tournament is not told what managers need do
      Given "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      When the rankings of "Spring Open" are opened
      Then the tab does not say the words for "admin.rankings.file"

  Rule: Beneath the links, the world ranking names the site changed are listed

    When the world rankings rename a player, the site renames every player
    tied to them, in the tournament or in one of its teams, as the import and
    the refresh of the world ranking players keep the new name
    (`follow_world_ranking_rename.feature`). Nobody is asked, so a manager or
    an officer who finds a world ranking name changed could otherwise only
    guess which manager changed it. The tab lists the site's own changes, and
    not a manager's, which a manager made and knows of. A world ranking
    officer is shown them too, since the names are the ones sent to the
    rankings.

    Each is a row of the list every tab lists in: the player, as they are
    called now, since that is who the reader knows them as; for a player in a
    team, the team; the world ranking name before and after; and the day it
    was made, counted in UTC as the site counts the moments it keeps, so that
    every reader is told the same day. The newest is first, since the latest
    is the one most likely to be asked about. Which changes are listed, and
    in what order, is the tournament's (`world_ranking_renames.feature`).

    They are beneath the links, since they are something to know about the
    names in the file rather than something to do, and are asked for each time
    the tab is opened, as the competitions not included are. They are read
    from the tournament's own events, as the rest of its page is, rather than
    from a table kept beside them, so there is nothing to make again after a
    deployment and nothing that could come to disagree with the events. Where
    the site has changed nobody's world ranking name in the tournament,
    nothing is said of it, not even the words that would head the list, since
    a heading over nothing is a question with no answer.

    A fake of the world rankings' site stands in for the real one, and the
    site follows a rename as it refreshes the association croquet names, as
    the API's list of the players does when it is asked for from the start
    (`world_ranking_players.feature`).

    Background:
      Given a fake of the world rankings
      And the world ranking player "Keith Aiton" with the world ranking number 7
      And the player is to have the world ranking name "Keith Aiton"
      And the player is to be tied to the world ranking player "Keith Aiton"

    Scenario: A tournament whose world ranking names the site has not changed says nothing of them
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      When the rankings of "Spring Open" are opened
      Then the tab does not say the words for "admin.rankings.renames"

    Scenario: A world ranking name the site changed is listed
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then "K. Aiton" is listed among the changes

    Scenario: The world ranking names changed are headed
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the tab says the words for "admin.rankings.renames"

    Scenario: The world ranking names changed are beneath the link
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the world ranking names changed are beneath the link "Download games for world ranking"

    Scenario: A change says the world ranking name before
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the change to "K. Aiton" was from "Keith Aiton"

    Scenario: A change says the world ranking name after
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the change to "K. Aiton" was to "Keith Aitken"

    Scenario: A change says the day it was made
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the server's clock reads "2026-12-14T09:00:00Z"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the change to "K. Aiton" was made on "2026-12-14"

    Scenario: A player with no world ranking name before is said to have had none
      Given the player is to have the world ranking name ""
      And "organiser@example.com" has added the player "Kay Third" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the change to "Kay Third" was from no world ranking name

    Scenario: A manager's change of a world ranking name is not listed
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And "organiser@example.com" has changed the world ranking name of "K. Aiton" in "Spring Open" to "Keith Aitken"
      When the rankings of "Spring Open" are opened
      Then the tab does not say the words for "admin.rankings.renames"

    Scenario: The newest change is listed first
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the world ranking player "Bill Aldridge" with the world ranking number 8
      And the player is to have the world ranking name "Bill Aldridge"
      And the player is to be tied to the world ranking player "Bill Aldridge"
      And "organiser@example.com" has added the player "B. Aldridge" to "Spring Open"
      And the server's clock reads "2026-12-14T09:00:00Z"
      And the association croquet list names "Keith Aitken" as the number 7
      And the association croquet list names "Bill Aldridge" as the number 8
      And the site has refreshed the association croquet names
      And the server's clock reads "2026-12-14T10:01:00Z"
      And the association croquet list no longer names "Bill Aldridge"
      And the association croquet list names "William Aldridge" as the number 8
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the first change listed is to "B. Aldridge"
      And the second change listed is to "K. Aiton"

    Scenario: A change to a player in a team names the team
      Given the tournament "Spring Open" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Open"
      And "organiser@example.com" has added the player "Kim Aiton" to the team "Australia" of "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      When the rankings of "Spring Open" are opened
      Then the change to "Kim Aiton" names the team "Australia"

    Scenario: An officer with no part in the tournament is shown the changes
      Given "organiser@example.com" has added the player "K. Aiton" to "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      When the rankings of "Spring Open" are opened
      Then "K. Aiton" is listed among the changes

    Scenario: The changes are in the reader's language
      Given the tournament "Spring Open" is played in the format "Teams"
      And "organiser@example.com" has added the team "Australia" to "Spring Open"
      And "organiser@example.com" has added the player "Kim Aiton" to the team "Australia" of "Spring Open"
      And the association croquet list names "Keith Aitken" as the number 7
      And the site has refreshed the association croquet names
      And a browser that asks for "en-XA"
      When the rankings of "Spring Open" are opened
      Then every word in the tab but the names and the days is in the test locale

  Rule: Every word the tab says is in the reader's language

    The test locale shows it (`language.feature`). What is nobody's language is
    left out: the tournament's name and the file's, and the names of the
    competitions not included, which are what their manager called them.
    The words saying which are not included, and why, are in every language
    the site offers, as every other word is (`german.feature` and the rest in
    `specs/web-units/languages`).

    Scenario: The tab is in the reader's language
      Given a browser that asks for "en-XA"
      When the rankings of "Spring Open" are opened
      Then every word in the tab is in the test locale

    Scenario: The tab is in the reader's language where competitions are not included
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And a browser that asks for "en-XA"
      When the rankings of "Spring Open" are opened
      Then every word in the tab but the competitions' names is in the test locale
