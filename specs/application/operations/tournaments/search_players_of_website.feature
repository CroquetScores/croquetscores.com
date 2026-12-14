@postgres
Feature: Searching the players of the website, for anybody

  The public site has a page at "/players" that is a search for players, each
  found leading to a page of their own at "/players/sam-someone"
  (`websitePlayers.feature` of the TypeScript site). It does not list the
  players: a page of every player the website has, on a website that has had
  tens of thousands of them, is a page nobody reads, and so it shows its search
  box and what a text typed in it finds, and nothing before one is typed. The
  application answers it: the players whose names a text is found in, each
  once, with the name they are known by and where their page is found, which is
  everything a row of that page shows or leads to.

  The search is of players by name and nothing else. The site's search in the
  header is there as it is on every page, and finds tournaments and
  competitions as well (`search.feature`); this one is for a reader who is
  looking for a player and has come to where the players are.

  A player is the person, and not the player a tournament has: a person who has
  played in a dozen tournaments is one player here, as they are one result of
  a search (`search.feature`). Two of a tournament's players are the same
  person when their world ranking names make the same address, which is when
  they differ only in case, accents and what separates their words. It is the
  world ranking name that makes them so, and not the name a tournament typed,
  since every player has one (`add_player.feature`) and it is the name they are
  known by from one tournament to the next. The name shown is the world
  ranking name as the tournament that started most recently wrote it.

  A player's page is at "players" followed by their slug, which is made from
  their world ranking name as the slug of anything is (`slug.feature`): the
  letters and digits of it, in lower case and without accents, with a hyphen
  between the words, so that "Sam Someone" is found at "players/sam-someone".

  The text is words, and a name is found when every word is somewhere in it, as
  the site's search finds one (`search.feature`): in any order, in any case and
  with or without accents, and as part of a word. It is the player's world
  ranking name that is looked in, and not the name of a tournament or of a
  competition they are in. Nothing typed, or nothing but what separates words,
  is answered with nothing rather than with everybody, before the website is
  read. At most 100 are found, so that a single letter typed is answered with a
  page and not with the whole of the website, and it is said when there are
  more, so that a hundred is not taken for all there is.

  The players whose names begin with the text typed come first, as "Tim
  Murphy" is before "Alison & Tim Murphy" for "tim": a name begins with the
  text when, with the accents off and in lower case, it begins with the words
  as they were typed, in the order they were typed and one space apart
  (`search.feature`). Each of those two groups is in alphabetical order of the
  names, by their letters with case and accents set aside.

  A player is found for as long as one of their tournaments has them in use:
  not one in an archived tournament, nor one archived on its own, nor one of
  an archived team, as they are nowhere on the public site (`search.feature`).
  A player archived in one tournament is still found for another that has
  them, and one restored is found again. A player of a team is found as a
  player of a Standard tournament is.

  The players are of the website asked about, and a website there is not is
  refused as `Website.Unknown`. They are for anybody, so nobody need be signed
  in to ask, and every scenario here asks with nobody signed in.

  The TypeScript site refuses a website or a text that is not text as
  `SearchPlayersOfWebsite.NotText`. Here both are text by their type, so there
  is nothing to refuse.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-19T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-09-20T00:00:00Z"
    And the tournament is to finish at "2026-10-04T00:00:00Z"
    And the sport "ac"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The players whose names a text is found in are found

    Scenario: A player is found by a word of their name
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: A player is found by words in another order
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "someone sam"
      Then the player "Sam Someone" is found

    Scenario: A player is found by part of a word
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "omeo"
      Then the player "Sam Someone" is found

    Scenario: A player is found in any case
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "SOMEONE"
      Then the player "Sam Someone" is found

    Scenario: A player with an accent in their name is found without it
      Given "organiser@example.com" has added the player "José García"
      When the players of the website are searched for "jose garcia"
      Then the player "José García" is found

    Scenario: A player is not found where a word is not in their name
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "sam other"
      Then the player "Sam Someone" is not found

    Scenario: A player is found whatever their name begins with
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Tom Someone"
      When the players of the website are searched for "someone"
      Then the player "Tom Someone" is found

    Scenario: A player is found beside another the text finds
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Tom Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: A player is not found by the name of a tournament they are in
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "spring"
      Then the player "Sam Someone" is not found

    Scenario: A player is not found by the name of a competition they are in
      Given "organiser@example.com" has added the player "Sam Someone"
      And the block is to be the best of 3
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the players of the website are searched for "block"
      Then the player "Sam Someone" is not found

    Scenario: A player of a team is found
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      When the players of the website are searched for "player"
      Then the player "Pat Player" is found

    Scenario: A player of a sport that is not ranked is found
      Given the sport "rc"
      And "organiser@example.com" has created the tournament "Spring Croquet"
      And "organiser@example.com" has added the player "Pat Player"
      When the players of the website are searched for "player"
      Then the player "Pat Player" is found

    Scenario: A player of another tournament is found
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Alex Someone"
      When the players of the website are searched for "someone"
      Then the player "Alex Someone" is found

    Scenario: A player whose name is in another script is found by it
      Given "organiser@example.com" has added the player "Лев Толстой"
      When the players of the website are searched for "толстой"
      Then the player "Лев Толстой" is found

    Scenario: A search that finds nobody finds none
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "zzzz"
      Then the search found 0 players

  Rule: At most 100 are found, and it is said when there are more

    Scenario: More than 100 players is said
      Given 101 players are called "Pat" followed by a number
      When the players of the website are searched for "pat"
      Then the search said there are more players

    Scenario: Exactly 100 players is not said to be more
      Given 100 players are called "Pat" followed by a number
      When the players of the website are searched for "pat"
      Then the search did not say there are more players

    Scenario: No more than 100 players are found
      Given 101 players are called "Pat" followed by a number
      When the players of the website are searched for "pat"
      Then the search found 100 players

  Rule: Nothing typed is answered with nothing

    Scenario: No text finds nobody
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for ""
      Then the search found 0 players

    Scenario: Only spaces find nobody
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "   "
      Then the search found 0 players

    Scenario: Only what separates words finds nobody
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for " - , "
      Then the search found 0 players

    Scenario: No text is not said to be more
      Given 101 players are called "Pat" followed by a number
      When the players of the website are searched for ""
      Then the search did not say there are more players

    Scenario: Nothing typed of a website there is not is answered with nothing
      Given the request came to "example.com"
      When the players of the website are searched for ""
      Then the search found 0 players

  Rule: A player is found once, whatever tournaments they are in

    Scenario: A player in two tournaments is found once
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the search found 1 player

    Scenario: World ranking names that differ only in case and accents are one player
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMÉONE"
      When the players of the website are searched for "someone"
      Then the search found 1 player

    Scenario: Players of different names with one world ranking name are one player
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sammy Someone"
      And the world ranking name is to be "Sam Someone"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "someone"
      Then the search found 1 player

    Scenario: Players of one name with different world ranking names are two players
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And the world ranking name is to be "Samuel Someone"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "someone"
      Then the search found 2 players

    Scenario: A player is found by the world ranking name the tournament that started most recently wrote
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMEONE"
      When the players of the website are searched for "someone"
      Then the player "SAM SOMEONE" is found

    Scenario: A player is not found by the world ranking name a tournament that started earlier wrote
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMEONE"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

    Scenario: A player is found by the world ranking name of the tournament that started later, though another was created after it
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2025-03-20T00:00:00Z"
      And the tournament is to finish at "2025-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMEONE"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: A player is not found by the world ranking name of a tournament created later that started earlier
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2025-03-20T00:00:00Z"
      And the tournament is to finish at "2025-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMEONE"
      When the players of the website are searched for "someone"
      Then the player "SAM SOMEONE" is not found

    Scenario: World ranking names that differ only in what separates their words are one player
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam-Someone"
      When the players of the website are searched for "someone"
      Then the search found 1 player

  Rule: A doubles pair is found once, whichever of its two players is named first

    A pair is a player whose name is the names of two players with "&" between
    them (`pair_name.feature`), and so "Sam Someone & Alex Another" and "Alex
    Another & Sam Someone" are two names, which tournaments write as they like.
    They are one pair when they are the same two players, and the pair's page is
    at the same address whichever was written: the addresses of the two players
    in alphabetical order, with two hyphens between them. A hyphen alone is
    what separates the words of a player's address, so a pair is never at the
    address of a player whose name has the same words in it. The pair is found
    by the name the tournament that started most recently wrote, as any player
    is.

    Scenario: A pair written the other way round in another tournament is one player
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another & Sam Someone"
      When the players of the website are searched for "another"
      Then the search found 1 player

    Scenario: A pair is found by the name written most recently
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another & Sam Someone"
      When the players of the website are searched for "another"
      Then the player "Alex Another & Sam Someone" is found

    Scenario: A pair is not found by the name written earlier
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another & Sam Someone"
      When the players of the website are searched for "another"
      Then the player "Sam Someone & Alex Another" is not found

    Scenario: A pair is at one address whichever way round it was written
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another & Sam Someone"
      When the players of the website are searched for "another"
      Then the player "Alex Another & Sam Someone" is found at the address "players/alex-another--sam-someone"

    Scenario: A pair of one family is one player whichever first name comes first
      Given "organiser@example.com" has added the player "Peter & Rosie Landrebe"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Rosie & Peter Landrebe"
      When the players of the website are searched for "landrebe"
      Then the search found 1 player

    Scenario: A pair of one family is the same as the pair written with both last names
      Given "organiser@example.com" has added the player "Peter & Rosie Landrebe"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Rosie Landrebe & Peter Landrebe"
      When the players of the website are searched for "landrebe"
      Then the search found 1 player

    Scenario: Two pairs with a player in common are two pairs
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And "organiser@example.com" has added the player "Sam Someone & Pat Player"
      When the players of the website are searched for "sam"
      Then the search found 2 players

    Scenario: A pair is not the same as a player whose name has the same words
      Given "organiser@example.com" has added the player "Sam & Alex"
      And "organiser@example.com" has added the player "Alex Sam"
      When the players of the website are searched for "alex"
      Then the search found 2 players

    Scenario: A pair is not the same as one of its players
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "sam"
      Then the search found 2 players

  Rule: A player is found by their world ranking name

    Scenario: A player is found by their world ranking name and not by the name they were added with
      Given "organiser@example.com" has added the player "Sam Someone"
      And the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "rankings"
      Then the player "Samuel Rankings" is found

    Scenario: A player is not found by the name they were added with where their world ranking name is another
      Given "organiser@example.com" has added the player "Sam Someone"
      And the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "someone"
      Then the search found 0 players

    Scenario: A player is shown by the world ranking name they have
      Given "organiser@example.com" has added the player "Sam Someone"
      And the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "sam"
      Then the player "Samuel Rankings" is found

    Scenario: A player is not shown by the name they were added with
      Given "organiser@example.com" has added the player "Sam Someone"
      And the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "sam"
      Then the player "Sam Someone" is not found

    Scenario: A player whose name is corrected, and who is given no world ranking name, is found by the name now
      Given "organiser@example.com" has added the player "Sam Someone"
      And the update calls the player "Samantha Someone"
      And the update gives the player no world ranking name
      And "organiser@example.com" has updated the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Samantha Someone" is found

    Scenario: A player whose name is corrected, and who is given no world ranking name, is not found by the name they had
      Given "organiser@example.com" has added the player "Sam Someone"
      And the update calls the player "Samantha Someone"
      And the update gives the player no world ranking name
      And "organiser@example.com" has updated the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

  Rule: A player leads to a page at players followed by the slug of their world ranking name

    Scenario: A player is found with where their page is
      Given "organiser@example.com" has added the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found at the address "players/sam-someone"

    Scenario: An accent is not in the address
      Given "organiser@example.com" has added the player "José García"
      When the players of the website are searched for "garcia"
      Then the player "José García" is found at the address "players/jose-garcia"

    Scenario: A name in another script is in the address in it
      Given "organiser@example.com" has added the player "Лев Петров"
      When the players of the website are searched for "петров"
      Then the player "Лев Петров" is found at the address "players/лев-петров"

    Scenario: A player in two tournaments is found at the one address
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "SAM SOMEONE"
      When the players of the website are searched for "someone"
      Then the player "SAM SOMEONE" is found at the address "players/sam-someone"

  Rule: Names that begin with the text come first, and each group is in alphabetical order

    Scenario: A player that begins with the text is before one that only has it
      Given "organiser@example.com" has added the player "Alison & Tim Murphy"
      And "organiser@example.com" has added the player "Tim Murphy"
      When the players of the website are searched for "tim"
      Then the first player the search found is "Tim Murphy"
      And the second player the search found is "Alison & Tim Murphy"

    Scenario: Each group is in alphabetical order
      Given "organiser@example.com" has added the player "Tim Zed"
      And "organiser@example.com" has added the player "Zed Tim"
      And "organiser@example.com" has added the player "Tim Alpha"
      And "organiser@example.com" has added the player "Alpha Tim"
      When the players of the website are searched for "tim"
      Then the first player the search found is "Tim Alpha"
      And the second player the search found is "Tim Zed"
      And the third player the search found is "Alpha Tim"
      And the fourth player the search found is "Zed Tim"

    Scenario: A name must begin with the whole of the text and not its first word
      Given "organiser@example.com" has added the player "Tim Adam Murphy"
      And "organiser@example.com" has added the player "Tim Murphy"
      When the players of the website are searched for "tim murphy"
      Then the first player the search found is "Tim Murphy"
      And the second player the search found is "Tim Adam Murphy"

    Scenario: The players found are in alphabetical order of their names
      Given "organiser@example.com" has added the player "Zed Someone"
      And "organiser@example.com" has added the player "Alex Someone"
      And "organiser@example.com" has added the player "Mia Someone"
      When the players of the website are searched for "someone"
      Then the first player the search found is "Alex Someone"
      And the second player the search found is "Mia Someone"
      And the third player the search found is "Zed Someone"

    Scenario: Case does not decide the order
      Given "organiser@example.com" has added the player "Zed Someone"
      And "organiser@example.com" has added the player "alex Someone"
      And "organiser@example.com" has added the player "Mia Someone"
      When the players of the website are searched for "someone"
      Then the first player the search found is "alex Someone"
      And the second player the search found is "Mia Someone"
      And the third player the search found is "Zed Someone"

    Scenario: Accents do not decide the order
      Given "organiser@example.com" has added the player "Zed Someone"
      And "organiser@example.com" has added the player "Émile Someone"
      And "organiser@example.com" has added the player "Frank Someone"
      When the players of the website are searched for "someone"
      Then the first player the search found is "Émile Someone"
      And the second player the search found is "Frank Someone"
      And the third player the search found is "Zed Someone"

    Scenario: A player is placed by their world ranking name
      Given "organiser@example.com" has added the player "Alex Someone"
      And "organiser@example.com" has added the player "Zed Someone"
      And the world ranking name is to be "Aaron Someone"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the players of the website are searched for "someone"
      Then the first player the search found is "Aaron Someone"
      And the second player the search found is "Alex Someone"

  Rule: A player whose tournaments have them archived is not found

    Scenario: A player of an archived tournament is not found
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

    Scenario: A tournament restored has its players found again
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: An archived player is not found
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

    Scenario: A player restored is found again
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      And "organiser@example.com" has restored the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: An archived player of a team is not found
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team's player "Pat Player"
      When the players of the website are searched for "player"
      Then the player "Pat Player" is not found

    Scenario: The players of an archived team are not found
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team "Australia"
      When the players of the website are searched for "player"
      Then the player "Pat Player" is not found

    Scenario: The players of a team restored are found again
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team "Australia"
      And "organiser@example.com" has restored the team "Australia"
      When the players of the website are searched for "player"
      Then the player "Pat Player" is found

    Scenario: A player archived in one tournament is found for another
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is found

  Rule: The players are of the website asked about

    Scenario: A player on another website is not found
      Given "organiser@example.com" has added the player "Sam Someone"
      And the request came to "gateballscores.com"
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

    Scenario: A website there is not is refused
      Given the request came to "example.com"
      When the players of the website are searched for "someone"
      Then it is refused with "Website.Unknown"
