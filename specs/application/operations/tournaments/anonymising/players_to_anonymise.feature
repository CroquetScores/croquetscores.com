@postgres
Feature: Finding the players to anonymise, for an administrator

  An administrator anonymises a player in every tournament they played in by
  choosing each of the tournament's players that is them
  (`anonymise_players.feature`). Each is named by their tournament, their team
  where they played for one, and their id, which is nothing an administrator
  knows. So the administrator searches for them by name, and the application
  answers every tournament's player the name finds, with what is needed to
  choose among them and to name the ones chosen.

  The site does not decide who is the same person: two players of one name may
  be two people, so every tournament's player the text finds is answered on
  its own, and not once for the person, as the website's search of players
  does (`search_players_of_website.feature`). Each is answered with their name
  as the tournament has it, the name the world rankings know them by, the
  tournament, which website it is on and the day it starts, and the team they
  played for, where they did, which is what tells one tournament's player from
  another to an administrator. Each is answered too with their tournament's id,
  their team's and their own, which is how the ones chosen are named.

  A name is found as the website's search finds one: every word of the text is
  somewhere in the player's world ranking name, in any order, in any case,
  with or without accents, and as part of a word. Nothing typed is answered
  with nothing. At most 100 are found, and it is said when there are more.
  They come in the order of their world ranking names, and a person's
  tournaments together, the latest first.

  A person's name is to come off wherever it is, so the search is of every
  website, and finds what the public site no longer shows: a player archived,
  a player of an archived team and a player of an archived tournament are
  found, and each is said to be archived. A player anonymised already is known
  by the anonymous name, and is not found by the name they had.

  A doubles pair is a player of its own, called by both its names, and the
  person searched for may be one of the two, whose partner did not ask. So a
  pair found is said to be found by its first side or by its second, where
  every word of the text is in that side's name and not every word is in the
  other's, so that only that side need be anonymised and the partner keeps
  their name (`domain/tournaments/tournament/anonymise_player`). Where the
  text is in both sides, as a last name the two share is, or is only in the
  two together, the site cannot tell which is the person, and the pair is said
  to be found by neither: chosen, it is anonymised whole. A player who is not a
  pair is found by neither side.

  What people wrote of a tournament may name the person too, in a tournament
  they did not play in as well as one they did: a commentary's title or one of
  its comments, or a manager note's title or what it says. So the search finds
  each commentary and each note that says the text, on every website, an
  archived tournament's among them, so that the administrator can choose them
  to have the name taken out (`anonymise_players.feature`). Each is answered
  with what it is, a commentary or a note, its title, its tournament, which
  website that is on and the day it starts, and its own id and its
  tournament's, which are how the ones chosen are named.

  Writing is found by the name written out whole, as it is taken out: the
  words of the text in the order they were typed, each a whole word, in any
  case, with any spaces or line breaks between them. So "alan honey" finds
  "Alan Honey won" and not "Honey, Alan" nor "Alan Honeyman", and a name is
  not found without its accents. Everything the writing has ever said is
  searched, not only what it says now, since its events keep what it said
  before: a comment edited since, or deleted, still finds its commentary, and
  a note deleted is found. A commentary or a note is found once, however many
  times it says the text. At most 100 are found, and it is said when there are
  more, as for players. Nothing typed finds nothing.

  Only an administrator can ask: anybody else is refused with
  `Account.NotAnAdministrator`, since the search names players the public site
  does not show.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-19T10:00:00Z"
    And the comment given is "Please take my name off the site. Sam Someone"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-09-20T00:00:00Z"
    And the tournament is to finish at "2026-10-04T00:00:00Z"
    And the sport "ac"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Only an administrator may search for the players to anonymise

    Scenario: An administrator finds a player
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" is found to anonymise

    Scenario: A manager of the tournament is refused
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "organiser@example.com" searches for players to anonymise called "someone"
      Then it is refused with "Account.NotAnAdministrator"

  Rule: The players whose world ranking names a text is found in are found

    Scenario: A player is found by words in another order, in any case and as part of a word
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "OMEO sam"
      Then the player "Sam Someone" is found to anonymise

    Scenario: A player with an accent in their name is found without it
      Given "organiser@example.com" has added the player "José García"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "jose garcia"
      Then the player "José García" is found to anonymise

    Scenario: A player is not found where a word is not in their name
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "sam other"
      Then no player "Sam Someone" is found to anonymise

    Scenario: A player is found by their world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And "organiser@example.com" has added the player "Sam S."
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "samuel"
      Then the player "Sam S." is found to anonymise

    Scenario: A player of a team is found
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "player"
      Then the player "Pat Player" is found to anonymise

    Scenario: Nothing typed is answered with nothing
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called " "
      Then 0 players are found to anonymise

  Rule: Each tournament's player is found on their own

    Scenario: A person in two tournaments is found twice
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then 2 players are found to anonymise

    Scenario: A player is found with their tournament
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is of the tournament "Spring Open"

    Scenario: A player is found with the day their tournament starts
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is of a tournament that starts on "2026-09-20"

    Scenario: A player is found with their tournament's website
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is of a tournament on "croquetscores.com"

    Scenario: A player of a team is found with their team
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "player"
      Then the player "Pat Player" found to anonymise is of the team "Australia"

    Scenario: A player found can be anonymised as they are found
      Given "organiser@example.com" has added the player "Sam Someone"
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "someone"
      When the reader signed in to the account for "admin@example.com" anonymises the players found
      Then the player "Sam Someone" of "Spring Open" is anonymised

    Scenario: A player of a team found can be anonymised as they are found
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "player"
      When the reader signed in to the account for "admin@example.com" anonymises the players found
      Then the player "Pat Player" of the team "Australia" of "Spring Tests" is anonymised

  Rule: The players come in the order of their world ranking names, a person's latest tournament first

    Scenario: Players come in the order of their names
      Given "organiser@example.com" has added the player "Tom Someone"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the first player found to anonymise is "Sam Someone"

    Scenario: A person's latest tournament comes first
      Given "organiser@example.com" has added the player "Sam Someone"
      And the tournament is to start at "2026-11-01T00:00:00Z"
      And the tournament is to finish at "2026-11-02T00:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the first player found to anonymise is of the tournament "Autumn Open"

  Rule: At most 100 are found, and it is said when there are more

    Scenario: More than 100 players is said
      Given 101 players are called "Pat" followed by a number
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "pat"
      Then the search for players to anonymise said there are more

    Scenario: Exactly 100 players is not said to be more
      Given 100 players are called "Pat" followed by a number
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "pat"
      Then the search for players to anonymise did not say there are more

    Scenario: No more than 100 players are found
      Given 101 players are called "Pat" followed by a number
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "pat"
      Then 100 players are found to anonymise

  Rule: Every website is searched, and what is archived is found and said to be

    Scenario: A player on another website is found
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Gate Open"
      And "organiser@example.com" has added the player "Sam Someone"
      And the request came to "croquetscores.com"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is of a tournament on "gateballscores.com"

    Scenario: A player in use is not said to be archived
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is not said to be archived

    Scenario: An archived player is found, and said to be archived
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is said to be archived

    Scenario: A player of an archived team is found, and said to be archived
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has archived the team "Australia"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "player"
      Then the player "Pat Player" found to anonymise is said to be archived

    Scenario: A player of an archived tournament is found, and said to be archived
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then the player "Sam Someone" found to anonymise is said to be archived

    Scenario: A player anonymised already is not found by the name they had
      Given "organiser@example.com" has added the player "Sam Someone"
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "someone"
      And the reader signed in to the account for "admin@example.com" has anonymised the players found
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "someone"
      Then 0 players are found to anonymise

  Rule: A pair found says which of its two the text found

    Scenario: A pair found by its first side's name says so
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "sam"
      Then the player "Sam Someone & Alex Another" found to anonymise is said to be found by its first side

    Scenario: A pair found by its second side's name says so
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alex"
      Then the player "Sam Someone & Alex Another" found to anonymise is said to be found by its second side

    Scenario: A pair found by a last name both share is found by neither side
      Given "organiser@example.com" has added the player "Peter & Rosie Landrebe"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "landrebe"
      Then the player "Peter & Rosie Landrebe" found to anonymise is said to be found by neither side

    Scenario: A pair found only by both its names together is found by neither side
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "sam alex"
      Then the player "Sam Someone & Alex Another" found to anonymise is said to be found by neither side

    Scenario: A player who is not a pair is found by neither side
      Given "organiser@example.com" has added the player "Sam Someone"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "sam"
      Then the player "Sam Someone" found to anonymise is said to be found by neither side

    Scenario: Anonymising a pair found by one side keeps the partner's name
      Given "organiser@example.com" has added the player "Sam Someone & Alex Another"
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "sam"
      When the reader signed in to the account for "admin@example.com" anonymises the players found
      Then the pair that was "Sam Someone & Alex Another" in "Spring Open" keeps the partner "Alex Another"

    Scenario: Anonymising a pair found by neither side anonymises it whole
      Given "organiser@example.com" has added the player "Peter & Rosie Landrebe"
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "landrebe"
      When the reader signed in to the account for "admin@example.com" anonymises the players found
      Then the pair that was "Peter & Rosie Landrebe" in "Spring Open" is called by its id alone

  Rule: The commentaries and notes that say the name written out whole are found

    Scenario: A commentary whose title says the name is found
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Alan Honey v John Levick" of "Spring Open" is found to anonymise

    Scenario: A commentary whose comment says the name is found
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey won the final" to "Day one" of "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Day one" of "Spring Open" is found to anonymise

    Scenario: A commentary whose comment said the name before it was edited is found
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey won the final" to "Day one" of "Spring Open"
      And "organiser@example.com" has edited the comment "Alan Honey won the final" in "Day one" of "Spring Open" to "The final was won"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Day one" of "Spring Open" is found to anonymise

    Scenario: A commentary whose comment said the name before it was deleted is found
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey won the final" to "Day one" of "Spring Open"
      And "organiser@example.com" has deleted the comment "Alan Honey won the final" in "Day one" of "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Day one" of "Spring Open" is found to anonymise

    Scenario: A note whose title says the name is found
      Given the manager note is to say "The prize went to the winner."
      And "organiser@example.com" has added the manager note "Alan Honey" to "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the note "Alan Honey" of "Spring Open" is found to anonymise

    Scenario: A note that says the name is found
      Given the manager note is to say "Alan Honey won the final."
      And "organiser@example.com" has added the manager note "Prizes" to "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the note "Prizes" of "Spring Open" is found to anonymise

    Scenario: A note deleted is found
      Given the manager note is to say "Alan Honey won the final."
      And "organiser@example.com" has added the manager note "Prizes" to "Spring Open"
      And "organiser@example.com" has deleted the manager note "Prizes" of "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the note "Prizes" of "Spring Open" is found to anonymise

    Scenario: The name is found however it is capitalised
      Given "organiser@example.com" has started the commentary "ALAN HONEY v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "ALAN HONEY v John Levick" of "Spring Open" is found to anonymise

    Scenario: The name is not found with its words in another order
      Given "organiser@example.com" has started the commentary "Honey, Alan v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then no commentary "Honey, Alan v John Levick" of "Spring Open" is found to anonymise

    Scenario: The name is not found inside a longer word
      Given "organiser@example.com" has started the commentary "Alan Honeyman v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then no commentary "Alan Honeyman v John Levick" of "Spring Open" is found to anonymise

    Scenario: A commentary that says the name many times is found once
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey leads" to "Alan Honey v John Levick" of "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey wins" to "Alan Honey v John Levick" of "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then 1 commentary or note is found to anonymise

    Scenario: A commentary is found with its tournament, the day it starts and its website
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Alan Honey v John Levick" found to anonymise is of "Spring Open", which starts on "2026-09-20", on "croquetscores.com"

    Scenario: A commentary of an archived tournament is found
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then the commentary "Alan Honey v John Levick" of "Spring Open" is found to anonymise

    Scenario: Nothing typed finds no commentary
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called " "
      Then 0 commentaries or notes are found to anonymise

    Scenario: No more than 100 commentaries and notes are found
      Given 101 commentaries titled "Alan Honey" followed by a number have been started on "Spring Open"
      When the reader signed in to the account for "admin@example.com" searches for players to anonymise called "alan honey"
      Then 100 commentaries or notes are found to anonymise
      And it is said that more commentaries and notes were found

    Scenario: A commentary found can have the name taken out as it is found
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the reader signed in to the account for "admin@example.com" has searched for players to anonymise called "alan honey"
      When the reader signed in to the account for "admin@example.com" anonymises the commentaries and notes found
      Then the commentary first called "Alan Honey v John Levick" of "Spring Open" no longer says "Alan Honey"
