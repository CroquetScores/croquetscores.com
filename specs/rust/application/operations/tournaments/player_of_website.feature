@postgres
Feature: A player of the website, with the tournaments they are in

  The public site has a page for each player at "/players/sam-someone"
  (`websitePlayer.feature` of the TypeScript site), which a search finds them
  at (`search.feature`). The application answers it: the player's name, and
  each tournament they are in, once, so that a reader sees where a person has
  played.

  A player is found by their slug, which is the address their world ranking
  name makes (`search.feature`): a player in a dozen tournaments is one player,
  and is answered with all of them. The name is the world ranking name as the
  tournament that started most recently wrote it.

  Each tournament is answered once, with its name, the days it runs, where it
  is found, and where the player's own page in it is found, which is the
  tournament's address followed by "players" and their slug there
  (`add_player.feature`), so that the page can lead to it. Their slug there is
  the address the name that tournament typed for them makes, which need not be
  the one their world ranking name makes. A tournament that has the same
  person twice, under two names it typed, is still answered once, and leads to
  the page of one of the two, always the same one. How many of its
  competitions the player is in does not matter and is not answered: a
  tournament they are in none of is no different from one they are in six of.
  The tournaments are in the order they started, the most recent first.

  What is archived is left out as it is from every list of players: an
  archived tournament, a player archived in it, and a player of an archived
  team. An archived competition leaves the player in the tournament. A player
  with nothing left is no player of the website. A slug nobody has, on this
  website, is refused as `PlayerOfWebsite.NoSuchPlayer`, and a website there
  is not as `Website.Unknown`.

  A player's page is for anybody, so nobody need be signed in to ask, and every
  scenario here asks with nobody signed in.

  The TypeScript site refuses a slug that is not text as
  `PlayerOfWebsite.NotText`. Here a slug is text by its type, so there is
  nothing to refuse.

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
    And "organiser@example.com" has added the player "Sam Someone"
    And the block is to be the best of 3
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"

  Rule: A player is answered by their slug, with their name

    Scenario: A player is answered
      When the player "sam-someone" of the website is asked for
      Then the player of the website is called "Sam Someone"

    Scenario: A player is answered by the slug of their world ranking name
      Given the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the player "samuel-rankings" of the website is asked for
      Then the player of the website is called "Samuel Rankings"

    Scenario: A player is not answered by the slug of the name they were added with where their world ranking name is another
      Given the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the player "sam-someone" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A player nobody has is refused
      When the player "nobody-here" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A player on another website is refused
      Given the request came to "gateballscores.com"
      When the player "sam-someone" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A website there is not is refused
      Given the request came to "example.com"
      When the player "sam-someone" of the website is asked for
      Then it is refused with "Website.Unknown"

    Scenario: The name is as the tournament that started most recently wrote it
      Given the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the player is to have the world ranking name "SAM SOMEONE"
      And "organiser@example.com" has added the player "Sammy Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is called "SAM SOMEONE"

    Scenario: The name is not as a tournament that started earlier wrote it
      Given the tournament is to start at "2025-03-20T00:00:00Z"
      And the tournament is to finish at "2025-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the player is to have the world ranking name "SAM SOMEONE"
      And "organiser@example.com" has added the player "Sammy Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is called "Sam Someone"

  Rule: Each tournament the player is in is answered once

    Scenario: A tournament is answered
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Spring Open"

    Scenario: A tournament is answered with where it is found
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is found at the address "2026/ac/spring-open"

    Scenario: A tournament is answered with the day it starts
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" starts on "2026-09-20"

    Scenario: A tournament is answered with the day it finishes
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" finishes on "2026-10-04"

    Scenario: A tournament moved to start on another day is answered with it
      Given the tournament has been moved to start at "2026-09-25T00:00:00Z"
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" starts on "2026-09-25"

    Scenario: A tournament moved to finish on another day is answered with it
      Given the tournament has been moved to finish at "2026-10-10T00:00:00Z"
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" finishes on "2026-10-10"

    Scenario: A tournament renamed is answered by the new name
      Given the tournament has been renamed "Spring Classic"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Spring Classic"

    Scenario: A tournament is answered with where the player's page in it is
      When the player "sam-someone" of the website is asked for
      Then the player's page in the tournament "Spring Open" is found at the address "2026/ac/spring-open/players/sam-someone"

    Scenario: The player's page in a tournament is at the slug of the name it typed for them
      Given the world ranking name is to be "Samuel Rankings"
      And the reader signed in to the account for "organiser@example.com" has changed the player's world ranking name
      When the player "samuel-rankings" of the website is asked for
      Then the player's page in the tournament "Spring Open" is found at the address "2026/ac/spring-open/players/sam-someone"

    Scenario: A tournament is answered once however many of its competitions the player is in
      Given "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in 1 tournament

    Scenario: A tournament the player is in none of the competitions of is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Autumn Open"

    Scenario: A player in two tournaments is answered with both
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in 2 tournaments

    Scenario: A tournament that has the person twice is answered once
      Given the player is to have the world ranking name "Sam Someone"
      And "organiser@example.com" has added the player "Sammy Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in 1 tournament

    Scenario: A tournament the player is not in is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is not in the tournament "Autumn Open"

    Scenario: A tournament another player is in is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Pat Player"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is not in the tournament "Autumn Open"

    Scenario: A player of a team is answered with the tournament
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      When the player "pat-player" of the website is asked for
      Then the player of the website is in the tournament "Spring Tests"

    Scenario: A player of a team has their page in the tournament too
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      When the player "pat-player" of the website is asked for
      Then the player's page in the tournament "Spring Tests" is found at the address "2026/ac/spring-tests/players/pat-player"

  Rule: Each tournament is answered with whether it is national or international

    The player's page sets the row of a national or an international
    tournament in bold (`websitePlayer.feature` of the TypeScript site), so
    each tournament says which it is.

    Scenario: A tournament that is national is answered as national
      Given the tournament has been made national
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is national

    Scenario: A tournament that is international is answered as international
      Given the tournament has been made international
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is international

    Scenario: A tournament that is neither is not answered as national
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is not national

    Scenario: A tournament that is neither is not answered as international
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is not international

    Scenario: A national tournament made international is not answered as national
      Given the tournament has been made national
      And the tournament has been made international
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is not national

    Scenario: An international tournament made national is not answered as international
      Given the tournament has been made international
      And the tournament has been made national
      When the player "sam-someone" of the website is asked for
      Then the player's tournament "Spring Open" is not international

  Rule: The tournaments are in the order they started, the most recent first

    Scenario: A tournament that started later is first
      Given the tournament is to start at "2027-03-20T00:00:00Z"
      And the tournament is to finish at "2027-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the first tournament of the player of the website is "Autumn Open"

    Scenario: A tournament that started earlier is second, though it was created later
      Given the tournament is to start at "2025-03-20T00:00:00Z"
      And the tournament is to finish at "2025-04-04T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the second tournament of the player of the website is "Autumn Open"

  Rule: What is archived is left out

    Scenario: An archived tournament is left out
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the player "sam-someone" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A tournament restored is answered again
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Spring Open"

    Scenario: An archived player is left out
      Given "organiser@example.com" has archived the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A player restored is answered again
      Given "organiser@example.com" has archived the player "Sam Someone"
      And "organiser@example.com" has restored the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is called "Sam Someone"

    Scenario: An archived competition leaves the player in the tournament
      Given "organiser@example.com" has archived the competition "Block A"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Spring Open"

    Scenario: A player archived in one tournament is answered with another
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is in the tournament "Spring Open"

    Scenario: A player archived in one tournament is not answered with it
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the player "sam-someone" of the website is asked for
      Then the player of the website is not in the tournament "Autumn Open"

    Scenario: A player of an archived team is left out
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team "Australia"
      When the player "pat-player" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"

    Scenario: A player of a team restored is answered again
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team "Australia"
      And "organiser@example.com" has restored the team "Australia"
      When the player "pat-player" of the website is asked for
      Then the player of the website is in the tournament "Spring Tests"

    Scenario: A player archived in a team is left out
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team's player "Pat Player"
      When the player "pat-player" of the website is asked for
      Then it is refused with "PlayerOfWebsite.NoSuchPlayer"
