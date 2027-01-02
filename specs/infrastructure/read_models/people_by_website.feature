@postgres
Feature: The people of each website, each kept once with the name they are shown by

  A search for players finds each person once, by their world ranking name as
  the tournament that started most recently wrote it
  (`search_players_of_website.feature`). Working that out as a search is made
  means reading every tournament that everybody the words might find has
  played in. On a copy of the site, with some 300,000 players in 17,000
  tournaments, a search for "smith" took a tenth of a second and one for "a"
  took two seconds, and nearly all of it was the database's.

  So it is worked out when a tournament changes, and kept: a row for each
  person of each website, with the name they are shown by and that name as a
  search looks in it. A search reads those rows and nothing else. What it
  finds is what it found before, and `search.feature` and
  `search_players_of_website.feature` go on saying what that is.

  A person is on a website for as long as a tournament there has them in use:
  not one that is archived, nor as a player archived on their own, nor as a
  player of an archived team. When the last that does is archived they are
  not kept, and when one is restored they are kept again.

  Most of what changes a person's row is not about the person. A tournament
  archived, restored or moved to other days can change the name of everybody
  in it, and a team archived or restored the name of everybody in the team.

  It keeps no moment of when a row last changed, as the other read models of
  tournaments do (`tournament_read_models_changed_at.feature`): a row is worked
  out of theirs, and each of those keeps one.

  It is a read model, made from the events and made again from them, and no
  event is changed for it.

  Background:
    Given the read model of people
    And a tournament "Spring Open" to start on "2026-04-03"
    And "Spring Open" is created by the account for "organiser@example.com"
    And a tournament "Autumn Open" to start on "2026-10-03"
    And "Autumn Open" is created by the account for "organiser@example.com"

  Rule: A person is kept once on a website, however many tournaments have them

    Scenario: A player added is a person kept
      Given the player "Sam Someone" is added to "Spring Open"
      When the people are read back
      Then the person "sam-someone" of "croquetscores.com" is shown as "Sam Someone"

    Scenario: A person is kept with their name as a search looks in it
      Given the player "José Núñez" is added to "Spring Open"
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is found by "jose nunez"

    Scenario: A person in two tournaments is kept once
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      When the people are read back
      Then 1 person is kept of "croquetscores.com"

    Scenario: A player of a team is a person kept
      Given the team player "Pat Player" is added to "Spring Open"
      When the people are read back
      Then the person "pat-player" of "croquetscores.com" is shown as "Pat Player"

    Scenario: A person is kept by their world ranking name
      Given the player "Sam Someone" is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is added to "Spring Open"
      When the people are read back
      Then the person "samuel-someone" of "croquetscores.com" is shown as "Samuel Someone"

  Rule: A person is kept apart on each website

    Background:
      Given a tournament "Gateball Open" to start on "2026-11-07"
      And "Gateball Open" to be on the website "gateballscores.com"
      And "Gateball Open" is created by the account for "organiser@example.com"
      And the player "Jose Nunez" is added to "Gateball Open"
      And the player "José Núñez" is added to "Spring Open"

    Scenario: A later tournament of another website does not change the name
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

    Scenario: The other website shows the name its own tournament wrote
      When the people are read back
      Then the person "jose-nunez" of "gateballscores.com" is shown as "Jose Nunez"

    Scenario: A person gone from one website is not kept there for being on another
      Given the player "Jose Nunez" is archived
      When the people are read back
      Then the person "jose-nunez" of "gateballscores.com" is not kept

  Rule: The name is as the tournament that started most recently wrote it

    Background:
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"

    Scenario: The later tournament's name is shown
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

    Scenario: A player added later to an earlier tournament does not change the name
      Given a tournament "Winter Open" to start on "2026-01-10"
      And "Winter Open" is created by the account for "organiser@example.com"
      And the player "JOSE NUNEZ" is added to "Winter Open"
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

    Scenario: A tournament moved to start last gives the name
      Given "Spring Open" is updated to start on "2026-12-05"
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

    Scenario: A player renamed in the later tournament is shown by the new name
      Given the player "Jose Nunez" is renamed "José Nunez"
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Nunez"

    Scenario: A player renamed as somebody else leaves the earlier tournament's name
      Given the player "Jose Nunez" is renamed "Alex Another"
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

    Scenario: A player renamed as somebody else is kept as that person
      Given the player "Jose Nunez" is renamed "Alex Another"
      When the people are read back
      Then the person "alex-another" of "croquetscores.com" is shown as "Alex Another"

  Rule: What is archived gives no name

    Scenario: A player archived in the later tournament leaves the earlier one's name
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      And the player "Jose Nunez" is archived
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

    Scenario: The later tournament archived leaves the earlier one's name
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      And "Autumn Open" is archived
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

    Scenario: The later tournament restored gives the name again
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      And "Autumn Open" is archived
      And "Autumn Open" is restored
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

    Scenario: A person whose only player is archived is not kept
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When the people are read back
      Then the person "sam-someone" of "croquetscores.com" is not kept

    Scenario: A person whose only player is restored is kept again
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      And the player "Sam Someone" is restored
      When the people are read back
      Then the person "sam-someone" of "croquetscores.com" is shown as "Sam Someone"

    Scenario: A person whose only tournament is archived is not kept
      Given the player "Sam Someone" is added to "Spring Open"
      And "Spring Open" is archived
      When the people are read back
      Then the person "sam-someone" of "croquetscores.com" is not kept

    Scenario: A person whose only team is archived is not kept
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the team "Australia" of "Spring Open" is archived
      When the people are read back
      Then the person "pat-player" of "croquetscores.com" is not kept

    Scenario: A person whose only team is restored is kept again
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the team "Australia" of "Spring Open" is archived
      And the team "Australia" of "Spring Open" is restored
      When the people are read back
      Then the person "pat-player" of "croquetscores.com" is shown as "Pat Player"

  Rule: Nothing is kept of the name of a player anonymised

    This is a second place a name is written, so it is a second place it has to
    come off. A person whose name is still written by another tournament is
    still a person of the website, as they are on that tournament's pages.

    Scenario: A player anonymised is not kept by the name they had
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is anonymised
      When the people are read back
      Then the person "sam-someone" of "croquetscores.com" is not kept

    Scenario: A player of a team anonymised is not kept by the name they had
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is anonymised
      When the people are read back
      Then the person "pat-player" of "croquetscores.com" is not kept

    Scenario: A spelling anonymised is not shown where another tournament has the person
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      And the player "Jose Nunez" is anonymised
      When the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "José Núñez"

  Rule: Two tournaments changed at the same moment leave the later one's name

    Each change works the name out of what it can see, and cannot see what the
    other has not finished writing. Left to themselves, whichever finished last
    would have the last word, and it might be the earlier tournament's.

    Scenario: The earlier tournament's change finishes last
      Given the player "Jose Nunez" is being added to "Autumn Open"
      And the player "José Núñez" is being added to "Spring Open" at the same moment
      When the change to "Autumn Open" is finished
      And the change to "Spring Open" is finished
      And the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

  Rule: A change with more to do keeps no other change waiting

    One change can be to many tournaments: an import of the world rankings
    renames their players, and a person anonymised is taken off every one they
    played in. Two such changes that each waited for the other over a person
    could neither of them be finished, and the database would fail one. So the
    people are worked out together, once the change has nothing else to do.

    Background:
      Given the player "Jose Nunez" is added to "Autumn Open" by a change with more to do
      And the player "José Núñez" is being added to "Spring Open" at the same moment

    Scenario: The other change does not wait
      Then the change to "Spring Open" did not wait for another

    Scenario: The name is the later tournament's once both are finished
      When the change to "Spring Open" is finished
      And the change to "Autumn Open" is finished
      And the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

  Rule: A change may be to any number of people

    Each person changed is kept to one change at a time, and the database has
    room to keep only so many things so, for everybody using it at once. A
    change to more people than that is still made.

    Scenario: Twenty thousand people are changed at once
      Given the player "Sam Someone" is added to "Spring Open"
      And 20000 other players are kept in "Spring Open"
      And "Spring Open" is archived
      When the people are read back
      Then 0 people are kept of "croquetscores.com"

  Rule: A search for players reads the people and no tournament

    What made a search slow was how much it read, so that is what is held here,
    and not how long it took, which would say more about the computer the
    scenario ran on.

    Background:
      Given the player "Sam Someone" is added to "Spring Open"

    Scenario: A search finds a person
      When the players of "croquetscores.com" are searched for "someone"
      Then the player "Sam Someone" is found

    Scenario: A search reads no player of a tournament
      When the players of "croquetscores.com" are searched for "someone"
      Then no player of a tournament is read to answer it

    Scenario: A search reads no player of a team
      When the players of "croquetscores.com" are searched for "someone"
      Then no player of a team is read to answer it

    Scenario: A search reads no tournament
      When the players of "croquetscores.com" are searched for "someone"
      Then no tournament is read to answer it

  Rule: The people are made from the events alone

    Scenario: Projecting the same events again keeps a person once
      Given the player "Sam Someone" is added to "Spring Open"
      When its events are projected again
      And the people are read back
      Then 1 person is kept of "croquetscores.com"

    Scenario: The people rebuilt are shown as they were
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      When the read model is rebuilt from the events
      And the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

    Scenario: A rebuild forgets a person the events do not say
      Given a person is kept that no event says
      When the read model is rebuilt from the events
      And the people are read back
      Then 0 people are kept of "croquetscores.com"

  Rule: The people of the tournaments there already are are kept by the migration

    Left empty until the read models were next made again, it would have every
    search find nobody from the moment it was deployed.

    Scenario: A person from before the migration is kept
      Given the player "Sam Someone" is added to "Spring Open"
      And nothing is kept of the people
      When the migration that keeps the people is run
      And the people are read back
      Then the person "sam-someone" of "croquetscores.com" is shown as "Sam Someone"

    Scenario: The migration shows the name the later tournament wrote
      Given the player "José Núñez" is added to "Spring Open"
      And the player "Jose Nunez" is added to "Autumn Open"
      And nothing is kept of the people
      When the migration that keeps the people is run
      And the people are read back
      Then the person "jose-nunez" of "croquetscores.com" is shown as "Jose Nunez"

    Scenario: The migration keeps nobody whose only tournament is archived
      Given the player "Sam Someone" is added to "Spring Open"
      And "Spring Open" is archived
      And nothing is kept of the people
      When the migration that keeps the people is run
      And the people are read back
      Then the person "sam-someone" of "croquetscores.com" is not kept
